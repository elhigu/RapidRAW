mod metrics;
mod report;

use metrics::{Comparison, Img};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct TestImage {
    pub id: String,
    pub file: String,
    pub source: String,
    pub camera: String,
    pub notes: String,
    pub crop: (f64, f64),
}

#[derive(Clone)]
pub struct Case {
    pub id: String,
    pub kind: CaseKind,
    pub arguments: String,
}

#[derive(Clone, Copy, PartialEq)]
pub enum CaseKind {
    Develop,
    Encode,
    Ai,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Run {
    pub provider: String,
    pub case: String,
    pub image: String,
    pub status: String,
    pub error: Option<String>,
    pub seconds: Option<f64>,
    pub load_before: Option<f64>,
    pub load_after: Option<f64>,
    pub output: Option<String>,
    pub bytes: Option<u64>,
    pub width: Option<usize>,
    pub height: Option<usize>,
    pub adapter: Option<String>,
    pub raw_decoding: Option<String>,
    pub ai: Option<String>,
    pub models: Vec<String>,
    pub note: Option<String>,
    pub vs_cpu: Option<Result<Comparison, String>>,
    pub vs_baseline: Option<Result<Comparison, String>>,
    pub vs_develop: Option<Result<Comparison, String>>,
    pub new_black_blocks: Option<f64>,
    pub crop: Option<String>,
    pub thumbnail: Option<String>,
    pub heatmap_vs_cpu: Option<String>,
    pub heatmap_vs_baseline: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Results {
    pub label: String,
    pub meta: BTreeMap<String, String>,
    pub baseline: Option<String>,
    pub runs: Vec<Run>,
}

pub const PROVIDERS: [&str; 2] = ["cpu", "gpu"];
pub const OPTIONAL: [&str; 2] = ["half", "migraphx"];
const CROP_SIZE: usize = 384;
const THUMB_WIDTH: usize = 320;

fn read_tsv(path: &Path) -> Result<Vec<Vec<String>>, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(text
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| line.split('\t').map(str::to_string).collect())
        .collect())
}

pub fn read_images(suite: &Path) -> Result<Vec<TestImage>, String> {
    read_tsv(&suite.join("images.tsv"))?
        .into_iter()
        .map(|row| {
            let get = |i: usize| row.get(i).cloned().unwrap_or_default();
            Ok(TestImage {
                id: get(0),
                file: get(1),
                source: get(3),
                camera: get(4),
                notes: get(5),
                crop: (get(6).parse().unwrap_or(0.5), get(7).parse().unwrap_or(0.5)),
            })
        })
        .collect()
}

pub fn read_cases(suite: &Path) -> Result<Vec<Case>, String> {
    Ok(read_tsv(&suite.join("cases.tsv"))?
        .into_iter()
        .map(|row| {
            let requires = row.get(3).cloned().unwrap_or_default();
            let arguments = row.get(4).cloned().unwrap_or_default();
            let kind = if requires != "-" {
                CaseKind::Ai
            } else if arguments.contains("tiff") {
                CaseKind::Develop
            } else {
                CaseKind::Encode
            };
            Case {
                id: row[0].clone(),
                kind,
                arguments,
            }
        })
        .collect())
}

fn read_kv(path: &Path, separator: char) -> BTreeMap<String, String> {
    fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| line.split_once(separator))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .collect()
}

pub fn version_of(label: &str) -> Option<Vec<u64>> {
    let core = label.strip_prefix('v')?.split(['-', '+']).next()?;
    core.split('.').map(|part| part.parse().ok()).collect()
}

fn find_baseline(work: &Path, results: &Path, label: &str, kind: &str) -> Option<String> {
    let mut releases: Vec<(Vec<u64>, String)> = [work.join("runs"), results.to_path_buf()]
        .iter()
        .filter_map(|dir| fs::read_dir(dir).ok())
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().to_string();
            Some((version_of(&name)?, name))
        })
        .filter(|(_, name)| name != label)
        .collect();
    releases.sort();
    releases.dedup();
    match (kind, version_of(label)) {
        ("release", Some(own)) => releases.into_iter().rev().find(|(v, _)| *v < own),
        _ => releases.into_iter().last(),
    }
    .map(|(_, name)| name)
}

