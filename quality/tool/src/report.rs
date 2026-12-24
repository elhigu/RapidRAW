use crate::metrics::Comparison;
use crate::{Case, CaseKind, OPTIONAL, PROVIDERS, Results, Run, TestImage};
use std::fmt::Write;

type Cmp = Option<Result<Comparison, String>>;

fn num(v: Option<f64>, digits: usize) -> String {
    v.map_or("–".into(), |v| format!("{v:.digits$}"))
}

fn pct(v: f64) -> String {
    if v == 0.0 {
        "0".into()
    } else {
        format!("{:.2} %", v * 100.0)
    }
}

fn short(text: &str, len: usize) -> String {
    let text = text.replace('|', "/").replace('\n', " ");
    if text.chars().count() > len {
        format!("{}…", text.chars().take(len).collect::<String>())
    } else {
        text
    }
}

fn short_adapter(adapter: &str) -> String {
    match (
        adapter.split(" (Vulkan").next(),
        adapter.split("driver: ").nth(1),
    ) {
        (Some(name), Some(driver)) => format!("{name}, {}", driver.trim_end_matches(')')),
        _ => adapter.to_string(),
    }
}

fn img(path: &str, width: u32) -> String {
    format!("<a href=\"{path}\"><img src=\"{path}\" width=\"{width}\"></a>")
}

fn cmp_cells(c: &Cmp) -> String {
    match c {
        None => "| – | – | – | – | – | –".into(),
        Some(Err(e)) => format!("| {} | | | | |", short(e, 60)),
        Some(Ok(c)) if c.identical => "| identical | 100 | 0 | 0 | 0 | 0".into(),
        Some(Ok(c)) => format!(
            "| {} | {} | {:.2} | {:.2} | {:.1} | {}",
            num(c.psnr, 1),
            num(c.ssimulacra2, 1),
            c.delta_e_mean,
            c.delta_e_p99,
            c.delta_e_max,
            pct(c.black_blocks)
        ),
    }
}

fn cmp_short(c: &Comparison) -> String {
    if c.identical {
        return "identical".into();
    }
    let mut s = if c.delta_e_max < 1.0 {
        format!("max ΔE {:.2}", c.delta_e_max)
    } else {
        format!(
            "ΔE {:.2} (p99 {:.1}, max {:.0}), S2 {}",
            c.delta_e_mean,
            c.delta_e_p99,
            c.delta_e_max,
            num(c.ssimulacra2, 1)
        )
    };
    if c.black_blocks > 0.0 {
        let _ = write!(s, ", **black {}**", pct(c.black_blocks));
    }
    s
}

fn badness(c: &Comparison) -> (f64, f64, f64) {
    (
        c.black_blocks,
        100.0 - c.ssimulacra2.unwrap_or(100.0),
        c.delta_e_mean,
    )
}

fn worst<'a>(runs: impl Iterator<Item = &'a Run>, pick: fn(&Run) -> &Cmp) -> String {
    let mut error = None;
    let mut found: Option<(&str, &Comparison)> = None;
    for run in runs {
        match pick(run) {
            Some(Err(e)) => error = error.or(Some(e)),
            Some(Ok(c)) if found.is_none_or(|(_, w)| badness(c) > badness(w)) => {
                found = Some((&run.image, c));
            }
            _ => {}
        }
    }
    match (found, error) {
        (_, Some(e)) => short(e, 40),
        (Some((_, c)), None) if c.identical || c.delta_e_max < 1.0 => cmp_short(c),
        (Some((image, c)), None) => format!("{image}: {}", cmp_short(c)),
        (None, None) => "–".into(),
    }
}

fn image_label(images: &[TestImage], id: &str) -> String {
    images
        .iter()
        .find(|i| i.id == id)
        .map_or(id.to_string(), |i| i.id.clone())
}

fn run_of<'a>(r: &'a Results, provider: &str, case: &str, image: &str) -> Option<&'a Run> {
    r.runs
        .iter()
        .find(|run| run.provider == provider && run.case == case && run.image == image)
}

fn status_cell(run: &Run) -> String {
    match run.status.as_str() {
        "ok" => "ok".into(),
        other => format!("**{other}**"),
    }
}

