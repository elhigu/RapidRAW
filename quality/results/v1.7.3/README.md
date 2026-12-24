# RapidRAW quality results: v1.7.3

[All results](../../RESULTS.md) · [How the suite works](../../README.md)

| | |
|---|---|
| Build | official release `v1.7.3` (`03_RapidRAW_v1.7.3_ubuntu-24.04_amd64.deb`, sha256 `c83f9a89790d34f1a669475a7d994daa62ef6e6f63d39b27eb5cf3c3c2c722db`) |
| App version | 1.7.3 |
| GPU | AMD Radeon 890M Graphics (RADV GFX1150) (Vulkan, IntegratedGpu, driver: radv Mesa 25.2.8-0ubuntu0.24.04.5) |
| Container | ubuntu:24.04 `sha256:1e0a86e57d247923571b75e0aaf48a1449cf8c543d51fb3e07a4a7d7bfa79316`, mesa-vulkan-drivers 25.2.8-0ubuntu0.24.04.5 |
| Host | AMD Ryzen AI 9 HX 375 w/ Radeon 890M, Linux 7.3.0, power profile power-saver |
| Run | 2026-12-22T14:45:32Z (suite 256ac1fc) |
| Features found | aiDenoiseEnabled, aiUpscaleEnabled, shakeReductionEnabled, libonnxruntime_providers_webgpu.so |
| Compared against | [v1.7.2](../v1.7.2/README.md) |

`cpu` runs use the settings `aiGpuAcceleration: false` and `rawDecoding: cpu`; `gpu` runs use the defaults (GPU AI and automatic raw decoding). Times are wall-clock seconds of one headless export including app start, on a shared machine; the load average before and after is listed, so treat them as indicative.

## Notes

- **Shake reduction returns a black image**: 56 % of the blocks of dsc05140 are pure black with both `cpu` and `gpu` settings. Fixed in 1.7.4 (upstream commit ad1d9c3e).
- **GPU AI denoise failed**: after 2.5 minutes the GPU job hit the kernel timeout (`amdgpu: ring gfx_0.0.0 timeout`, then a ring reset), WebGPU reported `VK_ERROR_DEVICE_LOST` and the export failed with "Failed to generate AI results for export". The app switches to the CPU for later AI runs, but does not retry the export that failed.
- The develop output of the two high ISO Sony files changes against 1.7.2 (dsc05163: mean ΔE 3.9, SSIMULACRA2 39). The crops show the same tones with a different noise grain, which matches the faster demosaicing and the hot pixel removal that moved to the GPU.
- Shake reduction takes 794 s on the CPU and 249 s on the GPU for the 25 MP image.

## Runs

