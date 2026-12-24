# RapidRAW quality results: v1.7.4

[All results](../../RESULTS.md) · [How the suite works](../../README.md)

| | |
|---|---|
| Build | official release `v1.7.4` (`03_RapidRAW_v1.7.4_ubuntu-24.04_amd64.deb`, sha256 `96b54febf871c6929d017b4f172ddc5d1f89fb3ab6d761cea0631fe994f3d7bd`) |
| App version | 1.7.4 |
| GPU | AMD Radeon 890M Graphics (RADV GFX1150) (Vulkan, IntegratedGpu, driver: radv Mesa 25.2.8-0ubuntu0.24.04.5) |
| Container | ubuntu:24.04 `sha256:1e0a86e57d247923571b75e0aaf48a1449cf8c543d51fb3e07a4a7d7bfa79316`, mesa-vulkan-drivers 25.2.8-0ubuntu0.24.04.5 |
| Host | AMD Ryzen AI 9 HX 375 w/ Radeon 890M, Linux 7.3.0, power profile power-saver |
| Run | 2026-12-22T15:28:12Z (suite 256ac1fc) |
| Features found | aiDenoiseEnabled, aiUpscaleEnabled, birefnet_general_lite.onnx, relightNormalMap, shakeReductionEnabled, libonnxruntime_providers_webgpu.so |
| Compared against | [v1.7.3](../v1.7.3/README.md) |

`cpu` runs use the settings `aiGpuAcceleration: false` and `rawDecoding: cpu`; `gpu` runs use the defaults (GPU AI and automatic raw decoding). Times are wall-clock seconds of one headless export including app start, on a shared machine; the load average before and after is listed, so treat them as indicative.

## Notes

- Shake reduction works again: no black blocks with either setting (in 1.7.3, 56 % of the blocks were black).
- Every other output is byte-identical to 1.7.3, with both `cpu` and `gpu` settings.
- GPU AI denoise finished in this run (425 s against 212 s on the CPU) and matches the CPU output (max ΔE 0.6). In a trial run outside the suite, GPU AI denoise of another image (plants) still hit the same GPU timeout and `VK_ERROR_DEVICE_LOST` as in 1.7.3.

## Runs