pub fn run_page(
    r: &Results,
    images: &[TestImage],
    cases: &[Case],
    notes: Option<String>,
) -> String {
    let mut s = String::new();
    let m = |k: &str| r.meta.get(k).cloned().unwrap_or_else(|| "–".into());
    let adapter = r
        .runs
        .iter()
        .find_map(|run| run.adapter.clone())
        .unwrap_or_else(|| "–".into());
    let _ = writeln!(s, "# RapidRAW quality results: {}\n", r.label);
    let _ = writeln!(
        s,
        "[All results](../../RESULTS.md) · [How the suite works](../../README.md)\n"
    );
    let _ = writeln!(s, "| | |\n|---|---|");
    match m("kind").as_str() {
        "release" => {
            let _ = writeln!(
                s,
                "| Build | official release `{}` (`{}`, sha256 `{}`) |",
                m("tag"),
                m("package"),
                m("package_sha256")
            );
        }
        "deb" => {
            let _ = writeln!(
                s,
                "| Build | package `{}` (sha256 `{}`) |",
                m("package"),
                m("package_sha256")
            );
        }
        _ => {
            let _ = writeln!(
                s,
                "| Build | binary `{}` (sha256 `{}`) |",
                m("binary"),
                m("binary_sha256")
            );
        }
    }
    let _ = writeln!(s, "| App version | {} |", m("app_version"));
    let _ = writeln!(s, "| GPU | {} |", adapter);
    if r.meta.contains_key("container_base") {
        let _ = writeln!(
            s,
            "| Container | ubuntu:24.04 `{}`, mesa-vulkan-drivers {} |",
            m("container_base"),
            m("mesa")
        );
    }
    let _ = writeln!(
        s,
        "| Host | {}, Linux {}, power profile {} |",
        m("host_cpu"),
        m("host_kernel"),
        m("power_profile")
    );
    let _ = writeln!(s, "| Run | {} (suite {}) |", m("date"), m("suite_commit"));
    let _ = writeln!(
        s,
        "| Features found | {} |",
        m("features").replace(',', ", ")
    );
    let _ = writeln!(
        s,
        "| Compared against | {} |\n",
        r.baseline
            .as_ref()
            .map_or("–".into(), |b| format!("[{b}](../{b}/README.md)"))
    );
    let _ = writeln!(
        s,
        "`cpu` runs use the settings `aiGpuAcceleration: false` and `rawDecoding: cpu`; `gpu` runs use the defaults (GPU AI and automatic raw decoding). \
         Times are wall-clock seconds of one headless export including app start, on a shared machine; the load average before and after is listed, so treat them as indicative.\n"
    );

    if let Some(notes) = notes {
        let _ = writeln!(s, "## Notes\n\n{}\n", notes.trim());
    }

    let _ = writeln!(s, "## Runs\n");
    let _ = writeln!(
        s,
        "| Case | Image | Provider | Status | Time (s) | Load | Raw decoding | AI | Output |"
    );
    let _ = writeln!(s, "|---|---|---|---|---:|---|---|---|---|");
    for run in &r.runs {
        let output = match (&run.width, &run.bytes) {
            (Some(w), Some(b)) => format!(
                "{}x{}, {:.1} MB",
                w,
                run.height.unwrap_or(0),
                *b as f64 / 1e6
            ),
            _ => run
                .error
                .as_deref()
                .map(|e| short(e, 120))
                .unwrap_or_default(),
        };
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} | {}–{} | {} | {} | {} |",
            run.case,
            image_label(images, &run.image),
            run.provider,
            status_cell(run),
            num(run.seconds, 1),
            num(run.load_before, 1),
            num(run.load_after, 1),
            run.raw_decoding.as_deref().unwrap_or("–"),
            run.ai.as_deref().unwrap_or("–"),
            output
        );
    }

    let _ = writeln!(s, "\n## GPU against CPU\n");
    let _ = writeln!(
        s,
        "The outputs on the graphics card compared with the `cpu` output of the same build. PSNR and ΔE (CIEDE2000) are computed on the full image; \
         black blocks is the share of 32 px blocks that are pure black in one output but not dark in the other. \
         Heat maps show the largest ΔE per area (black 0, yellow 10 or more).\n"
    );
    let _ = writeln!(
        s,
        "| Case | Image | Provider | PSNR (dB) | SSIMULACRA2 | ΔE mean | ΔE p99 | ΔE max | Black blocks | Heat map |"
    );
    let _ = writeln!(s, "|---|---|---|---:|---:|---:|---:|---:|---:|---|");
    for run in r.runs.iter().filter(|run| run.vs_cpu.is_some()) {
        let _ = writeln!(
            s,
            "| {} | {} | {} {} | {} |",
            run.case,
            image_label(images, &run.image),
            run.provider,
            cmp_cells(&run.vs_cpu),
            run.heatmap_vs_cpu
                .as_deref()
                .map(|p| img(p, 160))
                .unwrap_or_default()
        );
    }

    if let Some(base) = &r.baseline {
        let _ = writeln!(s, "\n## Changes against {base}\n");
        if r.runs.iter().any(|run| run.vs_baseline.is_some()) {
            let _ = writeln!(
                s,
                "| Case | Image | Provider | PSNR (dB) | SSIMULACRA2 | ΔE mean | ΔE p99 | ΔE max | Black blocks | Heat map |"
            );
            let _ = writeln!(s, "|---|---|---|---:|---:|---:|---:|---:|---:|---|");
        } else {
            let _ = writeln!(s, "No outputs of {base} were available to compare with.");
        }
        for run in r.runs.iter().filter(|run| run.vs_baseline.is_some()) {
            let _ = writeln!(
                s,
                "| {} | {} | {} {} | {} |",
                run.case,
                image_label(images, &run.image),
                run.provider,
                cmp_cells(&run.vs_baseline),
                run.heatmap_vs_baseline
                    .as_deref()
                    .map(|p| img(p, 160))
                    .unwrap_or_default()
            );
        }
    }

    let ai_cases: Vec<&Case> = cases.iter().filter(|c| c.kind == CaseKind::Ai).collect();
    if r.runs
        .iter()
        .any(|run| ai_cases.iter().any(|c| c.id == run.case))
    {
        let _ = writeln!(s, "\n## AI passes\n");
        let _ = writeln!(
            s,
            "New black blocks: share of 32 px blocks that are pure black in the AI output but not dark in the plain develop of the same provider.\n"
        );
        let _ = writeln!(
            s,
            "| Case | Image | Provider | Status | Time (s) | AI | Models | New black blocks |"
        );
        let _ = writeln!(s, "|---|---|---|---|---:|---|---|---:|");
        for run in r
            .runs
            .iter()
            .filter(|run| ai_cases.iter().any(|c| c.id == run.case))
        {
            let _ = writeln!(
                s,
                "| {} | {} | {} | {} | {} | {} | {} | {} |",
                run.case,
                image_label(images, &run.image),
                run.provider,
                status_cell(run),
                num(run.seconds, 1),
                run.ai.as_deref().unwrap_or("–"),
                run.models.join(", "),
                run.new_black_blocks.map_or("–".into(), pct)
            );
        }
        let _ = writeln!(
            s,
            "\n| Case | Image | Develop (gpu) | gpu | cpu |\n|---|---|---|---|---|"
        );
        for case in &ai_cases {
            let mut ids: Vec<&str> = r
                .runs
                .iter()
                .filter(|run| run.case == case.id)
                .map(|run| run.image.as_str())
                .collect();
            ids.dedup();
            for id in ids {
                let crop = |provider: &str, case: &str| {
                    run_of(r, provider, case, id)
                        .and_then(|run| run.crop.as_deref())
                        .map(|p| img(p, 240))
                        .unwrap_or_else(|| "–".into())
                };
                let _ = writeln!(
                    s,
                    "| {} | {} | {} | {} | {} |",
                    case.id,
                    id,
                    crop("gpu", "develop"),
                    crop("gpu", &case.id),
                    crop("cpu", &case.id)
                );
            }
        }
    }

    let encodes: Vec<&Run> = r
        .runs
        .iter()
        .filter(|run| {
            cases
                .iter()
                .any(|c| c.id == run.case && c.kind == CaseKind::Encode)
        })
        .collect();
    if !encodes.is_empty() {
        let _ = writeln!(s, "\n## Encodings\n");
        let _ = writeln!(
            s,
            "Each encoding compared with the 16-bit TIFF develop of the same build and provider.\n"
        );
        let _ = writeln!(
            s,
            "| Image | Case | Size (KB) | Bits per pixel | PSNR (dB) | SSIMULACRA2 | ΔE mean | ΔE p99 | ΔE max | Black blocks | Note |"
        );
        let _ = writeln!(s, "|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---|");
        for run in encodes {
            let _ = writeln!(
                s,
                "| {} | {} | {} | {} {} | {} |",
                image_label(images, &run.image),
                run.case,
                run.bytes
                    .map_or("–".into(), |b| format!("{:.0}", b as f64 / 1024.0)),
                bpp(run).map_or("–".into(), |v| format!("{v:.2}")),
                cmp_cells(&run.vs_develop),
                run.note
                    .as_deref()
                    .map(|n| short(n.split(" (").next().unwrap_or(n), 80))
                    .unwrap_or_default()
            );
        }
    }

    let _ = writeln!(s, "\n## Develop crops\n");
    let _ = writeln!(s, "| Image | Thumbnail | gpu | cpu |\n|---|---|---|---|");
    for image in images {
        let Some(gpu) = run_of(r, "gpu", "develop", &image.id) else {
            continue;
        };
        let cpu = run_of(r, "cpu", "develop", &image.id);
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} |",
            image.id,
            gpu.thumbnail
                .as_deref()
                .map(|p| img(p, 200))
                .unwrap_or_default(),
            gpu.crop.as_deref().map(|p| img(p, 200)).unwrap_or_default(),
            cpu.and_then(|c| c.crop.as_deref())
                .map(|p| img(p, 200))
                .unwrap_or_default()
        );
    }
    s
}