fn parse_logs(run: &mut Run, dir: &Path) {
    let app = fs::read_to_string(dir.join("app.log")).unwrap_or_default();
    let console = fs::read_to_string(dir.join("console.log")).unwrap_or_default();
    for line in app.lines().chain(console.lines()) {
        if let Some(rest) = line.split("Using GPU adapter: ").nth(1) {
            run.adapter = Some(rest.trim().to_string());
        }
        if line.contains("CPU develop of") {
            run.raw_decoding = Some("cpu".into());
        } else if line.contains("GPU develop of") {
            run.raw_decoding = Some("gpu".into());
        }
        if line.contains("AI models use WebGPU") {
            run.ai = Some("webgpu".into());
        }
        if line.contains("MIGraphX") && line.contains("Loaded") {
            run.ai = Some("migraphx".into());
        }
        if line.contains("GPU inference failed") || line.contains("falling back to CPU") {
            run.ai = Some("webgpu failed, cpu".into());
        }
        if run.error.is_none()
            && (line.contains("Export error:") || line.contains("Headless export failed"))
        {
            let message = line.split("Export error: ").last().unwrap_or(line);
            run.error = Some(message.chars().take(300).collect());
        }
    }
    if run.ai.is_none() && !run.models.is_empty() {
        run.ai = Some("cpu".into());
    }
}

fn collect_runs(run_dir: &Path, cases: &[Case], images: &[TestImage]) -> Vec<Run> {
    let mut runs = Vec::new();
    for case in cases {
        for provider in PROVIDERS.into_iter().chain(OPTIONAL) {
            for image in images {
                let dir = run_dir.join(provider).join(&case.id).join(&image.id);
                if !dir.is_dir() {
                    continue;
                }
                let mut run = Run {
                    provider: provider.into(),
                    case: case.id.clone(),
                    image: image.id.clone(),
                    ..Default::default()
                };
                let timing = read_kv(&dir.join("timing"), ' ');
                let num = |key: &str| timing.get(key).and_then(|v| v.parse::<f64>().ok());
                if let (Some(start), Some(end)) = (num("start"), num("end")) {
                    run.seconds = Some(((end - start) * 10.0).round() / 10.0);
                }
                run.load_before = num("load_before");
                run.load_after = num("load_after");
                if case.kind == CaseKind::Ai {
                    run.models = fs::read_to_string(dir.join("models.txt"))
                        .unwrap_or_default()
                        .lines()
                        .filter_map(|line| line.split_whitespace().next())
                        .filter(|name| model_used(&case.id, name))
                        .map(str::to_string)
                        .collect();
                }
                parse_logs(&mut run, &dir);
                let output = fs::read_dir(dir.join("out"))
                    .ok()
                    .and_then(|mut entries| entries.next())
                    .and_then(|entry| entry.ok())
                    .map(|entry| entry.path());
                run.status = match (timing.get("exit").map(String::as_str), &output) {
                    (None, _) => "missing".into(),
                    (Some("0"), Some(_)) => "ok".into(),
                    _ => "failed".into(),
                };
                if run.status == "ok" {
                    let output = output.unwrap();
                    run.bytes = fs::metadata(&output).ok().map(|m| m.len());
                    run.output = output
                        .file_name()
                        .map(|name| name.to_string_lossy().to_string());
                    run.error = None;
                } else if run.error.is_none() && run.status == "failed" {
                    run.error = Some(format!(
                        "exit code {}",
                        timing.get("exit").cloned().unwrap_or_default()
                    ));
                }
                runs.push(run);
            }
        }
    }
    runs
}

fn model_used(case: &str, model: &str) -> bool {
    let needles: &[&str] = match case {
        "denoise" => &["denoise"],
        "rapidres" => &["2xBHI", "span"],
        "shake" => &["fftformer"],
        "mask" => &["birefnet"],
        "relight" => &["depth_anything", "moge"],
        _ => &[],
    };
    needles.is_empty() || needles.iter().any(|needle| model.contains(needle))
}

fn output_path(
    work: &Path,
    label: &str,
    provider: &str,
    case: &str,
    image: &str,
) -> Option<PathBuf> {
    let dir = work
        .join("runs")
        .join(label)
        .join(provider)
        .join(case)
        .join(image);
    let timing = read_kv(&dir.join("timing"), ' ');
    if timing.get("exit").map(String::as_str) != Some("0") {
        return None;
    }
    fs::read_dir(dir.join("out"))
        .ok()?
        .flatten()
        .next()
        .map(|e| e.path())
}

struct Loaded {
    cache: Vec<(PathBuf, Img)>,
}

