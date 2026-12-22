use anyhow::{Result, ensure};
use image::imageops::{self, FilterType};
use image::{DynamicImage, GenericImageView, GrayImage, RgbaImage};
use ndarray::Array;
use ort::session::Session;
use ort::value::TensorRef;
use rayon::prelude::*;

use crate::ai::models::{INVALID_OUTPUT, ModelSession};

pub const LAMA_GPU_SIZE: u32 = 768;

const LAMA_PIXEL_BUDGET: f32 = 768.0 * 768.0;

const LAMA_MIN_PAD: u32 = 128;

const LAMA_PATCH_RADIUS: i32 = 3;

const LAMA_PATCH_MATCH_ITERS: u32 = 6;

fn fixed_input_size(session: &Session) -> Option<u32> {
    let shape = session.inputs().first()?.dtype().tensor_shape()?;
    shape
        .last()
        .filter(|&&size| size > 0)
        .map(|&size| size as u32)
}

fn square_window(min: u32, max: u32, side: u32, limit: u32) -> (u32, u32) {
    let size = side.min(limit);
    let center = (min + max).div_ceil(2);
    (center.saturating_sub(size / 2).min(limit - size), size)
}

pub(crate) fn dilate_mask(mask: &[bool], w: usize, h: usize, r: usize) -> Vec<bool> {
    let mut horiz = vec![false; w * h];
    horiz.par_chunks_mut(w).enumerate().for_each(|(y, row)| {
        let src = &mask[y * w..(y + 1) * w];
        let mut prefix = vec![0u32; w + 1];
        for x in 0..w {
            prefix[x + 1] = prefix[x] + src[x] as u32;
        }
        for (x, out) in row.iter_mut().enumerate() {
            *out = prefix[(x + r + 1).min(w)] > prefix[x.saturating_sub(r)];
        }
    });
    let mut dilated = vec![false; w * h];
    dilated.par_chunks_mut(w).enumerate().for_each(|(y, row)| {
        let y0 = y.saturating_sub(r);
        let y1 = (y + r).min(h - 1);
        for (x, out) in row.iter_mut().enumerate() {
            *out = (y0..=y1).any(|yy| horiz[yy * w + x]);
        }
    });
    dilated
}

fn catmull_rom_sample(img: &[[f32; 3]], w: usize, h: usize, x: f32, y: f32) -> [f32; 3] {
    let weights = |t: f32| {
        let t2 = t * t;
        let t3 = t2 * t;
        [
            -0.5 * t3 + t2 - 0.5 * t,
            1.5 * t3 - 2.5 * t2 + 1.0,
            -1.5 * t3 + 2.0 * t2 + 0.5 * t,
            0.5 * t3 - 0.5 * t2,
        ]
    };
    let (fx, fy) = (x.floor(), y.floor());
    let wx = weights(x - fx);
    let wy = weights(y - fy);
    let mut acc = [0.0f32; 3];
    for (j, wyj) in wy.iter().enumerate() {
        let sy = (fy as i32 + j as i32 - 1).clamp(0, h as i32 - 1) as usize;
        for (i, wxi) in wx.iter().enumerate() {
            let sx = (fx as i32 + i as i32 - 1).clamp(0, w as i32 - 1) as usize;
            let p = img[sy * w + sx];
            let wgt = wyj * wxi;
            acc[0] += p[0] * wgt;
            acc[1] += p[1] * wgt;
            acc[2] += p[2] * wgt;
        }
    }
    acc
}

fn splitmix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E3779B97F4A7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

fn patch_distance(
    target: &[[f32; 3]],
    source: &[[f32; 3]],
    w: usize,
    h: usize,
    t: (i32, i32),
    s: (i32, i32),
    limit: f32,
) -> f32 {
    let mut d = 0.0f32;
    for dy in -LAMA_PATCH_RADIUS..=LAMA_PATCH_RADIUS {
        let ty = (t.1 + dy).clamp(0, h as i32 - 1) as usize;
        let srow = (s.1 + dy) as usize * w;
        for dx in -LAMA_PATCH_RADIUS..=LAMA_PATCH_RADIUS {
            let tx = (t.0 + dx).clamp(0, w as i32 - 1) as usize;
            let a = target[ty * w + tx];
            let b = source[srow + (s.0 + dx) as usize];
            let (e0, e1, e2) = (a[0] - b[0], a[1] - b[1], a[2] - b[2]);
            d += e0 * e0 + e1 * e1 + e2 * e2;
        }
        if d >= limit {
            return d;
        }
    }
    d
}

