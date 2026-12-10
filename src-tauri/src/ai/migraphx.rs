// AI denoise, upscaling, shake reduction and relight's normal maps on AMD GPUs through MIGraphX
// (ROCm), with AMD's onnxruntime-ep-migraphx plugin. Other models keep using WebGPU.
//
// MIGraphX reads its settings from the environment once per process, and the best settings differ
// between models. So each model is compiled by a helper process, this program started with
// `--migraphx-compile`, with that model's settings, and the app loads the compiled model from the
// cache. A model whose best settings compile slowly gets a quick compile first and the slow one
// later in the background, which pauses while AI models run.
use crate::ai::models::{
    AddProvider, DENOISE_FILENAME, DENOISE_HALF_PRECISION_EXCEPT, ModelPatch, NORMAL_FILENAME,
    NORMAL_LANDSCAPE_DIMS, NORMAL_PORTRAIT_DIMS, SHAKE_REDUCTION_FP16_FILENAME,
    SHAKE_REDUCTION_FP32_FILENAME, SessionKind, UPSCALE_DIMS, UPSCALE_FILENAME,
    create_session_with, denoise_crop_as_slice, environment, get_models_dir,
    gpu_acceleration_enabled, gpu_half_precision_enabled, mark_gpu_active,
};
use once_cell::sync::{Lazy, OnceCell};
use ort::session::Session;
use ort::session::builder::SessionBuilder;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Read;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant, UNIX_EPOCH};
use tauri::{Emitter, Manager};

const MIGRAPHX_EP: &str = "MIGraphXExecutionProvider";

const PLUGIN: &str = "onnxruntime_ep_migraphx/libmigraphx-ep.so";

const AMD_VENDOR: &str = "0x1002";

const HELPER_ARG: &str = "--migraphx-compile";

/// Part of every compiled model's marker, so that a change to the settings below compiles the
/// models again.
const SETTINGS_VERSION: u32 = 1;

/// Compiling a model for MIGraphX can take a minute, so the user is told about compiles that take
/// longer than this. A model that is already in the cache loads in a few seconds.
const NOTIFY_AFTER: Duration = Duration::from_secs(3);

/// Changes to the environment that `configure` sets up; None removes a variable.
type Env = &'static [(&'static str, Option<&'static str>)];

/// MLIR's kernels run shake reduction about 25% faster than MIOpen's. Tuning them for more than
/// one candidate takes minutes and gains little.
const MLIR: Env = &[
    ("MIGRAPHX_DISABLE_MLIR", None),
    ("MIGRAPHX_MLIR_TUNE_LIMIT", Some("1")),
    ("AMD_COMGR_CACHE", Some("1")),
];

/// Without timing each kernel, shake reduction compiles in a minute instead of four, but runs
/// about 25% slower.
const MLIR_UNTIMED: Env = &[
    ("MIGRAPHX_DISABLE_MLIR", None),
    ("MIGRAPHX_MLIR_TUNE_LIMIT", Some("1")),
    ("AMD_COMGR_CACHE", Some("1")),
    ("MIGRAPHX_SKIP_BENCHMARKING", Some("1")),
];

struct Spec {
    filename: &'static str,
    /// Tells apart the compiles of one model for different input sizes.
    variant: Option<&'static str>,
    patch: Option<ModelPatch>,
    fixed_dims: &'static [(&'static str, i64)],
    half_precision_except: Option<&'static [&'static str]>,
    first: Env,
    /// A slower compile that makes the model run faster, done after the first one.
    tuned: Option<Env>,
    /// Whether loads use the default providers while the model compiles, instead of waiting.
    background: bool,
}