impl Loaded {
    fn get(&mut self, path: &Path) -> Result<&Img, String> {
        if let Some(i) = self.cache.iter().position(|(p, _)| p == path) {
            let entry = self.cache.remove(i);
            self.cache.push(entry);
            return Ok(&self.cache.last().unwrap().1);
        }
        if self.cache.len() >= 3 {
            self.cache.remove(0);
        }
        let img = metrics::load(path)?;
        self.cache.push((path.to_path_buf(), img));
        Ok(&self.cache.last().unwrap().1)
    }

    fn pair(&mut self, a: &Path, b: &Path) -> Result<(&Img, &Img), String> {
        self.get(a)?;
        self.get(b)?;
        let ia = self.cache.iter().position(|(p, _)| p == a).unwrap();
        let ib = self.cache.iter().position(|(p, _)| p == b).unwrap();
        Ok((&self.cache[ia].1, &self.cache[ib].1))
    }
}

fn analyze(suite: &Path, work: &Path, label: &str, baseline: Option<String>) -> Result<(), String> {
    let images = read_images(suite)?;
    let cases = read_cases(suite)?;
    let results_dir = suite.join("results");
    let out_dir = results_dir.join(label);
    let run_dir = work.join("runs").join(label);
    let meta = read_kv(&run_dir.join("meta.env"), '=');
    let kind = meta.get("kind").cloned().unwrap_or_default();
    let baseline = baseline
        .or_else(|| meta.get("baseline").cloned())
        .or_else(|| find_baseline(work, &results_dir, label, &kind));
    let img_dir = out_dir.join("img");
    if img_dir.exists() {
        fs::remove_dir_all(&img_dir).map_err(|e| e.to_string())?;
    }
    fs::create_dir_all(&img_dir).map_err(|e| e.to_string())?;

    let mut runs = collect_runs(&run_dir, &cases, &images);
    let mut loaded = Loaded { cache: Vec::new() };
    for image in &images {
        for case in &cases {
            for provider in PROVIDERS.into_iter().chain(OPTIONAL) {
                let Some(index) = runs.iter().position(|r| {
                    r.case == case.id && r.image == image.id && r.provider == provider
                }) else {
                    continue;
                };
                let Some(output) = (runs[index].status == "ok")
                    .then(|| output_path(work, label, provider, &case.id, &image.id))
                    .flatten()
                else {
                    continue;
                };
                eprintln!("{label}: {provider} {} {}", case.id, image.id);
                let name = format!("{provider}-{}-{}", case.id, image.id);
                let mut run = runs[index].clone();
                {
                    let img = loaded.get(&output)?;
                    run.width = Some(img.width);
                    run.height = Some(img.height);
                    run.note = img.note.clone();
                    let wants_crop = case.kind != CaseKind::Encode || case.id == "jpeg75";
                    if wants_crop {
                        let file = format!("img/{name}.jpg");
                        metrics::save_jpeg(
                            &metrics::crop(img, image.crop.0, image.crop.1, CROP_SIZE),
                            &out_dir.join(&file),
                            88,
                        )?;
                        run.crop = Some(file);
                    }
                    if case.kind == CaseKind::Develop && provider == "gpu" {
                        let file = format!("img/thumb-{}.jpg", image.id);
                        metrics::save_jpeg(
                            &metrics::thumbnail(img, THUMB_WIDTH),
                            &out_dir.join(&file),
                            82,
                        )?;
                        run.thumbnail = Some(file);
                    }
                }
                if provider != "cpu"
                    && let Some(cpu) = output_path(work, label, "cpu", &case.id, &image.id)
                {
                    let compared = loaded
                        .pair(&output, &cpu)
                        .and_then(|(a, b)| metrics::compare(a, b, true));
                    run.vs_cpu = Some(keep_heatmap(
                        compared,
                        &out_dir,
                        Some(format!("img/{name}-vs-cpu.jpg")),
                        &mut run.heatmap_vs_cpu,
                    )?);
                }
                if let Some(base) = &baseline {
                    if let Some(previous) = output_path(work, base, provider, &case.id, &image.id) {
                        let compared = loaded
                            .pair(&output, &previous)
                            .and_then(|(a, b)| metrics::compare(a, b, true));
                        run.vs_baseline = Some(keep_heatmap(
                            compared,
                            &out_dir,
                            (case.kind != CaseKind::Encode)
                                .then(|| format!("img/{name}-vs-baseline.jpg")),
                            &mut run.heatmap_vs_baseline,
                        )?);
                    } else if results_dir.join(base).join("results.json").exists()
                        && previous_status(&results_dir, base, provider, &case.id, &image.id)
                            .as_deref()
                            == Some("ok")
                    {
                        run.vs_baseline = Some(Err(format!(
                            "outputs of {base} are not in the work directory"
                        )));
                    }
                }
                if case.kind != CaseKind::Develop
                    && let Some(develop) = output_path(work, label, provider, "develop", &image.id)
                        .or_else(|| output_path(work, label, "gpu", "develop", &image.id))
                {
                    let (img, reference) = loaded.pair(&output, &develop)?;
                    if case.kind == CaseKind::Encode {
                        run.vs_develop =
                            Some(metrics::compare(img, reference, true).map(|c| c.comparison));
                    } else {
                        run.new_black_blocks = Some(metrics::black_blocks(img, reference));
                    }
                }
                runs[index] = run;
            }
        }
    }

    let results = Results {
        label: label.to_string(),
        meta,
        baseline,
        runs,
    };
    let json = serde_json::to_string_pretty(&results).map_err(|e| e.to_string())?;
    fs::write(out_dir.join("results.json"), json + "\n").map_err(|e| e.to_string())
}

