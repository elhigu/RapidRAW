# RapidRAW quality results: v1.7.4-perf.1

[All results](../../RESULTS.md) · [How the suite works](../../README.md)

| | |
|---|---|
| Build | package `03_RapidRAW_v1.7.4_ubuntu-24.04_amd64.deb` (sha256 `28feebd6044069366f5c4ba04d73db136bc7de0b2dcac4e65b3c0c4cb8ba7e05`) |
| App version | 1.7.4 |
| GPU | AMD Radeon 890M Graphics (RADV GFX1150) (Vulkan, IntegratedGpu, driver: radv Mesa 25.2.8-0ubuntu0.24.04.5) |
| Container | ubuntu:24.04 `sha256:2cdbdced2e493da98397988c0b9d4da21e8d4e4294a9bda51ee17d2df95e246a`, mesa-vulkan-drivers 25.2.8-0ubuntu0.24.04.5 |
| Host | AMD Ryzen AI 9 HX 375 w/ Radeon 890M, Linux 7.3.0, power profile power-saver |
| Run | 2026-12-23T16:46:56Z (suite 80c5e746) |
| Features found | aiDenoiseEnabled, aiUpscaleEnabled, shakeReductionEnabled, libonnxruntime_providers_webgpu.so |
| Compared against | [v1.7.4](../v1.7.4/README.md) |

`cpu` runs use the settings `aiGpuAcceleration: false` and `rawDecoding: cpu`; `gpu` runs use the defaults (GPU AI and automatic raw decoding). Times are wall-clock seconds of one headless export including app start, on a shared machine; the load average before and after is listed, so treat them as indicative.

## Notes