const SPECS: &[Spec] = &[
    Spec {
        filename: DENOISE_FILENAME,
        variant: None,
        patch: Some(denoise_crop_as_slice),
        fixed_dims: &[],
        half_precision_except: Some(DENOISE_HALF_PRECISION_EXCEPT),
        first: &[],
        tuned: None,
        background: false,
    },
    Spec {
        filename: UPSCALE_FILENAME,
        variant: None,
        patch: None,
        fixed_dims: UPSCALE_DIMS,
        half_precision_except: None,
        first: &[],
        tuned: None,
        background: false,
    },
    Spec {
        filename: SHAKE_REDUCTION_FP16_FILENAME,
        variant: None,
        patch: None,
        fixed_dims: &[],
        half_precision_except: None,
        first: MLIR_UNTIMED,
        tuned: Some(MLIR),
        background: true,
    },
    Spec {
        filename: SHAKE_REDUCTION_FP32_FILENAME,
        variant: None,
        patch: None,
        fixed_dims: &[],
        half_precision_except: None,
        first: MLIR_UNTIMED,
        tuned: Some(MLIR),
        background: true,
    },
    // MoGe compiles in under a minute without timing its kernels, and timing them doesn't make it
    // faster.
    Spec {
        filename: NORMAL_FILENAME,
        variant: Some(NORMAL_LANDSCAPE),
        patch: None,
        fixed_dims: NORMAL_LANDSCAPE_DIMS,
        half_precision_except: None,
        first: MLIR_UNTIMED,
        tuned: None,
        background: true,
    },
    Spec {
        filename: NORMAL_FILENAME,
        variant: Some(NORMAL_PORTRAIT),
        patch: None,
        fixed_dims: NORMAL_PORTRAIT_DIMS,
        half_precision_except: None,
        first: MLIR_UNTIMED,
        tuned: None,
        background: true,
    },
];

const NORMAL_LANDSCAPE: &str = "landscape";
const NORMAL_PORTRAIT: &str = "portrait";

fn spec(model_path: &Path, variant: Option<&str>) -> Option<&'static Spec> {
    let filename = model_path.file_name()?;
    SPECS
        .iter()
        .find(|spec| spec.filename == filename && spec.variant == variant)
}

/// Whether images of these sizes have the same aspect ratio, give or take 1%.
fn same_aspect((w1, h1): (u32, u32), (w2, h2): (u32, u32)) -> bool {
    (f64::from(w1) * f64::from(h2) / (f64::from(h1) * f64::from(w2)) - 1.0).abs() < 0.01
}

/// MoGe is compiled for one 3:2 and one 2:3 image size: the variant and size for images of this
/// shape. Images of other shapes use WebGPU, because stretched to one of these sizes their normals
/// turn by 4 to 6 degrees on average.
pub(super) fn normal_variant(image_size: (u32, u32)) -> Option<(&'static str, (u32, u32))> {
    SPECS
        .iter()
        .filter(|spec| spec.filename == NORMAL_FILENAME)
        .find_map(|spec| {
            let dim = |name| {
                let (_, size) = spec.fixed_dims.iter().find(|(dim, _)| *dim == name)?;
                u32::try_from(*size).ok()
            };
            let size = dim("width").zip(dim("height"))?;
            same_aspect(image_size, size).then_some((spec.variant?, size))
        })
}

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    First,
    Tuned,
}

impl Stage {
    fn dir(self, root: &Path) -> PathBuf {
        root.join(match self {
            Stage::First => "models",
            Stage::Tuned => "tuned",
        })
    }
}

/// A model with its settings, as compiled into one of the caches.
struct Compile<'a> {
    spec: &'static Spec,
    model_path: &'a Path,
    half: bool,
    root: &'a Path,
}

impl Compile<'_> {
    fn new<'a>(
        model_path: &'a Path,
        variant: Option<&str>,
        half: bool,
        root: &'a Path,
    ) -> Option<Compile<'a>> {
        let spec = spec(model_path, variant)?;
        let half = half && spec.half_precision_except.is_some();
        Some(Compile {
            spec,
            model_path,
            half,
            root,
        })
    }

    fn name(&self) -> String {
        match self.spec.variant {
            Some(variant) => format!("{}.{}", self.spec.filename, variant),
            None => self.spec.filename.to_string(),
        }
    }

    fn marker(&self, stage: Stage) -> PathBuf {
        let precision = if self.half { "half" } else { "full" };
        stage
            .dir(self.root)
            .join(format!("{}.{}.ready", self.name(), precision))
    }

    /// Changes when the model, the plugin or the settings change.
    fn stamp(&self, plugin: &Path) -> String {
        let stamp = |path: &Path| {
            fs::metadata(path).ok().map(|meta| {
                let modified = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok());
                (meta.len(), modified.map(|t| t.as_secs()))
            })
        };
        format!(
            "{SETTINGS_VERSION} {:?} {:?}",
            stamp(self.model_path),
            stamp(plugin)
        )
    }

    fn is_compiled(&self, stage: Stage, plugin: &Path) -> bool {
        fs::read_to_string(self.marker(stage)).is_ok_and(|stamp| stamp == self.stamp(plugin))
    }

    /// The tuned compile replaces the first one, which has the same file name in its own folder.
    fn remove_first_compile(&self) {
        let (first, tuned) = (Stage::First.dir(self.root), Stage::Tuned.dir(self.root));
        let _ = fs::remove_file(self.marker(Stage::First));
        for entry in fs::read_dir(tuned).into_iter().flatten().flatten() {
            let name = entry.file_name();
            if name.to_string_lossy().ends_with(".mxr") {
                let _ = fs::remove_file(first.join(name));
            }
        }
    }

    fn session(&self, stage: Stage) -> ort::Result<Session> {
        let options = [(
            format!("{MIGRAPHX_EP}.cache_dir"),
            stage.dir(self.root).display().to_string(),
        )];
        let add_provider = |builder: SessionBuilder, _: &Path| {
            let device = device().ok_or_else(|| ort::Error::new("No MIGraphX device"))?;
            Ok(builder.with_devices([device], Some(&options))?)
        };
        create_session_with(
            self.model_path,
            // A one-shot session would get a DirectML option that the plugin rejects.
            SessionKind::Persistent,
            Some(&add_provider as AddProvider),
            self.spec.patch,
            self.spec.fixed_dims,
            self.spec.half_precision_except.filter(|_| self.half),
        )
    }
}

