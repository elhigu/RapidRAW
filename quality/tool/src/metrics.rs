use image::codecs::jpeg::JpegEncoder;
use image::{ImageReader, RgbImage};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use ssimulacra2::{ColorPrimaries, Rgb, TransferCharacteristic, compute_frame_ssimulacra2};
use std::path::Path;

pub struct Img {
    pub width: usize,
    pub height: usize,
    pub data: Vec<f32>,
    pub note: Option<String>,
}

impl Img {
    fn pixel(&self, x: usize, y: usize) -> [f32; 3] {
        let i = (y * self.width + x) * 3;
        [self.data[i], self.data[i + 1], self.data[i + 2]]
    }
}

pub fn load(path: &Path) -> Result<Img, String> {
    let is_jxl = path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("jxl"));
    if is_jxl {
        return load_jxl(path).or_else(|e| {
            let mut img =
                load_with_djxl(path).map_err(|d| format!("{}: {e}; {d}", path.display()))?;
            img.note = Some(format!("decoded with djxl (jxl-oxide failed: {e})"));
            Ok(img)
        });
    }
    let mut reader = ImageReader::open(path)
        .and_then(|r| r.with_guessed_format())
        .map_err(|e| format!("{}: {e}", path.display()))?;
    reader.no_limits();
    let image = reader
        .decode()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let rgb = image.into_rgb32f();
    Ok(Img {
        width: rgb.width() as usize,
        height: rgb.height() as usize,
        data: rgb.into_raw(),
        note: None,
    })
}

fn load_jxl(path: &Path) -> Result<Img, String> {
    use jxl_oxide::{EnumColourEncoding, JxlImage, RenderingIntent};
    let mut image = JxlImage::builder().open(path).map_err(|e| e.to_string())?;
    image.request_color_encoding(EnumColourEncoding::srgb(RenderingIntent::Relative));
    let render = image.render_frame(0).map_err(|e| e.to_string())?;
    let frame = render.image_all_channels();
    let channels = frame.channels();
    let data = frame
        .buf()
        .chunks_exact(channels)
        .flat_map(|p| [p[0], p[1], p[2]])
        .collect();
    Ok(Img {
        width: frame.width(),
        height: frame.height(),
        data,
        note: None,
    })
}