| Case | Image | Provider | Status | Time (s) | Load | Raw decoding | AI | Output |
|---|---|---|---|---:|---|---|---|---|
| develop | dsc05140 | cpu | ok | 4.0 | 4.9–4.9 | cpu | – | 6192x4128, 153.4 MB |
| develop | dsc05163 | cpu | ok | 4.0 | 4.9–6.9 | cpu | – | 6192x4128, 153.4 MB |
| develop | ducks | cpu | ok | 4.0 | 6.9–6.7 | cpu | – | 5472x3648, 119.8 MB |
| develop | town | cpu | ok | 3.9 | 6.7–8.5 | cpu | – | 4992x3328, 99.7 MB |
| develop | plants | cpu | ok | 14.5 | 18.3–23.6 | cpu | – | 3866x2908, 67.5 MB |
| develop | sunset | cpu | ok | 13.1 | 23.6–25.6 | cpu | – | 4272x2848, 73.0 MB |
| develop | toy | cpu | ok | 3.6 | 8.5–8.0 | cpu | – | 3712x5568, 124.0 MB |
| develop | dsc05140 | gpu | ok | 3.5 | 8.0–8.0 | gpu | – | 6192x4128, 153.4 MB |
| develop | dsc05163 | gpu | ok | 3.8 | 8.0–7.6 | gpu | – | 6192x4128, 153.4 MB |
| develop | ducks | gpu | ok | 3.1 | 7.6–9.5 | gpu | – | 5472x3648, 119.8 MB |
| develop | town | gpu | ok | 3.5 | 9.5–9.1 | gpu | – | 4992x3328, 99.7 MB |
| develop | plants | gpu | ok | 4.9 | 25.6–24.2 | gpu | – | 3866x2908, 67.5 MB |
| develop | sunset | gpu | ok | 4.6 | 24.2–22.7 | gpu | – | 4272x2848, 73.0 MB |
| develop | toy | gpu | ok | 3.5 | 9.1–9.1 | gpu | – | 3712x5568, 124.0 MB |
| jpeg75 | ducks | gpu | ok | 2.9 | 8.7–8.7 | gpu | – | 5472x3648, 3.0 MB |
| jpeg75 | town | gpu | ok | 3.1 | 8.7–8.7 | gpu | – | 4992x3328, 2.1 MB |
| jpeg75 | plants | gpu | ok | 2.4 | 8.7–8.7 | gpu | – | 3866x2908, 0.8 MB |
| jpeg90 | ducks | gpu | ok | 3.2 | 8.7–8.4 | gpu | – | 5472x3648, 5.6 MB |
| jpeg90 | town | gpu | ok | 3.2 | 8.4–8.0 | gpu | – | 4992x3328, 3.8 MB |
| jpeg90 | plants | gpu | ok | 2.4 | 8.0–8.0 | gpu | – | 3866x2908, 1.5 MB |
| jpeg100 | ducks | gpu | ok | 3.3 | 8.0–7.6 | gpu | – | 5472x3648, 14.3 MB |
| jpeg100 | town | gpu | ok | 3.8 | 7.6–9.0 | gpu | – | 4992x3328, 10.8 MB |
| jpeg100 | plants | gpu | ok | 2.6 | 9.0–9.0 | gpu | – | 3866x2908, 4.6 MB |
| webp90 | ducks | gpu | ok | 4.5 | 9.0–8.6 | gpu | – | 5472x3648, 4.7 MB |
| webp90 | town | gpu | ok | 4.3 | 8.6–8.2 | gpu | – | 4992x3328, 2.9 MB |
| webp90 | plants | gpu | ok | 3.0 | 8.2–8.0 | gpu | – | 3866x2908, 0.7 MB |
| jxl90 | ducks | gpu | ok | 10.7 | 8.0–7.4 | gpu | – | 5472x3648, 3.5 MB |
| jxl90 | town | gpu | ok | 9.8 | 7.4–6.9 | gpu | – | 4992x3328, 2.4 MB |
| jxl90 | plants | gpu | ok | 6.4 | 6.9–6.9 | gpu | – | 3866x2908, 0.7 MB |
| denoise | dsc05163 | cpu | ok | 212.1 | 6.9–30.2 | cpu | cpu | 6192x4128, 153.4 MB |
| denoise | dsc05163 | gpu | ok | 424.7 | 30.2–2.8 | gpu | webgpu | 6192x4128, 153.4 MB |
| rapidres | plants | cpu | ok | 50.1 | 2.8–16.7 | cpu | cpu | 7732x5816, 269.8 MB |
| rapidres | plants | gpu | ok | 32.9 | 16.7–10.9 | gpu | webgpu | 7732x5816, 269.8 MB |
| shake | dsc05140 | cpu | ok | 652.4 | 10.9–28.1 | cpu | cpu | 6192x4128, 153.4 MB |
| shake | dsc05140 | gpu | ok | 232.7 | 28.1–6.1 | gpu | webgpu | 6192x4128, 153.4 MB |
| mask | ducks | cpu | ok | 43.1 | 2.3–3.4 | cpu | cpu | 5472x3648, 119.8 MB |
| mask | toy | cpu | ok | 21.1 | 3.4–4.2 | cpu | cpu | 3712x5568, 124.0 MB |
| mask | ducks | gpu | ok | 20.0 | 4.2–5.0 | gpu | cpu | 5472x3648, 119.8 MB |
| mask | toy | gpu | ok | 21.0 | 5.0–5.7 | gpu | cpu | 3712x5568, 124.0 MB |
| relight | toy | cpu | ok | 22.5 | 0.5–2.4 | cpu | cpu | 3712x5568, 124.0 MB |
| relight | toy | gpu | ok | 8.7 | 2.4–2.6 | gpu | webgpu | 3712x5568, 124.0 MB |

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
| denoise | dsc05163 | gpu | 96.4 | – | 0.00 | 0.01 | 0.6 | 0 |  |
| rapidres | plants | gpu | 96.0 | – | 0.00 | 0.01 | 0.8 | 0 |  |
| shake | dsc05140 | gpu | 94.6 | – | 0.00 | 0.01 | 0.5 | 0 |  |
| mask | ducks | gpu | 95.5 | 95.1 | 0.00 | 0.01 | 1.1 | 0 | <a href="img/gpu-mask-ducks-vs-cpu.jpg"><img src="img/gpu-mask-ducks-vs-cpu.jpg" width="160"></a> |
| mask | toy | gpu | 97.1 | – | 0.00 | 0.01 | 0.2 | 0 |  |
| relight | toy | gpu | 101.6 | – | 0.00 | 0.01 | 0.1 | 0 |  |

## Changes against v1.7.3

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
| denoise | dsc05163 | cpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| rapidres | plants | cpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| rapidres | plants | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| shake | dsc05140 | cpu | 11.9 | -64.2 | 11.21 | 100.00 | 100.0 | 56.30 % | <a href="img/cpu-shake-dsc05140-vs-baseline.jpg"><img src="img/cpu-shake-dsc05140-vs-baseline.jpg" width="160"></a> |
| shake | dsc05140 | gpu | 11.9 | -64.2 | 11.21 | 100.00 | 100.0 | 56.30 % | <a href="img/gpu-shake-dsc05140-vs-baseline.jpg"><img src="img/gpu-shake-dsc05140-vs-baseline.jpg" width="160"></a> |

## AI passes

New black blocks: share of 32 px blocks that are pure black in the AI output but not dark in the plain develop of the same provider.