/// Runs instead of the app when it is started as the compile helper: compiles a model into the
/// cache, then exits.
pub fn run_compile_helper(args: &[String]) -> Option<i32> {
    let [arg, model_path, precision, root] = args else {
        return None;
    };
    if arg != HELPER_ARG {
        return None;
    }
    let (model_path, root) = (Path::new(model_path), Path::new(root));
    let result = (|| {
        let variant = std::env::var("RAPIDRAW_MIGRAPHX_VARIANT").ok();
        let compile = Compile::new(model_path, variant.as_deref(), precision == "half", root)
            .ok_or_else(|| ort::Error::new("Unknown model"))?;
        let stage = match std::env::var("RAPIDRAW_MIGRAPHX_STAGE").as_deref() {
            Ok("tuned") => Stage::Tuned,
            _ => Stage::First,
        };
        let plugin = std::env::var_os("RAPIDRAW_MIGRAPHX_EP")
            .ok_or_else(|| ort::Error::new("No MIGraphX plugin"))?;
        environment()?.register_ep_library(MIGRAPHX_EP, plugin)?;
        compile.session(stage).map(drop)
    })();
    Some(match result {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("{e}");
            1
        }
    })
}

/// The plugin from `RAPIDRAW_MIGRAPHX_EP`, a `pip install --target` into the app data folder's
/// `migraphx` folder, or a user or system wide `pip install`.
fn plugin_path(app_handle: &tauri::AppHandle) -> Option<&'static Path> {
    static PLUGIN_PATH: OnceCell<Option<PathBuf>> = OnceCell::new();
    PLUGIN_PATH
        .get_or_init(|| {
            if let Some(path) = std::env::var_os("RAPIDRAW_MIGRAPHX_EP") {
                return Some(PathBuf::from(path));
            }
            let mut folders: Vec<PathBuf> = app_handle
                .path()
                .app_data_dir()
                .map(|dir| dir.join("migraphx"))
                .into_iter()
                .collect();
            let lib_dirs = std::env::var_os("HOME")
                .map(|home| PathBuf::from(home).join(".local/lib"))
                .into_iter()
                .chain(["/usr/local/lib", "/usr/lib", "/usr/lib64"].map(PathBuf::from));
            for lib_dir in lib_dirs {
                let Ok(entries) = fs::read_dir(&lib_dir) else {
                    continue;
                };
                for entry in entries.flatten() {
                    if entry.file_name().to_string_lossy().starts_with("python3") {
                        folders.push(entry.path().join("site-packages"));
                        folders.push(entry.path().join("dist-packages"));
                    }
                }
            }
            folders
                .into_iter()
                .map(|folder| folder.join(PLUGIN))
                .find(|path| path.is_file())
        })
        .as_deref()
}

#[derive(serde::Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum MigraphxStatus {
    Ready,
    NoDriver,
    NoAccess,
    NotInstalled { folder: String },
}

/// Whether AI denoise can use MIGraphX, or what is missing. None without an AMD graphics card.
#[tauri::command]
pub fn get_migraphx_status(app_handle: tauri::AppHandle) -> Option<MigraphxStatus> {
    status(&app_handle)
}