pub fn notes(results: &Path, label: &str) -> Option<String> {
    fs::read_to_string(results.join(label).join("NOTES.md")).ok()
}

fn previous_status(
    results: &Path,
    label: &str,
    provider: &str,
    case: &str,
    image: &str,
) -> Option<String> {
    load_results(&results.join(label))
        .ok()?
        .runs
        .into_iter()
        .find(|r| r.provider == provider && r.case == case && r.image == image)
        .map(|r| r.status)
}

fn keep_heatmap(
    compared: Result<metrics::Compared, String>,
    out_dir: &Path,
    file: Option<String>,
    slot: &mut Option<String>,
) -> Result<Result<Comparison, String>, String> {
    Ok(match compared {
        Ok(compared) => {
            if let (Some(heatmap), Some(file)) = (&compared.heatmap, file) {
                metrics::save_jpeg(heatmap, &out_dir.join(&file), 80)?;
                *slot = Some(file);
            }
            Ok(compared.comparison)
        }
        Err(e) => Err(e),
    })
}

pub fn load_results(dir: &Path) -> Result<Results, String> {
    let path = dir.join("results.json");
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

fn index(suite: &Path) -> Result<(), String> {
    let images = read_images(suite)?;
    let cases = read_cases(suite)?;
    let mut all: Vec<Results> = fs::read_dir(suite.join("results"))
        .map_err(|e| e.to_string())?
        .flatten()
        .filter(|entry| entry.path().join("results.json").exists())
        .map(|entry| load_results(&entry.path()))
        .collect::<Result<_, _>>()?;
    all.sort_by(|a, b| {
        let key = |r: &Results| {
            (
                version_of(&r.label).is_none(),
                version_of(&r.label),
                r.meta.get("date").cloned(),
            )
        };
        key(a).cmp(&key(b))
    });
    let results_dir = suite.join("results");
    for r in &all {
        let page = report::run_page(r, &images, &cases, notes(&results_dir, &r.label));
        fs::write(results_dir.join(&r.label).join("README.md"), page).map_err(|e| e.to_string())?;
    }
    let notes: Vec<(String, String)> = all
        .iter()
        .filter_map(|r| Some((r.label.clone(), notes(&results_dir, &r.label)?)))
        .collect();
    fs::write(
        suite.join("RESULTS.md"),
        report::index_page(&all, &images, &cases, &notes),
    )
    .map_err(|e| e.to_string())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let suite = PathBuf::from(flag("--suite").unwrap_or_else(|| ".".into()));
    let result = match args.first().map(String::as_str) {
        Some("analyze") => match (flag("--work"), flag("--label")) {
            (Some(work), Some(label)) => analyze(&suite, Path::new(&work), &label, flag("--baseline")),
            _ => Err("analyze needs --work and --label".into()),
        },
        Some("index") => index(&suite),
        Some("compare") if args.len() == 3 => metrics::load(Path::new(&args[1]))
            .and_then(|a| Ok((a, metrics::load(Path::new(&args[2]))?)))
            .and_then(|(a, b)| metrics::compare(&a, &b, true))
            .map(|c| println!("{}", serde_json::to_string_pretty(&c.comparison).unwrap())),
        _ => Err("usage: rapidraw-quality analyze --suite <dir> --work <dir> --label <label> [--baseline <label>]\n       rapidraw-quality index --suite <dir>\n       rapidraw-quality compare <a> <b>".into()),
    };
    if let Err(e) = result {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