| Case | Image | Provider | Status | Time (s) | Load | Raw decoding | AI | Output |
|---|---|---|---|---:|---|---|---|---|
| develop | dsc05140 | cpu | ok | 3.8 | 9.6–9.2 | cpu | – | 6192x4128, 153.4 MB |
| develop | dsc05163 | cpu | ok | 3.8 | 13.1–12.2 | cpu | – | 6192x4128, 153.4 MB |
| develop | ducks | cpu | ok | 3.6 | 9.6–9.1 | cpu | – | 5472x3648, 119.8 MB |
| develop | town | cpu | ok | 4.2 | 5.3–5.1 | cpu | – | 4992x3328, 99.7 MB |
| develop | plants | cpu | ok | 2.6 | 9.9–9.3 | cpu | – | 3866x2908, 67.5 MB |
| develop | sunset | cpu | ok | 3.2 | 6.6–6.6 | cpu | – | 4272x2848, 73.0 MB |
| develop | toy | cpu | ok | 5.0 | 9.7–9.2 | cpu | – | 3712x5568, 124.0 MB |
| develop | dsc05140 | gpu | ok | 3.3 | 3.2–3.1 | gpu | – | 6192x4128, 153.4 MB |
| develop | dsc05163 | gpu | ok | 3.3 | 3.1–2.9 | gpu | – | 6192x4128, 153.4 MB |
| develop | ducks | gpu | ok | 3.2 | 2.9–2.9 | gpu | – | 5472x3648, 119.8 MB |
| develop | town | gpu | ok | 3.3 | 2.9–4.9 | gpu | – | 4992x3328, 99.7 MB |
| develop | plants | gpu | ok | 2.7 | 4.9–5.4 | gpu | – | 3866x2908, 67.5 MB |
| develop | sunset | gpu | ok | 4.7 | 5.4–5.2 | gpu | – | 4272x2848, 73.0 MB |
| develop | toy | gpu | ok | 4.2 | 5.2–5.2 | gpu | – | 3712x5568, 124.0 MB |
| jpeg75 | ducks | gpu | ok | 3.1 | 6.3–6.3 | gpu | – | 5472x3648, 3.0 MB |
| jpeg75 | town | gpu | ok | 3.3 | 6.3–7.8 | gpu | – | 4992x3328, 2.1 MB |
| jpeg75 | plants | gpu | ok | 2.5 | 7.8–7.5 | gpu | – | 3866x2908, 0.8 MB |
| jpeg90 | ducks | gpu | ok | 2.9 | 7.5–7.5 | gpu | – | 5472x3648, 5.6 MB |
| jpeg90 | town | gpu | ok | 3.8 | 7.5–7.8 | gpu | – | 4992x3328, 3.8 MB |
| jpeg90 | plants | gpu | ok | 2.5 | 7.8–7.3 | gpu | – | 3866x2908, 1.5 MB |
| jpeg100 | ducks | gpu | ok | 3.4 | 7.3–7.3 | gpu | – | 5472x3648, 14.3 MB |
| jpeg100 | town | gpu | ok | 3.6 | 7.3–6.9 | gpu | – | 4992x3328, 10.8 MB |
| jpeg100 | plants | gpu | ok | 3.3 | 6.9–7.1 | gpu | – | 3866x2908, 4.6 MB |
| webp90 | ducks | gpu | ok | 4.3 | 7.1–6.8 | gpu | – | 5472x3648, 4.7 MB |
| webp90 | town | gpu | ok | 4.3 | 6.8–6.5 | gpu | – | 4992x3328, 2.9 MB |
| webp90 | plants | gpu | ok | 3.5 | 6.5–6.8 | gpu | – | 3866x2908, 0.7 MB |
| jxl90 | ducks | gpu | ok | 9.9 | 6.8–6.0 | gpu | – | 5472x3648, 3.5 MB |
| jxl90 | town | gpu | ok | 9.3 | 6.0–6.0 | gpu | – | 4992x3328, 2.4 MB |
| jxl90 | plants | gpu | ok | 6.1 | 6.0–5.7 | gpu | – | 3866x2908, 0.7 MB |
| denoise | dsc05163 | cpu | ok | 384.5 | 5.7–50.5 | cpu | cpu | 6192x4128, 153.4 MB |
| denoise | dsc05163 | gpu | **failed** | 146.5 | 50.5–17.8 | gpu | webgpu failed, cpu | Failed to generate AI results for export: /onnxruntime_src/onnxruntime/core/providers/webgpu/buffer_manager.cc:737 void … |
| rapidres | plants | cpu | ok | 79.9 | 17.8–39.3 | cpu | cpu | 7732x5816, 269.8 MB |
| rapidres | plants | gpu | ok | 34.9 | 39.3–24.0 | gpu | webgpu | 7732x5816, 269.8 MB |
| shake | dsc05140 | cpu | ok | 793.7 | 3.7–28.2 | cpu | cpu | 6192x4128, 153.4 MB |
| shake | dsc05140 | gpu | ok | 248.8 | 3.5–10.3 | gpu | webgpu | 6192x4128, 153.4 MB |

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
| rapidres | plants | gpu | 96.0 | – | 0.00 | 0.01 | 0.8 | 0 |  |
| shake | dsc05140 | gpu | 96.0 | – | 0.00 | 0.01 | 0.5 | 0 |  |

## Changes against v1.7.2