fn status(app_handle: &tauri::AppHandle) -> Option<MigraphxStatus> {
    let amd_gpu = std::env::var_os("RAPIDRAW_MIGRAPHX_EP").is_some()
        || crate::platform::linux_graphics::has_gpu(
            Path::new("/sys/class/drm"),
            AMD_VENDOR,
            "amdgpu",
        );
    if !amd_gpu {
        return None;
    }
    // ROCm talks to the GPU through the amdgpu driver's compute interface.
    let kfd = Path::new("/dev/kfd");
    if !kfd.exists() {
        return Some(MigraphxStatus::NoDriver);
    }
    if unsafe { libc::access(c"/dev/kfd".as_ptr(), libc::R_OK | libc::W_OK) } != 0 {
        return Some(MigraphxStatus::NoAccess);
    }
    if plugin_path(app_handle).is_some() {
        return Some(MigraphxStatus::Ready);
    }
    let folder = app_handle
        .path()
        .app_data_dir()
        .map(|dir| dir.join("migraphx").display().to_string())
        .unwrap_or_default();
    Some(MigraphxStatus::NotInstalled { folder })
}

/// MIGraphX reads its settings from the environment, so they are set at startup, before any
/// thread loads it. Values already in the environment are kept. The compile helpers inherit them.
pub fn configure(app_handle: &tauri::AppHandle) {
    if plugin_path(app_handle).is_none() {
        return;
    }
    let Some(root) = cache_root(app_handle) else {
        return;
    };
    // The cache folder is a session option: this would override it.
    unsafe { std::env::remove_var("ORT_MIGRAPHX_CACHE_DIR") };
    let settings: [(&str, std::ffi::OsString); 6] = [
        // MIOpen's convolutions run denoise and upscaling faster than MLIR's and compile faster.
        ("MIGRAPHX_DISABLE_MLIR", "1".into()),
        // Otherwise MIOpen benchmarks its slow reference convolution on every compile.
        ("MIOPEN_DEBUG_CONV_DIRECT_NAIVE_CONV_FWD", "0".into()),
        ("ORT_MIGRAPHX_PRECOMPILE_AT_LOAD", "1".into()),
        // The compiled models are cached already; with MIOpen the kernel cache would add 550 MB.
        ("AMD_COMGR_CACHE", "0".into()),
        ("MIOPEN_USER_DB_PATH", root.join("miopen").into()),
        ("MIOPEN_CUSTOM_CACHE_DIR", root.join("miopen").into()),
    ];
    for (name, value) in settings {
        if std::env::var_os(name).is_none() {
            unsafe { std::env::set_var(name, value) };
        }
    }
}

fn cache_root(app_handle: &tauri::AppHandle) -> Option<PathBuf> {
    let root = app_handle.path().app_cache_dir().ok()?.join("migraphx");
    for stage in [Stage::First, Stage::Tuned] {
        let _ = fs::create_dir_all(stage.dir(&root));
    }
    let _ = fs::create_dir_all(root.join("problem_cache"));
    Some(root)
}

fn register(app_handle: &tauri::AppHandle) -> bool {
    static REGISTERED: OnceCell<bool> = OnceCell::new();
    *REGISTERED.get_or_init(|| {
        let (Some(path), Ok(environment)) = (plugin_path(app_handle), environment()) else {
            return false;
        };
        match environment.register_ep_library(MIGRAPHX_EP, path) {
            Ok(()) => {
                log::info!("AI models can use MIGraphX through {}", path.display());
                true
            }
            Err(e) => {
                log::warn!("MIGraphX for AI models is unavailable: {}", e);
                let _ = app_handle.emit("migraphx-unavailable", e.to_string());
                false
            }
        }
    })
}

fn device() -> Option<ort::device::Device<'static>> {
    environment()
        .ok()?
        .devices()
        .find(|device| device.ep().is_ok_and(|ep| ep == MIGRAPHX_EP))
}

/// Whether the setting is on and everything MIGraphX needs was found.
pub(super) fn enabled(app_handle: &tauri::AppHandle) -> bool {
    crate::app::settings::load_settings(app_handle.clone())
        .is_ok_and(|settings| settings.ai_migraphx.unwrap_or(false))
        && matches!(status(app_handle), Some(MigraphxStatus::Ready))
}