- First build of the [elhigu/RapidRAW](https://github.com/elhigu/RapidRAW) fork in the suite, tested from its released Ubuntu 24.04 package with default settings (no Half Precision or AMD MIGraphX). The fork is based on 1.7.4 plus upstream changes up to 22 December 2026.
- 34 of the 35 outputs are identical to 1.7.4. The exception is AI denoise on the CPU, which differs only by rounding (max ΔE 0.4, PSNR 105 dB).
- AI denoise of the 25 MP image takes 81 s on the GPU instead of 425 s, with identical output, and 173 s instead of 212 s on the CPU. It finished without a GPU timeout.
- RapidRes and shake reduction times are about the same as in 1.7.4: with default settings the fork changes nothing in them.

## Runs

| Case | Image | Provider | Status | Time (s) | Load | Raw decoding | AI | Output |
|---|---|---|---|---:|---|---|---|---|
| develop | dsc05140 | cpu | ok | 5.3 | 2.5–2.5 | cpu | – | 6192x4128, 153.4 MB |
| develop | dsc05163 | cpu | ok | 5.3 | 2.5–2.8 | cpu | – | 6192x4128, 153.4 MB |
| develop | ducks | cpu | ok | 4.8 | 2.8–3.4 | cpu | – | 5472x3648, 119.8 MB |
| develop | town | cpu | ok | 5.2 | 3.4–4.6 | cpu | – | 4992x3328, 99.7 MB |
| develop | plants | cpu | ok | 4.1 | 4.6–6.7 | cpu | – | 3866x2908, 67.5 MB |
| develop | sunset | cpu | ok | 4.3 | 6.7–7.5 | cpu | – | 4272x2848, 73.0 MB |
| develop | toy | cpu | ok | 5.3 | 7.5–8.8 | cpu | – | 3712x5568, 124.0 MB |
| develop | dsc05140 | gpu | ok | 5.4 | 8.8–9.1 | gpu | – | 6192x4128, 153.4 MB |
| develop | dsc05163 | gpu | ok | 5.2 | 9.0–8.6 | gpu | – | 6192x4128, 153.4 MB |
| develop | ducks | gpu | ok | 4.8 | 8.6–8.1 | gpu | – | 5472x3648, 119.8 MB |
| develop | town | gpu | ok | 5.1 | 8.1–7.7 | gpu | – | 4992x3328, 99.7 MB |
| develop | plants | gpu | ok | 4.4 | 7.7–7.3 | gpu | – | 3866x2908, 67.5 MB |
| develop | sunset | gpu | ok | 4.6 | 7.3–6.9 | gpu | – | 4272x2848, 73.0 MB |
| develop | toy | gpu | ok | 5.5 | 6.9–8.4 | gpu | – | 3712x5568, 124.0 MB |
| jpeg75 | ducks | gpu | ok | 4.4 | 8.4–8.0 | gpu | – | 5472x3648, 3.0 MB |
| jpeg75 | town | gpu | ok | 4.4 | 8.0–7.5 | gpu | – | 4992x3328, 2.1 MB |
| jpeg75 | plants | gpu | ok | 3.5 | 7.5–7.5 | gpu | – | 3866x2908, 0.8 MB |
| jpeg90 | ducks | gpu | ok | 4.3 | 7.2–7.2 | gpu | – | 5472x3648, 5.6 MB |
| jpeg90 | town | gpu | ok | 4.5 | 6.8–6.8 | gpu | – | 4992x3328, 3.8 MB |
| jpeg90 | plants | gpu | ok | 3.6 | 6.4–6.4 | gpu | – | 3866x2908, 1.5 MB |
| jpeg100 | ducks | gpu | ok | 4.7 | 6.4–6.0 | gpu | – | 5472x3648, 14.3 MB |
| jpeg100 | town | gpu | ok | 4.8 | 6.0–6.0 | gpu | – | 4992x3328, 10.8 MB |
| jpeg100 | plants | gpu | ok | 3.7 | 6.0–5.8 | gpu | – | 3866x2908, 4.6 MB |
| webp90 | ducks | gpu | ok | 7.2 | 5.8–5.3 | gpu | – | 5472x3648, 4.7 MB |
| webp90 | town | gpu | ok | 6.7 | 5.3–5.2 | gpu | – | 4992x3328, 2.9 MB |
| webp90 | plants | gpu | ok | 4.6 | 5.2–5.0 | gpu | – | 3866x2908, 0.7 MB |
| jxl90 | ducks | gpu | ok | 17.1 | 5.0–5.6 | gpu | – | 5472x3648, 3.5 MB |
| jxl90 | town | gpu | ok | 14.6 | 5.6–4.9 | gpu | – | 4992x3328, 2.4 MB |
| jxl90 | plants | gpu | ok | 9.7 | 4.9–4.4 | gpu | – | 3866x2908, 0.7 MB |
| denoise | dsc05163 | cpu | ok | 172.8 | 4.4–27.4 | cpu | cpu | 6192x4128, 153.4 MB |
| denoise | dsc05163 | gpu | ok | 81.3 | 27.4–7.9 | gpu | webgpu | 6192x4128, 153.4 MB |
| rapidres | plants | cpu | ok | 49.3 | 7.9–20.4 | cpu | cpu | 7732x5816, 269.8 MB |
| rapidres | plants | gpu | ok | 30.6 | 19.1–12.4 | gpu | webgpu | 7732x5816, 269.8 MB |
| shake | dsc05140 | cpu | ok | 591.7 | 12.4–24.0 | cpu | cpu | 6192x4128, 153.4 MB |
| shake | dsc05140 | gpu | ok | 234.6 | 24.0–3.9 | gpu | webgpu | 6192x4128, 153.4 MB |

## GPU against CPU

The outputs on the graphics card compared with the `cpu` output of the same build. PSNR and ΔE (CIEDE2000) are computed on the full image; black blocks is the share of 32 px blocks that are pure black in one output but not dark in the other. Heat maps show the largest ΔE per area (black 0, yellow 10 or more).

| Case | Image | Provider | PSNR (dB) | SSIMULACRA2 | ΔE mean | ΔE p99 | ΔE max | Black blocks | Heat map |
|---|---|---|---:|---:|---:|---:|---:|---:|---|
| develop | dsc05140 | gpu | 106.1 | – | 0.00 | 0.01 | 0.2 | 0 |  |
| develop | dsc05163 | gpu | 99.4 | 94.5 | 0.00 | 0.01 | 3.5 | 0 | <a href="img/gpu-develop-dsc05163-vs-cpu.jpg"><img src="img/gpu-develop-dsc05163-vs-cpu.jpg" width="160"></a> |
| develop | ducks | gpu | 107.7 | 96.7 | 0.00 | 0.01 | 1.1 | 0 | <a href="img/gpu-develop-ducks-vs-cpu.jpg"><img src="img/gpu-develop-ducks-vs-cpu.jpg" width="160"></a> |
| develop | town | gpu | 70.0 | 91.9 | 0.00 | 0.07 | 10.1 | 0 | <a href="img/gpu-develop-town-vs-cpu.jpg"><img src="img/gpu-develop-town-vs-cpu.jpg" width="160"></a> |
| develop | plants | gpu | 110.3 | – | 0.00 | 0.01 | 0.1 | 0 |  |
| develop | sunset | gpu | 110.9 | – | 0.00 | 0.01 | 0.4 | 0 |  |
| develop | toy | gpu | 113.8 | – | 0.00 | 0.01 | 0.1 | 0 |  |
| denoise | dsc05163 | gpu | 96.5 | – | 0.00 | 0.01 | 0.6 | 0 |  |
| rapidres | plants | gpu | 96.0 | – | 0.00 | 0.01 | 0.8 | 0 |  |
| shake | dsc05140 | gpu | 94.6 | – | 0.00 | 0.01 | 0.5 | 0 |  |

## Changes against v1.7.4

| Case | Image | Provider | PSNR (dB) | SSIMULACRA2 | ΔE mean | ΔE p99 | ΔE max | Black blocks | Heat map |
|---|---|---|---:|---:|---:|---:|---:|---:|---|
| develop | dsc05140 | cpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| develop | dsc05163 | cpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| develop | ducks | cpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| develop | town | cpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| develop | plants | cpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| develop | sunset | cpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| develop | toy | cpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| develop | dsc05140 | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| develop | dsc05163 | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| develop | ducks | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| develop | town | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| develop | plants | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| develop | sunset | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| develop | toy | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| jpeg75 | ducks | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| jpeg75 | town | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| jpeg75 | plants | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| jpeg90 | ducks | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| jpeg90 | town | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| jpeg90 | plants | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| jpeg100 | ducks | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| jpeg100 | town | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| jpeg100 | plants | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| webp90 | ducks | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| webp90 | town | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| webp90 | plants | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| jxl90 | ducks | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| jxl90 | town | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| jxl90 | plants | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| denoise | dsc05163 | cpu | 105.5 | – | 0.00 | 0.01 | 0.4 | 0 |  |
| denoise | dsc05163 | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| rapidres | plants | cpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| rapidres | plants | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| shake | dsc05140 | cpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| shake | dsc05140 | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |

## AI passes

New black blocks: share of 32 px blocks that are pure black in the AI output but not dark in the plain develop of the same provider.

| Case | Image | Provider | Status | Time (s) | AI | Models | New black blocks |
|---|---|---|---|---:|---|---|---:|
| denoise | dsc05163 | cpu | ok | 172.8 | cpu | nind_denoise_utnet_684.onnx | 0 |
| denoise | dsc05163 | gpu | ok | 81.3 | webgpu | nind_denoise_utnet_684.onnx | 0 |
| rapidres | plants | cpu | ok | 49.3 | cpu | 2xBHI_small_span_rapidraw_v4.onnx | 0 |
| rapidres | plants | gpu | ok | 30.6 | webgpu | 2xBHI_small_span_rapidraw_v4.onnx | 0 |
| shake | dsc05140 | cpu | ok | 591.7 | cpu | fftformer_realblur_j_rapidraw.onnx | 0 |
| shake | dsc05140 | gpu | ok | 234.6 | webgpu | fftformer_realblur_j_rapidraw.onnx | 0 |

| Case | Image | Develop (gpu) | gpu | cpu |
|---|---|---|---|---|
| denoise | dsc05163 | <a href="img/gpu-develop-dsc05163.jpg"><img src="img/gpu-develop-dsc05163.jpg" width="240"></a> | <a href="img/gpu-denoise-dsc05163.jpg"><img src="img/gpu-denoise-dsc05163.jpg" width="240"></a> | <a href="img/cpu-denoise-dsc05163.jpg"><img src="img/cpu-denoise-dsc05163.jpg" width="240"></a> |
| rapidres | plants | <a href="img/gpu-develop-plants.jpg"><img src="img/gpu-develop-plants.jpg" width="240"></a> | <a href="img/gpu-rapidres-plants.jpg"><img src="img/gpu-rapidres-plants.jpg" width="240"></a> | <a href="img/cpu-rapidres-plants.jpg"><img src="img/cpu-rapidres-plants.jpg" width="240"></a> |
| shake | dsc05140 | <a href="img/gpu-develop-dsc05140.jpg"><img src="img/gpu-develop-dsc05140.jpg" width="240"></a> | <a href="img/gpu-shake-dsc05140.jpg"><img src="img/gpu-shake-dsc05140.jpg" width="240"></a> | <a href="img/cpu-shake-dsc05140.jpg"><img src="img/cpu-shake-dsc05140.jpg" width="240"></a> |

## Encodings

Each encoding compared with the 16-bit TIFF develop of the same build and provider.

| Image | Case | Size (KB) | Bits per pixel | PSNR (dB) | SSIMULACRA2 | ΔE mean | ΔE p99 | ΔE max | Black blocks | Note |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| ducks | jpeg75 | 2921 | 1.20 | 36.0 | 66.1 | 1.64 | 4.11 | 13.6 | 0 |  |
| town | jpeg75 | 2010 | 0.99 | 37.4 | 72.6 | 1.36 | 4.03 | 14.7 | 0 |  |
| plants | jpeg75 | 765 | 0.56 | 43.1 | 78.4 | 0.85 | 2.36 | 8.4 | 0 |  |
| ducks | jpeg90 | 5495 | 2.25 | 39.6 | 80.7 | 1.16 | 2.74 | 9.2 | 0 |  |
| town | jpeg90 | 3757 | 1.85 | 40.7 | 82.1 | 0.97 | 2.60 | 6.7 | 0 |  |
| plants | jpeg90 | 1468 | 1.07 | 45.5 | 85.8 | 0.69 | 1.75 | 5.3 | 0 |  |
| ducks | jpeg100 | 14008 | 5.75 | 49.0 | 89.7 | 0.77 | 2.02 | 4.5 | 0 |  |
| town | jpeg100 | 10543 | 5.20 | 49.2 | 88.3 | 0.67 | 1.68 | 4.1 | 0 |  |
| plants | jpeg100 | 4454 | 3.25 | 49.8 | 89.5 | 0.60 | 1.46 | 4.4 | 0 |  |
| ducks | webp90 | 4614 | 1.89 | 41.2 | 77.9 | 1.39 | 3.56 | 9.4 | 0 |  |
| town | webp90 | 2880 | 1.42 | 41.8 | 80.5 | 1.07 | 2.88 | 7.8 | 0 |  |
| plants | webp90 | 637 | 0.46 | 44.0 | 79.6 | 0.83 | 2.34 | 7.2 | 0 |  |
| ducks | jxl90 | 3455 | 1.42 | 39.6 | 75.8 | 1.22 | 3.13 | 10.8 | 0 | decoded with djxl |
| town | jxl90 | 2365 | 1.17 | 40.7 | 80.6 | 0.93 | 2.73 | 10.0 | 0 | decoded with djxl |
| plants | jxl90 | 730 | 0.53 | 45.1 | 84.7 | 0.65 | 1.83 | 7.2 | 0 | decoded with djxl |

## Develop crops

| Image | Thumbnail | gpu | cpu |
|---|---|---|---|
| dsc05140 | <a href="img/thumb-dsc05140.jpg"><img src="img/thumb-dsc05140.jpg" width="200"></a> | <a href="img/gpu-develop-dsc05140.jpg"><img src="img/gpu-develop-dsc05140.jpg" width="200"></a> | <a href="img/cpu-develop-dsc05140.jpg"><img src="img/cpu-develop-dsc05140.jpg" width="200"></a> |
| dsc05163 | <a href="img/thumb-dsc05163.jpg"><img src="img/thumb-dsc05163.jpg" width="200"></a> | <a href="img/gpu-develop-dsc05163.jpg"><img src="img/gpu-develop-dsc05163.jpg" width="200"></a> | <a href="img/cpu-develop-dsc05163.jpg"><img src="img/cpu-develop-dsc05163.jpg" width="200"></a> |
| ducks | <a href="img/thumb-ducks.jpg"><img src="img/thumb-ducks.jpg" width="200"></a> | <a href="img/gpu-develop-ducks.jpg"><img src="img/gpu-develop-ducks.jpg" width="200"></a> | <a href="img/cpu-develop-ducks.jpg"><img src="img/cpu-develop-ducks.jpg" width="200"></a> |
| town | <a href="img/thumb-town.jpg"><img src="img/thumb-town.jpg" width="200"></a> | <a href="img/gpu-develop-town.jpg"><img src="img/gpu-develop-town.jpg" width="200"></a> | <a href="img/cpu-develop-town.jpg"><img src="img/cpu-develop-town.jpg" width="200"></a> |
| plants | <a href="img/thumb-plants.jpg"><img src="img/thumb-plants.jpg" width="200"></a> | <a href="img/gpu-develop-plants.jpg"><img src="img/gpu-develop-plants.jpg" width="200"></a> | <a href="img/cpu-develop-plants.jpg"><img src="img/cpu-develop-plants.jpg" width="200"></a> |
| sunset | <a href="img/thumb-sunset.jpg"><img src="img/thumb-sunset.jpg" width="200"></a> | <a href="img/gpu-develop-sunset.jpg"><img src="img/gpu-develop-sunset.jpg" width="200"></a> | <a href="img/cpu-develop-sunset.jpg"><img src="img/cpu-develop-sunset.jpg" width="200"></a> |
| toy | <a href="img/thumb-toy.jpg"><img src="img/thumb-toy.jpg" width="200"></a> | <a href="img/gpu-develop-toy.jpg"><img src="img/gpu-develop-toy.jpg" width="200"></a> | <a href="img/cpu-develop-toy.jpg"><img src="img/cpu-develop-toy.jpg" width="200"></a> |