pub(crate) fn lama_patch_match(
    target: &[[f32; 3]],
    source: &[[f32; 3]],
    w: usize,
    h: usize,
    is_target: &[bool],
    is_source: &[bool],
    bias: impl Fn(usize, usize) -> f32 + Sync,
) -> Option<Vec<Option<(i32, i32)>>> {
    let sources: Vec<(i32, i32)> = (0..w * h)
        .filter(|&i| is_source[i])
        .map(|i| ((i % w) as i32, (i / w) as i32))
        .collect();
    let targets: Vec<usize> = (0..w * h).filter(|&i| is_target[i]).collect();
    if sources.is_empty() || targets.is_empty() {
        return None;
    }

    let valid = |p: (i32, i32)| {
        p.0 >= 0
            && p.1 >= 0
            && (p.0 as usize) < w
            && (p.1 as usize) < h
            && is_source[p.1 as usize * w + p.0 as usize]
    };
    let random_source = |seed: u64| sources[(seed % sources.len() as u64) as usize];

    let mut nnf = vec![(0i32, 0i32); w * h];
    let mut cost = vec![f32::INFINITY; w * h];
    let init: Vec<((i32, i32), f32)> = targets
        .par_iter()
        .map(|&i| {
            let t = ((i % w) as i32, (i / w) as i32);
            let s = random_source(splitmix64(i as u64));
            let bias = bias(i, s.1 as usize * w + s.0 as usize);
            let cost = match bias.is_finite() {
                true => bias + patch_distance(target, source, w, h, t, s, f32::INFINITY),
                false => bias,
            };
            (s, cost)
        })
        .collect();
    for (&i, (s, c)) in targets.iter().zip(init) {
        nnf[i] = s;
        cost[i] = c;
    }

    for iter in 0..LAMA_PATCH_MATCH_ITERS {
        let jump = 1i32 << (LAMA_PATCH_MATCH_ITERS - 1 - iter).min(3);
        let updates: Vec<((i32, i32), f32)> = targets
            .par_iter()
            .map(|&i| {
                let t = ((i % w) as i32, (i / w) as i32);
                let mut best = nnf[i];
                let mut best_cost = cost[i];
                let consider = |c: (i32, i32), best: &mut (i32, i32), best_cost: &mut f32| {
                    if !valid(c) || c == *best {
                        return;
                    }
                    let bias = bias(i, c.1 as usize * w + c.0 as usize);
                    if bias < *best_cost {
                        let limit = *best_cost - bias;
                        let d = patch_distance(target, source, w, h, t, c, limit);
                        if d < limit {
                            *best = c;
                            *best_cost = bias + d;
                        }
                    }
                };

                for (dx, dy) in [(-jump, 0), (jump, 0), (0, -jump), (0, jump)] {
                    let (nx, ny) = (t.0 + dx, t.1 + dy);
                    if nx >= 0 && ny >= 0 && (nx as usize) < w && (ny as usize) < h {
                        let n = ny as usize * w + nx as usize;
                        if is_target[n] {
                            consider((nnf[n].0 - dx, nnf[n].1 - dy), &mut best, &mut best_cost);
                        }
                    }
                }

                let mut seed = splitmix64(i as u64 ^ ((iter as u64 + 1) << 40));
                let mut radius = w.max(h) as i32;
                while radius >= 1 {
                    seed = splitmix64(seed);
                    let span = (2 * radius + 1) as u64;
                    let c = (
                        best.0 + (seed % span) as i32 - radius,
                        best.1 + ((seed >> 32) % span) as i32 - radius,
                    );
                    consider(c, &mut best, &mut best_cost);
                    radius /= 2;
                }
                consider(random_source(splitmix64(seed)), &mut best, &mut best_cost);

                (best, best_cost)
            })
            .collect();
        for (&i, (s, c)) in targets.iter().zip(updates) {
            nnf[i] = s;
            cost[i] = c;
        }
    }

    Some(
        (0..w * h)
            .map(|i| (is_target[i] && cost[i].is_finite()).then_some(nnf[i]))
            .collect(),
    )
}