#[derive(Default)]
struct Compiles {
    running: HashMap<PathBuf, Arc<(Mutex<bool>, Condvar)>>,
    failed: HashSet<PathBuf>,
    in_background: HashSet<PathBuf>,
}

static COMPILES: Lazy<Mutex<Compiles>> = Lazy::new(Mutex::default);

fn compiles() -> std::sync::MutexGuard<'static, Compiles> {
    COMPILES.lock().unwrap_or_else(|e| e.into_inner())
}

/// Compiles the model unless it is compiled already, or waits for a compile that is running.
fn compile(app_handle: &tauri::AppHandle, job: &Compile, stage: Stage) -> Result<(), String> {
    let plugin = plugin_path(app_handle).ok_or("The MIGraphX plugin was not found")?;
    let marker = job.marker(stage);
    loop {
        if job.is_compiled(stage, plugin) {
            return Ok(());
        }
        let mut state = compiles();
        if state.failed.contains(&marker) {
            return Err("Compiling failed earlier".into());
        }
        if let Some(running) = state.running.get(&marker).cloned() {
            drop(state);
            let (done, finished) = &*running;
            let mut done = done.lock().unwrap_or_else(|e| e.into_inner());
            while !*done {
                done = finished.wait(done).unwrap_or_else(|e| e.into_inner());
            }
            continue;
        }
        let running = Arc::new((Mutex::new(false), Condvar::new()));
        state.running.insert(marker.clone(), running.clone());
        drop(state);

        let start = Instant::now();
        let result = run_helper(app_handle, job, stage, plugin);
        match &result {
            Ok(()) => {
                log::info!(
                    "Compiled {} for MIGraphX ({}) in {:.1?}",
                    job.name(),
                    if stage == Stage::Tuned {
                        "tuned"
                    } else {
                        "first"
                    },
                    start.elapsed()
                );
                let _ = fs::write(&marker, job.stamp(plugin));
                if stage == Stage::Tuned {
                    job.remove_first_compile();
                }
            }
            Err(e) => log::warn!("Compiling {} for MIGraphX failed: {}", job.name(), e),
        }
        let mut state = compiles();
        state.running.remove(&marker);
        if result.is_err() {
            state.failed.insert(marker);
        }
        drop(state);
        let (done, finished) = &*running;
        *done.lock().unwrap_or_else(|e| e.into_inner()) = true;
        finished.notify_all();
        return result;
    }
}