fn bpp(run: &Run) -> Option<f64> {
    Some(run.bytes? as f64 * 8.0 / (run.width? * run.height?) as f64)
}

pub fn index_page(
    all: &[Results],
    images: &[TestImage],
    cases: &[Case],
    notes: &[(String, String)],
) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "# RapidRAW image quality results\n");
    let _ = writeln!(
        s,
        "Generated by the [quality suite](README.md). Every build exports the same raw files headlessly with `cpu` and `gpu` settings; \
         the tables compare GPU with CPU output, each build with the build before it, the AI passes and the encoders. \
         Details, heat maps and crops are on each build's page.\n"
    );

    if !notes.is_empty() {
        let _ = writeln!(s, "## Notes\n");
        for (label, text) in notes {
            let _ = writeln!(s, "### {label}\n\n{}\n", text.trim());
        }
    }

    let _ = writeln!(s, "## Builds\n");
    let _ = writeln!(
        s,
        "| Build | Version | Run | GPU and driver | Compared against | Runs | Details |"
    );
    let _ = writeln!(s, "|---|---|---|---|---|---|---|");
    for r in all {
        let ok = r.runs.iter().filter(|run| run.status == "ok").count();
        let failed = r.runs.len() - ok;
        let adapter = r
            .runs
            .iter()
            .find_map(|run| run.adapter.clone())
            .unwrap_or_default();
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} | {} ok{} | [page](results/{}/README.md) |",
            r.label,
            r.meta.get("app_version").map_or("–", String::as_str),
            r.meta.get("date").map_or("–", |d| &d[..d.len().min(10)]),
            short_adapter(&adapter),
            r.baseline.as_deref().unwrap_or("–"),
            ok,
            if failed > 0 {
                format!(", **{failed} failed**")
            } else {
                String::new()
            },
            r.label
        );
    }

    let _ = writeln!(s, "\n## Test images\n");
    let _ = writeln!(
        s,
        "| Image | Id | Camera | Notes | Source |\n|---|---|---|---|---|"
    );
    for image in images {
        let thumb = all
            .iter()
            .rev()
            .find_map(|r| {
                run_of(r, "gpu", "develop", &image.id)
                    .and_then(|run| run.thumbnail.clone())
                    .map(|p| (r, p))
            })
            .map(|(r, p)| img(&format!("results/{}/{}", r.label, p), 200))
            .unwrap_or_default();
        let source = if image.source == "local" {
            "photo by the suite author, used with permission (not distributed)".to_string()
        } else {
            format!("[raw.pixls.us]({}) (CC0)", image.source.replace(' ', "%20"))
        };
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} |",
            thumb, image.id, image.camera, image.notes, source
        );
    }

    let headed = |s: &mut String, title: &str, cols: &[String]| {
        let _ = writeln!(s, "\n## {title}\n");
        let _ = writeln!(s, "| Build | {} |", cols.join(" | "));
        let _ = writeln!(s, "|---|{}", "---|".repeat(cols.len()));
    };
    let case_ids: Vec<String> = cases
        .iter()
        .filter(|c| c.kind != CaseKind::Encode)
        .map(|c| c.id.clone())
        .collect();

    headed(
        &mut s,
        "Export time in seconds (gpu / cpu settings)",
        &case_ids,
    );
    for r in all {
        let cells: Vec<String> = case_ids
            .iter()
            .map(|case| {
                PROVIDERS
                    .iter()
                    .rev()
                    .map(|provider| {
                        let runs: Vec<&Run> = r
                            .runs
                            .iter()
                            .filter(|run| run.case == *case && run.provider == *provider)
                            .collect();
                        if runs.is_empty() {
                            "n/a".into()
                        } else if runs.iter().any(|run| run.status != "ok") {
                            format!(
                                "**{}**",
                                runs.iter().find(|run| run.status != "ok").unwrap().status
                            )
                        } else {
                            format!(
                                "{:.0}",
                                runs.iter().filter_map(|run| run.seconds).sum::<f64>()
                            )
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" / ")
            })
            .collect();
        let _ = writeln!(s, "| {} | {} |", r.label, cells.join(" | "));
    }
    let _ = writeln!(
        s,
        "\n`develop` is the sum over all images. Machine load varies between runs, see the build pages."
    );

    headed(&mut s, "GPU against CPU (worst image)", &case_ids);
    for r in all {
        let cells: Vec<String> = case_ids
            .iter()
            .map(|case| {
                worst(
                    r.runs
                        .iter()
                        .filter(|run| run.case == *case && run.provider == "gpu"),
                    |run| &run.vs_cpu,
                )
            })
            .collect();
        let _ = writeln!(s, "| {} | {} |", r.label, cells.join(" | "));
    }
    let _ = writeln!(
        s,
        "\nΔE is the mean CIEDE2000 difference with its 99th percentile and maximum, S2 is SSIMULACRA2 (100 = identical, 90 and above is visually lossless). The worst image is the one with the most black blocks, then the lowest SSIMULACRA2, then the highest mean ΔE. When no pixel differs by ΔE 1 or more only the maximum is shown."
    );

    let optional: Vec<(&Results, &Run)> = all
        .iter()
        .flat_map(|r| r.runs.iter().map(move |run| (r, run)))
        .filter(|(_, run)| OPTIONAL.contains(&run.provider.as_str()))
        .collect();
    if !optional.is_empty() {
        let _ = writeln!(s, "\n## Optional GPU settings of the fork\n");
        let _ = writeln!(
            s,
            "`half` turns on Half Precision, `migraphx` turns on Half Precision and AMD MIGraphX with the models already compiled.\n"
        );
        let _ = writeln!(
            s,
            "| Build | Case | Image | Settings | AI | Time (s) | gpu settings (s) | Against CPU | New black blocks |\n|---|---|---|---|---|---:|---:|---|---:|"
        );
        for (r, run) in optional {
            let _ = writeln!(
                s,
                "| {} | {} | {} | {} | {} | {} | {} | {} | {} |",
                r.label,
                run.case,
                run.image,
                run.provider,
                run.ai.as_deref().unwrap_or("–"),
                if run.status == "ok" {
                    num(run.seconds, 0)
                } else {
                    format!("**{}**", run.status)
                },
                num(
                    run_of(r, "gpu", &run.case, &run.image).and_then(|gpu| gpu.seconds),
                    0
                ),
                worst(std::iter::once(run), |run| &run.vs_cpu),
                run.new_black_blocks.map_or("–".into(), pct)
            );
        }
    }

    for provider in PROVIDERS.iter().rev() {
        headed(
            &mut s,
            &format!("Changes against the previous build ({provider} settings, worst image)"),
            &case_ids,
        );
        for r in all {
            let cells: Vec<String> = case_ids
                .iter()
                .map(|case| {
                    worst(
                        r.runs
                            .iter()
                            .filter(|run| run.case == *case && run.provider == *provider),
                        |run| &run.vs_baseline,
                    )
                })
                .collect();
            let _ = writeln!(
                s,
                "| {} (vs {}) | {} |",
                r.label,
                r.baseline.as_deref().unwrap_or("–"),
                cells.join(" | ")
            );
        }
    }

    let ai: Vec<&Case> = cases.iter().filter(|c| c.kind == CaseKind::Ai).collect();
    let ai_cols: Vec<String> = ai
        .iter()
        .flat_map(|c| PROVIDERS.iter().rev().map(move |p| format!("{} {p}", c.id)))
        .collect();
    headed(
        &mut s,
        "AI passes: status, AI path and new black blocks",
        &ai_cols,
    );
    for r in all {
        let cells: Vec<String> = ai
            .iter()
            .flat_map(|c| PROVIDERS.iter().rev().map(move |p| (c, *p)))
            .map(|(c, p)| {
                let runs: Vec<&Run> = r
                    .runs
                    .iter()
                    .filter(|run| run.case == c.id && run.provider == p)
                    .collect();
                if runs.is_empty() {
                    return "n/a".into();
                }
                runs.iter()
                    .map(|run| {
                        if run.status != "ok" {
                            format!(
                                "**{}** ({})",
                                run.status,
                                short(run.error.as_deref().unwrap_or(""), 60)
                            )
                        } else {
                            let black = run.new_black_blocks.unwrap_or(0.0);
                            format!(
                                "{}, {}{}",
                                run.ai.as_deref().unwrap_or("–"),
                                if black > 0.0 { "**black " } else { "black " },
                                if black > 0.0 {
                                    format!("{}**", pct(black))
                                } else {
                                    "0".into()
                                }
                            )
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("<br>")
            })
            .collect();
        let _ = writeln!(s, "| {} | {} |", r.label, cells.join(" | "));
    }

    for case in &ai {
        let mut ids: Vec<String> = all
            .iter()
            .flat_map(|r| {
                r.runs
                    .iter()
                    .filter(|run| run.case == case.id)
                    .map(|run| run.image.clone())
            })
            .collect();
        ids.sort();
        ids.dedup();
        for id in ids {
            let _ = writeln!(s, "\n### {} on {}\n", case.id, id);
            let _ = writeln!(
                s,
                "| Build | Develop (gpu) | {} gpu | {} cpu |\n|---|---|---|---|",
                case.id, case.id
            );
            for r in all {
                let crop = |provider: &str, c: &str| {
                    run_of(r, provider, c, &id)
                        .map(|run| match &run.crop {
                            Some(p) => img(&format!("results/{}/{}", r.label, p), 220),
                            None => format!("**{}**", run.status),
                        })
                        .unwrap_or_else(|| "n/a".into())
                };
                let _ = writeln!(
                    s,
                    "| {} | {} | {} | {} |",
                    r.label,
                    crop("gpu", "develop"),
                    crop("gpu", &case.id),
                    crop("cpu", &case.id)
                );
            }
        }
    }

    let enc: Vec<String> = cases
        .iter()
        .filter(|c| c.kind == CaseKind::Encode)
        .map(|c| c.id.clone())
        .collect();
    if !enc.is_empty() {
        headed(
            &mut s,
            "Encodings (mean over images: bits per pixel / SSIMULACRA2 against the 16-bit TIFF)",
            &enc,
        );
        for r in all {
            let cells: Vec<String> = enc
                .iter()
                .map(|case| {
                    let runs: Vec<&Run> = r
                        .runs
                        .iter()
                        .filter(|run| run.case == *case && run.status == "ok")
                        .collect();
                    let bpps: Vec<f64> = runs.iter().filter_map(|run| bpp(run)).collect();
                    let scores: Vec<f64> = runs
                        .iter()
                        .filter_map(|run| run.vs_develop.as_ref()?.as_ref().ok()?.ssimulacra2)
                        .collect();
                    if bpps.is_empty() {
                        return "n/a".into();
                    }
                    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
                    format!("{:.2} / {:.1}", mean(&bpps), mean(&scores))
                })
                .collect();
            let _ = writeln!(s, "| {} | {} |", r.label, cells.join(" | "));
        }
    }
    s
}