pub fn run_lama_inpainting(
    image: &DynamicImage,
    mask: &GrayImage,
    lama_session: &mut ModelSession,
) -> Result<(RgbaImage, u32, u32)> {
    inpaint(image, mask, lama_session, None)
}

/// Fills a mask that is too long for one window at the CPU path's scale window by window along
/// the mask. Each window sees the fill of the earlier ones and keeps the rest of the mask as a hole.
fn inpaint_in_tiles(
    image: &DynamicImage,
    mask: &GrayImage,
    lama_session: &mut ModelSession,
    (min_x, min_y, max_x, max_y): (u32, u32, u32, u32),
    size: u32,
    scale: f32,
) -> Result<(RgbaImage, u32, u32)> {
    let (w, h) = image.dimensions();
    let side = (size as f32 / scale) as u32;
    let step = side - 2 * LAMA_MIN_PAD;
    let x0 = min_x.saturating_sub(side / 2);
    let y0 = min_y.saturating_sub(side / 2);
    let region_w = (max_x + side / 2).min(w - 1) - x0 + 1;
    let region_h = (max_y + side / 2).min(h - 1) - y0 + 1;
    let mut region =
        DynamicImage::ImageRgba8(image.crop_imm(x0, y0, region_w, region_h).to_rgba8());
    let mut remaining = imageops::crop_imm(mask, x0, y0, region_w, region_h).to_image();

    let (mask_w, mask_h) = (max_x - min_x + 1, max_y - min_y + 1);
    let (nx, ny) = (mask_w.div_ceil(step), mask_h.div_ceil(step));
    let (tile_w, tile_h) = (mask_w.div_ceil(nx), mask_h.div_ceil(ny));
    for ty in 0..ny {
        for tx in 0..nx {
            let tx0 = min_x - x0 + tx * tile_w;
            let ty0 = min_y - y0 + ty * tile_h;
            let tx1 = (tx0 + tile_w).min(max_x - x0 + 1) - 1;
            let ty1 = (ty0 + tile_h).min(max_y - y0 + 1) - 1;
            let in_tile = |x: u32, y: u32| x >= tx0 && x <= tx1 && y >= ty0 && y <= ty1;
            if !remaining
                .enumerate_pixels()
                .any(|(x, y, p)| p[0] > 0 && in_tile(x, y))
            {
                continue;
            }
            let (patch, px, py) = inpaint(
                &region,
                &remaining,
                lama_session,
                Some((scale, (tx0, ty0, tx1, ty1))),
            )?;
            let filled = region.as_mut_rgba8().unwrap();
            for (x, y, p) in patch.enumerate_pixels() {
                if in_tile(x + px, y + py) {
                    filled.put_pixel(x + px, y + py, *p);
                }
            }
            for (x, y, p) in remaining.enumerate_pixels_mut() {
                if in_tile(x, y) {
                    p[0] = 0;
                }
            }
        }
    }
    Ok((region.into_rgba8(), x0, y0))
}