fn run_helper(
    app_handle: &tauri::AppHandle,
    job: &Compile,
    stage: Stage,
    plugin: &Path,
) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut command = Command::new(exe);
    command
        .arg(HELPER_ARG)
        .arg(job.model_path)
        .arg(if job.half { "half" } else { "full" })
        .arg(job.root)
        .env("RAPIDRAW_MIGRAPHX_EP", plugin)
        .env(
            "RAPIDRAW_MIGRAPHX_STAGE",
            if stage == Stage::Tuned {
                "tuned"
            } else {
                "first"
            },
        )
        .env(
            "MIGRAPHX_PROBLEM_CACHE",
            job.root
                .join("problem_cache")
                .join(format!("{}.json", job.name())),
        )
        .env("AMD_COMGR_CACHE_DIR", job.root.join("comgr"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    if let Some(variant) = job.spec.variant {
        command.env("RAPIDRAW_MIGRAPHX_VARIANT", variant);
    }
    let env = match stage {
        Stage::First => job.spec.first,
        Stage::Tuned => job.spec.tuned.unwrap_or_default(),
    };
    for &(name, value) in env {
        match value {
            Some(value) => command.env(name, value),
            None => command.env_remove(name),
        };
    }
    unsafe {
        command.pre_exec(|| {
            // The helper ends with the thread that waits for it, and keeps the cores free for the app.
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
            libc::setpriority(libc::PRIO_PROCESS, 0, 10);
            Ok(())
        });
    }

    // The first compile counts as work that pauses a tuning compile. Tuning compiles run one at a
    // time, so that the one running is the one that is paused.
    static TUNING: Mutex<()> = Mutex::new(());
    let _one_at_a_time =
        (stage == Stage::Tuned).then(|| TUNING.lock().unwrap_or_else(|e| e.into_inner()));
    let _work = (stage == Stage::First).then(busy);
    let mut child = command.spawn().map_err(|e| e.to_string())?;
    let _tuning = (stage == Stage::Tuned).then(|| Tuning::new(child.id()));
    let mut stderr = child.stderr.take();
    let output = std::thread::spawn(move || {
        let mut output = String::new();
        if let Some(stderr) = stderr.as_mut() {
            let _ = stderr.read_to_string(&mut output);
        }
        output
    });
    let start = Instant::now();
    let mut notified = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Ok(status),
            Ok(None) => {}
            Err(e) => break Err(e.to_string()),
        }
        if stage == Stage::First && !notified && start.elapsed() >= NOTIFY_AFTER {
            notified = true;
            compile_started(app_handle, start.elapsed());
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    let output = output.join().unwrap_or_default();
    let result = status.and_then(|status| {
        if status.success() {
            Ok(())
        } else {
            let last_lines: Vec<&str> = output.lines().rev().take(5).collect();
            Err(format!(
                "{}: {}",
                status,
                last_lines.into_iter().rev().collect::<Vec<_>>().join(" ")
            ))
        }
    });
    if notified {
        compile_finished(app_handle, result.as_ref().err().cloned());
    }
    result
}

/// One notification for compiles that overlap.
static NOTIFYING: Mutex<usize> = Mutex::new(0);

fn compile_started(app_handle: &tauri::AppHandle, elapsed: Duration) {
    let mut notifying = NOTIFYING.lock().unwrap_or_else(|e| e.into_inner());
    *notifying += 1;
    if *notifying == 1 {
        let _ = app_handle.emit("migraphx-compile-start", elapsed.as_millis() as u64);
    }
}

fn compile_finished(app_handle: &tauri::AppHandle, error: Option<String>) {
    let mut notifying = NOTIFYING.lock().unwrap_or_else(|e| e.into_inner());
    *notifying -= 1;
    if *notifying == 0 {
        let _ = app_handle.emit("migraphx-compile-finish", error);
    }
}

struct Activity {
    busy: usize,
    tuning: Option<libc::pid_t>,
}

static ACTIVITY: Mutex<Activity> = Mutex::new(Activity {
    busy: 0,
    tuning: None,
});

fn activity() -> std::sync::MutexGuard<'static, Activity> {
    ACTIVITY.lock().unwrap_or_else(|e| e.into_inner())
}

/// While one of these exists, a tuning compile is paused, so that it neither slows down the work
/// nor times its kernels on a busy graphics card.
pub struct Busy(());

pub fn busy() -> Busy {
    let mut activity = activity();
    activity.busy += 1;
    if activity.busy == 1
        && let Some(pid) = activity.tuning
    {
        unsafe { libc::kill(pid, libc::SIGSTOP) };
    }
    Busy(())
}

impl Drop for Busy {
    fn drop(&mut self) {
        let mut activity = activity();
        activity.busy -= 1;
        if activity.busy == 0
            && let Some(pid) = activity.tuning
        {
            unsafe { libc::kill(pid, libc::SIGCONT) };
        }
    }
}

struct Tuning(());

impl Tuning {
    fn new(pid: u32) -> Tuning {
        let mut activity = activity();
        activity.tuning = Some(pid as libc::pid_t);
        if activity.busy > 0 {
            unsafe { libc::kill(pid as libc::pid_t, libc::SIGSTOP) };
        }
        Tuning(())
    }
}

impl Drop for Tuning {
    fn drop(&mut self) {
        activity().tuning = None;
    }
}

/// Compiles the model in the background, first quickly and then tuned, unless that is running
/// already.
fn compile_in_background(
    app_handle: &tauri::AppHandle,
    model_path: &Path,
    variant: Option<&'static str>,
    half: bool,
) {
    let Some(root) = cache_root(app_handle) else {
        return;
    };
    let Some(key) =
        Compile::new(model_path, variant, half, &root).map(|job| job.marker(Stage::First))
    else {
        return;
    };
    {
        let mut compiles = compiles();
        if compiles.failed.contains(&key) || !compiles.in_background.insert(key.clone()) {
            return;
        }
    }
    let (app_handle, model_path) = (app_handle.clone(), model_path.to_path_buf());
    let background_key = key.clone();
    let spawned = std::thread::Builder::new()
        .name("migraphx-compile".into())
        .spawn(move || {
            if let Some(job) = Compile::new(&model_path, variant, half, &root) {
                match compile(&app_handle, &job, Stage::First) {
                    Ok(()) => {
                        if job.spec.tuned.is_some() {
                            let _ = compile(&app_handle, &job, Stage::Tuned);
                        }
                    }
                    Err(e) => {
                        let _ = app_handle.emit("migraphx-unavailable", e);
                    }
                }
            }
            compiles().in_background.remove(&background_key);
        });
    if spawned.is_err() {
        compiles().in_background.remove(&key);
    }
}

