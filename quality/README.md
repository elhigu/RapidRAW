# Image quality suite

Runs a fixed set of raw files through RapidRAW's headless CLI and measures how the outputs of the
develop pipeline, the AI passes and the encoders change between builds and between CPU and GPU
processing. Results are kept per tested build in `results/<label>/`, and [RESULTS.md](RESULTS.md)
compares all of them.

The suite is a black box: it only uses `RapidRAW export` (see "Command Line Interface" in the main
README), so it works with every release that has the CLI (1.7.0 and newer) and with local builds.

## What it measures

For every build, each case is exported with `cpu` and `gpu` settings, and some AI cases also with the
optional GPU settings of the elhigu/RapidRAW fork, when the build has them:

| Provider | settings.json | Meaning |
|---|---|---|
| `cpu` | `{"aiGpuAcceleration": false, "rawDecoding": "cpu"}` | AI models and raw decoding on the CPU |
| `gpu` | `{"aiGpuAcceleration": true}` | defaults: WebGPU AI (if the build has it) and automatic raw decoding |
| `half` | `gpu` plus `"aiHalfPrecision": true` | AI models in 16-bit floats |
| `migraphx` | `half` plus `"aiMigraphx": true` | AI models through AMD ROCm MIGraphX (needs `QUALITY_MIGRAPHX` and `/dev/kfd`) |

The render pipeline itself always runs on the GPU, as there is no CPU renderer.

| Case | Images | What it checks |
|---|---|---|
| `develop` | all | plain develop to a 16-bit TIFF: raw decoders, demosaicing, default look |
| `jpeg75`, `jpeg90`, `jpeg100`, `webp90`, `jxl90` | ducks, town, plants | encoder size and quality against the 16-bit TIFF (`gpu` only) |
| `denoise` | dsc05163 | AI denoise (NIND), amount 100, detail 15 |
| `rapidres` | plants | RapidRes 2x upscale, detail 30 |
| `shake` | dsc05140 | shake reduction (1.7.3 and newer) |
| `mask` | ducks, toy | AI foreground mask, brightened by 2.5 EV |
| `relight` | toy | relighting with one directional light, from the AI surface map |

Cases a build does not support are recorded as n/a. The AI cases use one image each because the
CPU runs are slow (about 1 to 15 minutes per image); add images in `cases.tsv` if you have the time.
All AI parameters are set explicitly so a change in a default does not show up as a regression.

Metrics, computed by the Rust tool in `tool/` on full-resolution outputs:

- **GPU against CPU**: PSNR, mean, 99th percentile and maximum CIEDE2000 ΔE,
  [SSIMULACRA2](https://github.com/cloudinary/ssimulacra2) on the 8-bit rounded images, and the
  share of 32 px blocks that are pure black in one output but not dark in the other. That last
  check catches the NaN black blocks of the shake reduction in 1.7.3. SSIMULACRA2 is skipped when
  no pixel differs by ΔE 1 or more, because sub-LSB noise alone already pulls it down to about 92.
- **Changes against the previous build**: the same metrics for the same case, provider and image.
  The baseline is the closest older tested release for a release, and the newest tested release for
  any other build (override with `--baseline`).
- **AI artifacts**: share of 32 px blocks that are pure black in the AI output but not dark in the
  plain develop of the same build.
- **Encodings**: file size, bits per pixel, and the metrics above against the 16-bit TIFF.
- **Time**: wall-clock seconds of each export, including app start, with the load average before
  and after. Timings come from a shared machine and are indicative only.

Heat maps show the largest ΔE per area (black 0, yellow 10 or more). Each build page also has
crops of the outputs, so you can look at the actual pixels. Tables that show the worst image pick
the one with the most black blocks, then the lowest SSIMULACRA2, then the highest mean ΔE.

## Running it

Requirements: rootless podman with access to `/dev/dri`, the GitHub CLI (`gh`) for downloading
releases, `curl`, `sha256sum` and a Rust toolchain for the analysis tool. JPEG XL files are decoded
with jxl-oxide; when it fails, the tool falls back to `djxl` from libjxl if it is on the `PATH`.

```bash
# An official release: downloads the Ubuntu 24.04 .deb, checks the release digest, and runs it in
# an ubuntu:24.04 container with Mesa from noble-updates (see Containerfile)
quality/run.sh --release v1.7.4

# Any other .deb, for example from a CI run of a branch
quality/run.sh --deb RapidRAW_1.7.4_amd64.deb --label my-branch-1a2b3c4

# A local build, run on the host (needs xvfb-run and a working Vulkan driver on the host)
quality/run.sh --binary src-tauri/target/release/RapidRAW --label my-branch-1a2b3c4

# Subsets
quality/run.sh --release v1.7.4 --cases develop,denoise --providers gpu --images ducks
```

Each run writes the outputs to `quality/work/runs/<label>/` and then calls `analyze.sh`, which
writes `results/<label>/` and regenerates `RESULTS.md`. Finished cases are skipped when you run the
same label again; failed ones are retried. Delete `work/runs/<label>/` to redo a build, and run
`quality/analyze.sh --label <label>` to only redo the analysis.

The comparison against the previous build needs that build's outputs in the work directory. When
they are gone, the table says so; run the previous build again (the downloads are cached) to fill
it in.

Environment variables:

| Variable | Default | |
|---|---|---|
| `QUALITY_WORK` | `quality/work` | downloads, packages, models and outputs (several GB per build) |
| `QUALITY_LOCAL_IMAGES` | – | directory with the images marked `local` in `images.tsv` |
| `QUALITY_LOCK` | – | file to `flock` while the exports of one case and provider run, to share the GPU with other jobs |
| `QUALITY_MIGRAPHX` | – | directory with AMD's `onnxruntime-ep-migraphx` plugin; without it the `migraphx` runs are skipped |
| `QUALITY_REPO` | `CyberTimon/RapidRAW` | repository to download releases from |

MIGraphX compiles each model once per build, into `work/migraphx-cache/<label>/`. The runner exports
each `migraphx` case once to compile it and then measures a second export.

Every export gets a fresh profile (config, data and cache directories) with its own
`settings.json`, so caches never leak between cases. AI models are downloaded by the app itself
and checked against its pinned SHA-256; the suite keeps one copy in `work/models/` and hard-links
it into each profile.

## Test images

`images.tsv` lists the images with their SHA-256. The CC0 files come from
[raw.pixls.us](https://raw.pixls.us) and are downloaded by the runner; raw files are never
committed, only small crops and thumbnails of the outputs. The two Sony images (`dsc05140`,
`dsc05163`) are the suite author's own photos: they are shown in the results with permission but
not distributed. Without them the runner skips the cases that use them (`denoise` and `shake`
then need another image in `cases.tsv`).

## Files

| Path | |
|---|---|
| `run.sh` | downloads, container, settings, one export per case |
| `exec-case.sh` | runs one export with its own profile and records the time |
| `analyze.sh` | builds and runs the analysis tool |
| `Containerfile` | Ubuntu 24.04 with Mesa Vulkan drivers, xvfb and the RapidRAW package |
| `images.tsv`, `cases.tsv` | test images and cases |
| `tool/` | metrics, crops, heat maps and Markdown pages |
| `results/<label>/` | `results.json`, `README.md`, crops and heat maps of one build |
| `results/<label>/NOTES.md` | optional hand-written findings, shown on the build's page and in `RESULTS.md` |
| `RESULTS.md` | overview of all builds |

## Not included yet

- Inpainting and AI object removal: a headless export only applies fills that were made in the app.
- Learned metrics (LPIPS, DISTS) and no-reference scores: run [pyiqa](https://github.com/chaofengc/IQA-PyTorch)
  in a container over `work/runs/<label>/` and add its numbers to `results.json`.
- Butteraugli (no pure-Rust implementation) and AVIF (needs a native decoder).