| Case | Image | Provider | PSNR (dB) | SSIMULACRA2 | ΔE mean | ΔE p99 | ΔE max | Black blocks | Heat map |
|---|---|---|---:|---:|---:|---:|---:|---:|---|
| develop | dsc05140 | cpu | 41.5 | 77.7 | 0.85 | 4.19 | 19.5 | 0 | <a href="img/cpu-develop-dsc05140-vs-baseline.jpg"><img src="img/cpu-develop-dsc05140-vs-baseline.jpg" width="160"></a> |
| develop | dsc05163 | cpu | 29.7 | 39.3 | 3.90 | 13.84 | 35.5 | 0 | <a href="img/cpu-develop-dsc05163-vs-baseline.jpg"><img src="img/cpu-develop-dsc05163-vs-baseline.jpg" width="160"></a> |
| develop | ducks | cpu | 125.7 | – | 0.00 | 0.01 | 0.3 | 0 |  |
| develop | town | cpu | 60.5 | 90.9 | 0.13 | 0.79 | 10.9 | 0 | <a href="img/cpu-develop-town-vs-baseline.jpg"><img src="img/cpu-develop-town-vs-baseline.jpg" width="160"></a> |
| develop | plants | cpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| develop | sunset | cpu | 165.0 | – | 0.00 | 0.00 | 0.0 | 0 |  |
| develop | toy | cpu | 65.7 | 92.9 | 0.04 | 0.17 | 2.7 | 0 | <a href="img/cpu-develop-toy-vs-baseline.jpg"><img src="img/cpu-develop-toy-vs-baseline.jpg" width="160"></a> |
| develop | dsc05140 | gpu | 41.5 | 77.7 | 0.85 | 4.19 | 19.5 | 0 | <a href="img/gpu-develop-dsc05140-vs-baseline.jpg"><img src="img/gpu-develop-dsc05140-vs-baseline.jpg" width="160"></a> |
| develop | dsc05163 | gpu | 29.7 | 39.3 | 3.90 | 13.84 | 35.5 | 0 | <a href="img/gpu-develop-dsc05163-vs-baseline.jpg"><img src="img/gpu-develop-dsc05163-vs-baseline.jpg" width="160"></a> |
| develop | ducks | gpu | 122.8 | – | 0.00 | 0.01 | 0.3 | 0 |  |
| develop | town | gpu | 60.4 | 90.9 | 0.13 | 0.79 | 13.2 | 0 | <a href="img/gpu-develop-town-vs-baseline.jpg"><img src="img/gpu-develop-town-vs-baseline.jpg" width="160"></a> |
| develop | plants | gpu | 118.8 | – | 0.00 | 0.01 | 0.1 | 0 |  |
| develop | sunset | gpu | 123.3 | – | 0.00 | 0.01 | 0.1 | 0 |  |
| develop | toy | gpu | 65.7 | 92.8 | 0.04 | 0.17 | 2.7 | 0 | <a href="img/gpu-develop-toy-vs-baseline.jpg"><img src="img/gpu-develop-toy-vs-baseline.jpg" width="160"></a> |
| jpeg75 | ducks | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| jpeg75 | town | gpu | 47.8 | 83.6 | 0.34 | 3.12 | 11.9 | 0 |  |
| jpeg75 | plants | gpu | 97.1 | 98.2 | 0.00 | 0.01 | 1.2 | 0 |  |
| jpeg90 | ducks | gpu | 98.9 | – | 0.00 | 0.01 | 1.0 | 0 |  |
| jpeg90 | town | gpu | 47.9 | 86.9 | 0.38 | 2.31 | 11.5 | 0 |  |
| jpeg90 | plants | gpu | 93.4 | 97.7 | 0.00 | 0.01 | 2.0 | 0 |  |
| jpeg100 | ducks | gpu | 98.9 | 97.8 | 0.00 | 0.01 | 2.5 | 0 |  |
| jpeg100 | town | gpu | 50.8 | 89.7 | 0.36 | 2.26 | 12.5 | 0 |  |
| jpeg100 | plants | gpu | 92.4 | 97.0 | 0.00 | 0.01 | 2.1 | 0 |  |
| webp90 | ducks | gpu | 49.4 | 86.9 | 0.11 | 1.50 | 4.8 | 0 |  |
| webp90 | town | gpu | 43.4 | 80.7 | 0.74 | 3.17 | 13.8 | 0 |  |
| webp90 | plants | gpu | 98.5 | 98.9 | 0.00 | 0.01 | 1.0 | 0 |  |
| jxl90 | ducks | gpu | 81.9 | 95.7 | 0.00 | 0.01 | 3.9 | 0 |  |
| jxl90 | town | gpu | 46.2 | 83.6 | 0.39 | 2.16 | 13.2 | 0 |  |
| jxl90 | plants | gpu | 81.9 | 96.3 | 0.00 | 0.01 | 2.8 | 0 |  |
| denoise | dsc05163 | cpu | 30.1 | 14.2 | 3.48 | 7.89 | 31.8 | 0 | <a href="img/cpu-denoise-dsc05163-vs-baseline.jpg"><img src="img/cpu-denoise-dsc05163-vs-baseline.jpg" width="160"></a> |
| rapidres | plants | cpu | 45.0 | 76.3 | 0.50 | 2.29 | 16.2 | 0 | <a href="img/cpu-rapidres-plants-vs-baseline.jpg"><img src="img/cpu-rapidres-plants-vs-baseline.jpg" width="160"></a> |
| rapidres | plants | gpu | 45.0 | 76.3 | 0.50 | 2.29 | 16.2 | 0 | <a href="img/gpu-rapidres-plants-vs-baseline.jpg"><img src="img/gpu-rapidres-plants-vs-baseline.jpg" width="160"></a> |

## AI passes

New black blocks: share of 32 px blocks that are pure black in the AI output but not dark in the plain develop of the same provider.

| Case | Image | Provider | Status | Time (s) | AI | Models | New black blocks |
|---|---|---|---|---:|---|---|---:|
| denoise | dsc05163 | cpu | ok | 384.5 | cpu | nind_denoise_utnet_684.onnx | 0 |
| denoise | dsc05163 | gpu | **failed** | 146.5 | webgpu failed, cpu | nind_denoise_utnet_684.onnx | – |
| rapidres | plants | cpu | ok | 79.9 | cpu | 2xBHI_small_span_rapidraw.onnx, 2xBHI_small_span_rapidraw_v4.onnx | 0 |
| rapidres | plants | gpu | ok | 34.9 | webgpu | 2xBHI_small_span_rapidraw.onnx, 2xBHI_small_span_rapidraw_v4.onnx | 0 |
| shake | dsc05140 | cpu | ok | 793.7 | cpu | fftformer_realblur_j_rapidraw.onnx | 56.47 % |
| shake | dsc05140 | gpu | ok | 248.8 | webgpu | fftformer_realblur_j_rapidraw.onnx | 56.47 % |

| Case | Image | Develop (gpu) | gpu | cpu |
|---|---|---|---|---|
| denoise | dsc05163 | <a href="img/gpu-develop-dsc05163.jpg"><img src="img/gpu-develop-dsc05163.jpg" width="240"></a> | – | <a href="img/cpu-denoise-dsc05163.jpg"><img src="img/cpu-denoise-dsc05163.jpg" width="240"></a> |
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