/// A model on MIGraphX, loaded on a blocking thread. None makes the caller use the default
/// providers: when MIGraphX is off or failed, or while a model is compiled in the background.
pub(super) async fn load_session(
    app_handle: &tauri::AppHandle,
    model_path: &Path,
    variant: Option<&'static str>,
    half: bool,
) -> Option<Session> {
    let (app_handle, model_path) = (app_handle.clone(), model_path.to_path_buf());
    tokio::task::spawn_blocking(move || session(&app_handle, &model_path, variant, half))
        .await
        .ok()
        .flatten()
}

fn session(
    app_handle: &tauri::AppHandle,
    model_path: &Path,
    variant: Option<&'static str>,
    half: bool,
) -> Option<Session> {
    if !enabled(app_handle) || !register(app_handle) {
        return None;
    }
    if device().is_none() {
        log::warn!("MIGraphX found no graphics card for AI models");
        let _ = app_handle.emit("migraphx-unavailable", "No supported graphics card");
        return None;
    }
    let (root, plugin) = (cache_root(app_handle)?, plugin_path(app_handle)?);
    let job = Compile::new(model_path, variant, half, &root)?;
    let stage = if job.is_compiled(Stage::Tuned, plugin) {
        Stage::Tuned
    } else if job.is_compiled(Stage::First, plugin) {
        if job.spec.tuned.is_some() {
            compile_in_background(app_handle, model_path, variant, half);
        }
        Stage::First
    } else if job.spec.background {
        compile_in_background(app_handle, model_path, variant, half);
        return None;
    } else {
        // A load waits for the compile, which takes up to a minute.
        if let Err(e) = compile(app_handle, &job, Stage::First) {
            let _ = app_handle.emit("migraphx-unavailable", e);
            return None;
        }
        Stage::First
    };
    let start = Instant::now();
    match job.session(stage) {
        Ok(session) => {
            log::info!(
                "Loaded {} on MIGraphX in {:.1?}",
                job.name(),
                start.elapsed()
            );
            mark_gpu_active();
            Some(session)
        }
        Err(e) => {
            log::warn!(
                "MIGraphX failed for {}, using the default provider: {}",
                model_path.display(),
                e
            );
            let _ = app_handle.emit("migraphx-unavailable", e.to_string());
            None
        }
    }
}

/// Compiles the downloaded models for MIGraphX in the background, so that the first denoise,
/// upscale, shake reduction or normal map doesn't wait for it.
pub fn prepare(app_handle: &tauri::AppHandle, delay: Duration) {
    let app_handle = app_handle.clone();
    compiles().failed.clear();
    let _ = std::thread::Builder::new()
        .name("migraphx-prepare".into())
        .spawn(move || {
            std::thread::sleep(delay);
            let (Ok(models_dir), Some(root)) =
                (get_models_dir(&app_handle), cache_root(&app_handle))
            else {
                return;
            };
            if !gpu_acceleration_enabled(&app_handle) || !enabled(&app_handle) {
                return;
            }
            let half = gpu_half_precision_enabled(&app_handle);
            let shake_reduction = if half {
                SHAKE_REDUCTION_FP16_FILENAME
            } else {
                SHAKE_REDUCTION_FP32_FILENAME
            };
            let models = [
                (DENOISE_FILENAME, None),
                (UPSCALE_FILENAME, None),
                (shake_reduction, None),
                (NORMAL_FILENAME, Some(NORMAL_LANDSCAPE)),
                (NORMAL_FILENAME, Some(NORMAL_PORTRAIT)),
            ];
            for (filename, variant) in models {
                let model_path = models_dir.join(filename);
                let Some(job) = Compile::new(&model_path, variant, half, &root) else {
                    continue;
                };
                if !model_path.is_file() {
                    continue;
                }
                if job.spec.background {
                    compile_in_background(&app_handle, &model_path, variant, half);
                } else if let Err(e) = compile(&app_handle, &job, Stage::First) {
                    let _ = app_handle.emit("migraphx-unavailable", e);
                }
            }
        });
}