fn load_with_djxl(path: &Path) -> Result<Img, String> {
    let png = std::env::temp_dir().join(format!("rapidraw-quality-{}.png", std::process::id()));
    let status = std::process::Command::new("djxl")
        .arg(path)
        .arg(&png)
        .arg("--bits_per_sample=16")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map_err(|e| format!("djxl: {e}"))?;
    let img = if status.success() {
        load(&png)
    } else {
        Err(format!("djxl failed: {status}"))
    };
    let _ = std::fs::remove_file(&png);
    img
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Comparison {
    pub identical: bool,
    pub psnr: Option<f64>,
    pub ssimulacra2: Option<f64>,
    pub delta_e_mean: f64,
    pub delta_e_p99: f64,
    pub delta_e_max: f64,
    pub black_blocks: f64,
}

pub struct Compared {
    pub comparison: Comparison,
    pub heatmap: Option<RgbImage>,
}

const HEATMAP_WIDTH: usize = 320;
const HEATMAP_SCALE: f32 = 10.0;
const HISTOGRAM_STEP: f32 = 0.01;
const HISTOGRAM_BINS: usize = 10_000;

pub fn compare(a: &Img, b: &Img, ssim: bool) -> Result<Compared, String> {
    if (a.width, a.height) != (b.width, b.height) {
        return Err(format!(
            "size differs: {}x{} vs {}x{}",
            a.width, a.height, b.width, b.height
        ));
    }
    if a.data == b.data {
        return Ok(Compared {
            comparison: Comparison {
                identical: true,
                ssimulacra2: Some(100.0),
                ..Default::default()
            },
            heatmap: None,
        });
    }
    let (w, h) = (a.width, a.height);
    let factor = w.div_ceil(HEATMAP_WIDTH).max(1);
    let (hw, hh) = (w.div_ceil(factor), h.div_ceil(factor));

    struct Band {
        sum: f64,
        sq: f64,
        max: f32,
        histogram: Vec<u32>,
        cells: Vec<f32>,
    }
    let bands: Vec<Band> = (0..hh)
        .into_par_iter()
        .map(|by| {
            let mut band = Band {
                sum: 0.0,
                sq: 0.0,
                max: 0.0,
                histogram: vec![0; HISTOGRAM_BINS + 1],
                cells: vec![0.0; hw],
            };
            for y in by * factor..((by + 1) * factor).min(h) {
                for x in 0..w {
                    let (pa, pb) = (a.pixel(x, y), b.pixel(x, y));
                    for c in 0..3 {
                        let d = (pa[c] - pb[c]) as f64;
                        band.sq += d * d;
                    }
                    let de = ciede2000(lab(pa), lab(pb));
                    band.sum += de as f64;
                    band.max = band.max.max(de);
                    let bin = ((de / HISTOGRAM_STEP) as usize).min(HISTOGRAM_BINS);
                    band.histogram[bin] += 1;
                    let cell = &mut band.cells[x / factor];
                    *cell = cell.max(de);
                }
            }
            band
        })
        .collect();

    let pixels = (w * h) as f64;
    let mut histogram = vec![0u64; HISTOGRAM_BINS + 1];
    let (mut sum, mut sq, mut max) = (0.0, 0.0, 0.0f32);
    let mut heatmap = RgbImage::new(hw as u32, hh as u32);
    for (by, band) in bands.iter().enumerate() {
        sum += band.sum;
        sq += band.sq;
        max = max.max(band.max);
        for (bin, count) in band.histogram.iter().enumerate() {
            histogram[bin] += *count as u64;
        }
        for (bx, value) in band.cells.iter().enumerate() {
            heatmap.put_pixel(
                bx as u32,
                by as u32,
                image::Rgb(colormap(value / HEATMAP_SCALE)),
            );
        }
    }
    let target = (pixels * 0.99).ceil() as u64;
    let mut seen = 0;
    let mut p99 = HISTOGRAM_BINS as f32 * HISTOGRAM_STEP;
    for (bin, count) in histogram.iter().enumerate() {
        seen += count;
        if seen >= target {
            p99 = (bin + 1) as f32 * HISTOGRAM_STEP;
            break;
        }
    }
    let mse = sq / (pixels * 3.0);
    let psnr = (mse > 0.0).then(|| 10.0 * (1.0 / mse).log10());
    let ssimulacra2 = if ssim && max >= 1.0 {
        ssimulacra2(a, b)?
    } else {
        None
    };
    Ok(Compared {
        comparison: Comparison {
            identical: false,
            psnr,
            ssimulacra2,
            delta_e_mean: sum / pixels,
            delta_e_p99: p99.min(max) as f64,
            delta_e_max: max as f64,
            black_blocks: black_blocks(a, b).max(black_blocks(b, a)),
        },
        heatmap: (max >= 1.0).then_some(heatmap),
    })
}

fn ssimulacra2(a: &Img, b: &Img) -> Result<Option<f64>, String> {
    if a.width < 8 || a.height < 8 {
        return Ok(None);
    }
    let quantize = |img: &Img| -> Vec<u8> { img.data.par_iter().map(|v| to_u8(*v)).collect() };
    let (qa, qb) = (quantize(a), quantize(b));
    if qa == qb {
        return Ok(Some(100.0));
    }
    let frame = |q: &[u8], img: &Img| {
        Rgb::new(
            q.as_chunks::<3>()
                .0
                .iter()
                .map(|p| p.map(|v| v as f32 / 255.0))
                .collect(),
            img.width,
            img.height,
            TransferCharacteristic::SRGB,
            ColorPrimaries::BT709,
        )
        .map_err(|e| format!("ssimulacra2: {e:?}"))
    };
    compute_frame_ssimulacra2(frame(&qa, a)?, frame(&qb, b)?)
        .map(Some)
        .map_err(|e| format!("ssimulacra2: {e:?}"))
}

const BLOCK: usize = 32;
const BLACK: f32 = 2.0 / 255.0;
const NOT_DARK: f32 = 8.0 / 255.0;

pub fn black_blocks(test: &Img, reference: &Img) -> f64 {
    let (bw, bh) = (test.width / BLOCK, test.height / BLOCK);
    if bw == 0 || bh == 0 {
        return 0.0;
    }
    let sx = reference.width as f64 / test.width as f64;
    let sy = reference.height as f64 / test.height as f64;
    let found: usize = (0..bh)
        .into_par_iter()
        .map(|by| {
            (0..bw)
                .filter(|&bx| {
                    let mut peak = 0.0f32;
                    for y in by * BLOCK..(by + 1) * BLOCK {
                        for x in bx * BLOCK..(bx + 1) * BLOCK {
                            let p = test.pixel(x, y);
                            peak = peak.max(p[0].max(p[1]).max(p[2]));
                        }
                    }
                    if peak > BLACK {
                        return false;
                    }
                    let x0 = (bx as f64 * BLOCK as f64 * sx) as usize;
                    let y0 = (by as f64 * BLOCK as f64 * sy) as usize;
                    let x1 = (((bx + 1) * BLOCK) as f64 * sx) as usize;
                    let y1 = (((by + 1) * BLOCK) as f64 * sy) as usize;
                    let (x1, y1) = (x1.min(reference.width), y1.min(reference.height));
                    let mut total = 0.0f64;
                    for y in y0..y1 {
                        for x in x0..x1 {
                            let p = reference.pixel(x, y);
                            total += p[0].max(p[1]).max(p[2]) as f64;
                        }
                    }
                    let count = ((x1 - x0) * (y1 - y0)).max(1) as f64;
                    total / count > NOT_DARK as f64
                })
                .count()
        })
        .sum();
    found as f64 / (bw * bh) as f64
}

fn linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn lab(p: [f32; 3]) -> [f32; 3] {
    let (r, g, b) = (linear(p[0]), linear(p[1]), linear(p[2]));
    let x = (0.4124564 * r + 0.3575761 * g + 0.1804375 * b) / 0.95047;
    let y = 0.2126729 * r + 0.7151522 * g + 0.0721750 * b;
    let z = (0.0193339 * r + 0.119_192 * g + 0.9503041 * b) / 1.08883;
    let f = |t: f32| {
        if t > 216.0 / 24389.0 {
            t.cbrt()
        } else {
            (24389.0 / 27.0 * t + 16.0) / 116.0
        }
    };
    let (fx, fy, fz) = (f(x), f(y), f(z));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

fn ciede2000(lab1: [f32; 3], lab2: [f32; 3]) -> f32 {
    use std::f32::consts::PI;
    let [l1, a1, b1] = lab1;
    let [l2, a2, b2] = lab2;
    let c1 = (a1 * a1 + b1 * b1).sqrt();
    let c2 = (a2 * a2 + b2 * b2).sqrt();
    let c_mean7 = ((c1 + c2) / 2.0).powi(7);
    let g = 0.5 * (1.0 - (c_mean7 / (c_mean7 + 25f32.powi(7))).sqrt());
    let (a1p, a2p) = ((1.0 + g) * a1, (1.0 + g) * a2);
    let (c1p, c2p) = ((a1p * a1p + b1 * b1).sqrt(), (a2p * a2p + b2 * b2).sqrt());
    let hue = |b: f32, a: f32| {
        if a == 0.0 && b == 0.0 {
            0.0
        } else {
            let h = b.atan2(a);
            if h < 0.0 { h + 2.0 * PI } else { h }
        }
    };
    let (h1p, h2p) = (hue(b1, a1p), hue(b2, a2p));
    let dl = l2 - l1;
    let dc = c2p - c1p;
    let dh = if c1p * c2p == 0.0 {
        0.0
    } else {
        let d = h2p - h1p;
        if d > PI {
            d - 2.0 * PI
        } else if d < -PI {
            d + 2.0 * PI
        } else {
            d
        }
    };
    let dh_big = 2.0 * (c1p * c2p).sqrt() * (dh / 2.0).sin();
    let l_mean = (l1 + l2) / 2.0;
    let c_mean = (c1p + c2p) / 2.0;
    let h_mean = if c1p * c2p == 0.0 {
        h1p + h2p
    } else if (h1p - h2p).abs() <= PI {
        (h1p + h2p) / 2.0
    } else if h1p + h2p < 2.0 * PI {
        (h1p + h2p + 2.0 * PI) / 2.0
    } else {
        (h1p + h2p - 2.0 * PI) / 2.0
    };
    let t = 1.0 - 0.17 * (h_mean - PI / 6.0).cos()
        + 0.24 * (2.0 * h_mean).cos()
        + 0.32 * (3.0 * h_mean + PI / 30.0).cos()
        - 0.20 * (4.0 * h_mean - 63.0 * PI / 180.0).cos();
    let d_theta = PI / 6.0 * (-((h_mean.to_degrees() - 275.0) / 25.0).powi(2)).exp();
    let c_mean7 = c_mean.powi(7);
    let rc = 2.0 * (c_mean7 / (c_mean7 + 25f32.powi(7))).sqrt();
    let l50 = (l_mean - 50.0).powi(2);
    let sl = 1.0 + 0.015 * l50 / (20.0 + l50).sqrt();
    let sc = 1.0 + 0.045 * c_mean;
    let sh = 1.0 + 0.015 * c_mean * t;
    let rt = -(2.0 * d_theta).sin() * rc;
    ((dl / sl).powi(2) + (dc / sc).powi(2) + (dh_big / sh).powi(2) + rt * (dc / sc) * (dh_big / sh))
        .max(0.0)
        .sqrt()
}

fn colormap(v: f32) -> [u8; 3] {
    const STOPS: [[f32; 3]; 5] = [
        [0.0, 0.0, 4.0],
        [87.0, 16.0, 110.0],
        [188.0, 55.0, 84.0],
        [249.0, 142.0, 9.0],
        [252.0, 255.0, 164.0],
    ];
    let v = v.clamp(0.0, 1.0) * (STOPS.len() - 1) as f32;
    let i = (v as usize).min(STOPS.len() - 2);
    let t = v - i as f32;
    let mut out = [0u8; 3];
    for c in 0..3 {
        out[c] = (STOPS[i][c] + (STOPS[i + 1][c] - STOPS[i][c]) * t).round() as u8;
    }
    out
}

fn to_u8(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

pub fn crop(img: &Img, cx: f64, cy: f64, size: usize) -> RgbImage {
    let (w, h) = (size.min(img.width), size.min(img.height));
    let x0 = ((cx * img.width as f64) as usize)
        .saturating_sub(w / 2)
        .min(img.width - w);
    let y0 = ((cy * img.height as f64) as usize)
        .saturating_sub(h / 2)
        .min(img.height - h);
    RgbImage::from_fn(w as u32, h as u32, |x, y| {
        let p = img.pixel(x0 + x as usize, y0 + y as usize);
        image::Rgb([to_u8(p[0]), to_u8(p[1]), to_u8(p[2])])
    })
}

pub fn thumbnail(img: &Img, width: usize) -> RgbImage {
    let factor = img.width.div_ceil(width).max(1);
    let (tw, th) = (img.width / factor, img.height / factor);
    let rows: Vec<Vec<[u8; 3]>> = (0..th)
        .into_par_iter()
        .map(|ty| {
            (0..tw)
                .map(|tx| {
                    let mut acc = [0.0f32; 3];
                    for y in ty * factor..(ty + 1) * factor {
                        for x in tx * factor..(tx + 1) * factor {
                            let p = img.pixel(x, y);
                            for c in 0..3 {
                                acc[c] += linear(p[c]);
                            }
                        }
                    }
                    let n = (factor * factor) as f32;
                    acc.map(|v| to_u8(encode(v / n)))
                })
                .collect()
        })
        .collect();
    RgbImage::from_fn(tw as u32, th as u32, |x, y| {
        image::Rgb(rows[y as usize][x as usize])
    })
}

fn encode(v: f32) -> f32 {
    if v <= 0.0031308 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

pub fn save_jpeg(image: &RgbImage, path: &Path, quality: u8) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    JpegEncoder::new_with_quality(std::io::BufWriter::new(file), quality)
        .encode_image(image)
        .map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ciede2000_matches_reference_pairs() {
        let pairs = [
            ([50.0, 2.6772, -79.7751], [50.0, 0.0, -82.7485], 2.0425),
            ([50.0, 3.1571, -77.2803], [50.0, 0.0, -82.7485], 2.8615),
            ([50.0, -1.0, 2.0], [50.0, 0.0, 0.0], 2.3669),
            ([50.0, 2.5, 0.0], [73.0, 25.0, -18.0], 27.1492),
            (
                [60.2574, -34.0099, 36.2677],
                [60.4626, -34.1751, 39.4387],
                1.2644,
            ),
        ];
        for (a, b, expected) in pairs {
            let de = ciede2000(a, b);
            assert!((de - expected).abs() < 1e-3, "{de} vs {expected}");
        }
    }
}