fn inpaint(
    image: &DynamicImage,
    mask: &GrayImage,
    lama_session: &mut ModelSession,
    tile: Option<(f32, (u32, u32, u32, u32))>,
) -> Result<(RgbaImage, u32, u32)> {
    let (w, h) = image.dimensions();

    let (mut min_x, mut min_y) = (w, h);
    let (mut max_x, mut max_y) = (0u32, 0u32);
    let mut has_mask = false;

    for (x, y, p) in mask.enumerate_pixels() {
        if p[0] > 0 {
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
            has_mask = true;
        }
    }

    if !has_mask {
        return Ok((image.to_rgba8(), 0, 0));
    }
    if let Some((_, bounds)) = tile {
        (min_x, min_y, max_x, max_y) = bounds;
    }

    let mask_w = max_x - min_x + 1;
    let mask_h = max_y - min_y + 1;

    let pad_x = LAMA_MIN_PAD.max((mask_w as f32 * 1.5) as u32);
    let pad_y = LAMA_MIN_PAD.max((mask_h as f32 * 1.5) as u32);

    let mut x0 = min_x.saturating_sub(pad_x);
    let mut y0 = min_y.saturating_sub(pad_y);
    let x1 = (max_x + pad_x).min(w.saturating_sub(1));
    let y1 = (max_y + pad_y).min(h.saturating_sub(1));

    let mut crop_w = x1 - x0 + 1;
    let mut crop_h = y1 - y0 + 1;

    let mut scale = (LAMA_PIXEL_BUDGET / (crop_w as f32 * crop_h as f32))
        .sqrt()
        .min(1.0);

    let fixed_size = fixed_input_size(lama_session.session());
    if let Some(size) = fixed_size {
        match tile {
            Some((tile_scale, _)) => scale = tile_scale,
            None if mask_w.max(mask_h) + 2 * LAMA_MIN_PAD > (size as f32 / scale) as u32 => {
                return inpaint_in_tiles(
                    image,
                    mask,
                    lama_session,
                    (min_x, min_y, max_x, max_y),
                    size,
                    scale,
                );
            }
            None => {}
        }
        let side = (size as f32 / scale)
            .min(w.max(h) as f32)
            .max(size as f32)
            .round() as u32;
        scale = size as f32 / side as f32;
        (x0, crop_w) = square_window(min_x, max_x, side, w);
        (y0, crop_h) = square_window(min_y, max_y, side, h);
    }

    let cropped_img = image.crop_imm(x0, y0, crop_w, crop_h).to_rgba8();
    let cropped_mask = imageops::crop_imm(mask, x0, y0, crop_w, crop_h).to_image();

    let fw = ((crop_w as f32 * scale).round() as u32).max(1);
    let fh = ((crop_h as f32 * scale).round() as u32).max(1);
    let needs_downscale = fw != crop_w || fh != crop_h;

    let (inf_img, inf_mask) = if needs_downscale {
        (
            imageops::resize(&cropped_img, fw, fh, FilterType::Lanczos3),
            imageops::resize(&cropped_mask, fw, fh, FilterType::Triangle),
        )
    } else {
        (cropped_img.clone(), cropped_mask.clone())
    };

    let align = 32u32;
    let (tensor_w, tensor_h) = match fixed_size {
        Some(size) => (size, size),
        None => (fw.div_ceil(align) * align, fh.div_ceil(align) * align),
    };

    let mut img_tensor = Array::<f32, _>::zeros((1, 3, tensor_h as usize, tensor_w as usize));
    let mut msk_tensor = Array::<f32, _>::zeros((1, 1, tensor_h as usize, tensor_w as usize));

    for y in 0..tensor_h {
        for x in 0..tensor_w {
            let p = inf_img.get_pixel(x.min(fw - 1), y.min(fh - 1));
            let m = inf_mask.get_pixel(x.min(fw - 1), y.min(fh - 1))[0];
            let (y, x) = (y as usize, x as usize);

            img_tensor[[0, 0, y, x]] = p[0] as f32 / 255.0;
            img_tensor[[0, 1, y, x]] = p[1] as f32 / 255.0;
            img_tensor[[0, 2, y, x]] = p[2] as f32 / 255.0;
            msk_tensor[[0, 0, y, x]] = if m > 0 { 1.0 } else { 0.0 };
        }
    }

    let output_tensor = lama_session.run(|session| {
        let outputs = session.run(ort::inputs![
            "image" => TensorRef::from_array_view(&img_tensor)?,
            "mask" => TensorRef::from_array_view(&msk_tensor)?,
        ])?;
        let output = outputs[0].try_extract_array::<f32>()?;
        ensure!(output.iter().all(|v| v.is_finite()), INVALID_OUTPUT);
        Ok(output.to_owned())
    })?;

    let (iw, ih) = (fw as usize, fh as usize);
    let target: Vec<[f32; 3]> = (0..iw * ih)
        .map(|i| {
            let (x, y) = (i % iw, i / iw);
            [0, 1, 2].map(|c| (output_tensor[[0, c, y, x]] / 255.0).clamp(0.0, 1.0))
        })
        .collect();
    let source: Vec<[f32; 3]> = inf_img
        .pixels()
        .map(|p| {
            [
                p[0] as f32 / 255.0,
                p[1] as f32 / 255.0,
                p[2] as f32 / 255.0,
            ]
        })
        .collect();

    let nnf = if needs_downscale {
        let hole: Vec<bool> = inf_mask.pixels().map(|p| p[0] > 0).collect();
        let is_target = dilate_mask(&hole, iw, ih, 1);
        let blocked = dilate_mask(&hole, iw, ih, LAMA_PATCH_RADIUS as usize + 2);
        let r = LAMA_PATCH_RADIUS;
        let is_source: Vec<bool> = (0..iw * ih)
            .map(|i| {
                let (x, y) = ((i % iw) as i32, (i / iw) as i32);
                !blocked[i] && x >= r && y >= r && x < iw as i32 - r && y < ih as i32 - r
            })
            .collect();
        lama_patch_match(&target, &source, iw, ih, &is_target, &is_source, |_, _| 0.0)
    } else {
        None
    };

    let sx = fw as f32 / crop_w as f32;
    let sy = fh as f32 / crop_h as f32;
    let mut final_crop = cropped_img.clone();

    final_crop
        .par_chunks_mut(crop_w as usize * 4)
        .enumerate()
        .for_each(|(y, row)| {
            for x in 0..crop_w as usize {
                let m = cropped_mask.get_pixel(x as u32, y as u32)[0];
                if m == 0 {
                    continue;
                }
                let u = (x as f32 + 0.5) * sx - 0.5;
                let v = (y as f32 + 0.5) * sy - 0.5;
                let mut value = catmull_rom_sample(&target, iw, ih, u, v);

                if let Some(nnf) = &nnf {
                    let (u0, v0) = (u.floor(), v.floor());
                    let (fu, fv) = (u - u0, v - v0);
                    let mut groups = [((0i32, 0i32), 0.0f32, [0.0f32; 3]); 4];
                    let mut group_count = 0;
                    for (cu, cv, wgt) in [
                        (u0, v0, (1.0 - fu) * (1.0 - fv)),
                        (u0 + 1.0, v0, fu * (1.0 - fv)),
                        (u0, v0 + 1.0, (1.0 - fu) * fv),
                        (u0 + 1.0, v0 + 1.0, fu * fv),
                    ] {
                        let cu = (cu as i32).clamp(0, iw as i32 - 1);
                        let cv = (cv as i32).clamp(0, ih as i32 - 1);
                        let Some((su, sv)) = nnf[cv as usize * iw + cu as usize] else {
                            continue;
                        };
                        let qx = x as i32 + ((su - cu) as f32 / sx).round() as i32;
                        let qy = y as i32 + ((sv - cv) as f32 / sy).round() as i32;
                        if qx < 0 || qy < 0 || qx >= crop_w as i32 || qy >= crop_h as i32 {
                            continue;
                        }
                        if cropped_mask.get_pixel(qx as u32, qy as u32)[0] > 0 {
                            continue;
                        }
                        let o = cropped_img.get_pixel(qx as u32, qy as u32);
                        let low = catmull_rom_sample(
                            &source,
                            iw,
                            ih,
                            (qx as f32 + 0.5) * sx - 0.5,
                            (qy as f32 + 0.5) * sy - 0.5,
                        );
                        let detail = [0, 1, 2].map(|c| o[c] as f32 / 255.0 - low[c]);
                        let shift = (qx - x as i32, qy - y as i32);
                        match groups[..group_count].iter_mut().find(|g| g.0 == shift) {
                            Some(g) => g.1 += wgt,
                            None => {
                                groups[group_count] = (shift, wgt, detail);
                                group_count += 1;
                            }
                        }
                    }
                    let norm = groups[..group_count]
                        .iter()
                        .map(|g| g.1 * g.1)
                        .sum::<f32>()
                        .sqrt();
                    if norm > 0.0 {
                        for (_, wgt, detail) in &groups[..group_count] {
                            for c in 0..3 {
                                value[c] += wgt * detail[c] / norm;
                            }
                        }
                    }
                }

                let alpha = m as f32 / 255.0;
                let px = &mut row[x * 4..x * 4 + 3];
                for c in 0..3 {
                    px[c] = (value[c].clamp(0.0, 1.0) * 255.0 * alpha
                        + px[c] as f32 * (1.0 - alpha))
                        .round() as u8;
                }
            }
        });

    Ok((final_crop, x0, y0))
}