| Case | Image | Provider | Status | Time (s) | AI | Models | New black blocks |
|---|---|---|---|---:|---|---|---:|
| denoise | dsc05163 | cpu | ok | 212.1 | cpu | nind_denoise_utnet_684.onnx | 0 |
| denoise | dsc05163 | gpu | ok | 424.7 | webgpu | nind_denoise_utnet_684.onnx | 0 |
| rapidres | plants | cpu | ok | 50.1 | cpu | 2xBHI_small_span_rapidraw.onnx, 2xBHI_small_span_rapidraw_v4.onnx | 0 |
| rapidres | plants | gpu | ok | 32.9 | webgpu | 2xBHI_small_span_rapidraw.onnx, 2xBHI_small_span_rapidraw_v4.onnx | 0 |
| shake | dsc05140 | cpu | ok | 652.4 | cpu | fftformer_realblur_j_rapidraw.onnx | 0 |
| shake | dsc05140 | gpu | ok | 232.7 | webgpu | fftformer_realblur_j_rapidraw.onnx | 0 |
| mask | ducks | cpu | ok | 43.1 | cpu | birefnet_general_lite.onnx | 0 |
| mask | toy | cpu | ok | 21.1 | cpu | birefnet_general_lite.onnx | 0 |
| mask | ducks | gpu | ok | 20.0 | cpu | birefnet_general_lite.onnx | 0 |
| mask | toy | gpu | ok | 21.0 | cpu | birefnet_general_lite.onnx | 0 |
| relight | toy | cpu | ok | 22.5 | cpu | moge-2-vits-normal-onnx.onnx | 0 |
| relight | toy | gpu | ok | 8.7 | webgpu | moge-2-vits-normal-onnx.onnx | 0 |

| Case | Image | Develop (gpu) | gpu | cpu |
|---|---|---|---|---|
| denoise | dsc05163 | <a href="img/gpu-develop-dsc05163.jpg"><img src="img/gpu-develop-dsc05163.jpg" width="240"></a> | <a href="img/gpu-denoise-dsc05163.jpg"><img src="img/gpu-denoise-dsc05163.jpg" width="240"></a> | <a href="img/cpu-denoise-dsc05163.jpg"><img src="img/cpu-denoise-dsc05163.jpg" width="240"></a> |
| rapidres | plants | <a href="img/gpu-develop-plants.jpg"><img src="img/gpu-develop-plants.jpg" width="240"></a> | <a href="img/gpu-rapidres-plants.jpg"><img src="img/gpu-rapidres-plants.jpg" width="240"></a> | <a href="img/cpu-rapidres-plants.jpg"><img src="img/cpu-rapidres-plants.jpg" width="240"></a> |
| shake | dsc05140 | <a href="img/gpu-develop-dsc05140.jpg"><img src="img/gpu-develop-dsc05140.jpg" width="240"></a> | <a href="img/gpu-shake-dsc05140.jpg"><img src="img/gpu-shake-dsc05140.jpg" width="240"></a> | <a href="img/cpu-shake-dsc05140.jpg"><img src="img/cpu-shake-dsc05140.jpg" width="240"></a> |
| mask | ducks | <a href="img/gpu-develop-ducks.jpg"><img src="img/gpu-develop-ducks.jpg" width="240"></a> | <a href="img/gpu-mask-ducks.jpg"><img src="img/gpu-mask-ducks.jpg" width="240"></a> | <a href="img/cpu-mask-ducks.jpg"><img src="img/cpu-mask-ducks.jpg" width="240"></a> |
| mask | toy | <a href="img/gpu-develop-toy.jpg"><img src="img/gpu-develop-toy.jpg" width="240"></a> | <a href="img/gpu-mask-toy.jpg"><img src="img/gpu-mask-toy.jpg" width="240"></a> | <a href="img/cpu-mask-toy.jpg"><img src="img/cpu-mask-toy.jpg" width="240"></a> |
| mask | ducks | <a href="img/gpu-develop-ducks.jpg"><img src="img/gpu-develop-ducks.jpg" width="240"></a> | <a href="img/gpu-mask-ducks.jpg"><img src="img/gpu-mask-ducks.jpg" width="240"></a> | <a href="img/cpu-mask-ducks.jpg"><img src="img/cpu-mask-ducks.jpg" width="240"></a> |
| mask | toy | <a href="img/gpu-develop-toy.jpg"><img src="img/gpu-develop-toy.jpg" width="240"></a> | <a href="img/gpu-mask-toy.jpg"><img src="img/gpu-mask-toy.jpg" width="240"></a> | <a href="img/cpu-mask-toy.jpg"><img src="img/cpu-mask-toy.jpg" width="240"></a> |
| relight | toy | <a href="img/gpu-develop-toy.jpg"><img src="img/gpu-develop-toy.jpg" width="240"></a> | <a href="img/gpu-relight-toy.jpg"><img src="img/gpu-relight-toy.jpg" width="240"></a> | <a href="img/cpu-relight-toy.jpg"><img src="img/cpu-relight-toy.jpg" width="240"></a> |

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
