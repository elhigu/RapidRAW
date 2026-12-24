# RapidRAW quality results: v1.7.4-perf.2

[All results](../../RESULTS.md) · [How the suite works](../../README.md)

| | |
|---|---|
| Build | package `03_RapidRAW_v1.7.4_ubuntu-24.04_amd64.deb` (sha256 `0d8d39901ebbe5a430a51746898ea3915a9f76047231bc9717de859435b9e437`) |
| App version | 1.7.4 |
| GPU | AMD Radeon 890M Graphics (RADV GFX1150) (Vulkan, IntegratedGpu, driver: radv Mesa 25.2.8-0ubuntu0.24.04.5) |
| Container | ubuntu:24.04 `sha256:2cdbdced2e493da98397988c0b9d4da21e8d4e4294a9bda51ee17d2df95e246a`, mesa-vulkan-drivers 25.2.8-0ubuntu0.24.04.5 |
| Host | AMD Ryzen AI 9 HX 375 w/ Radeon 890M, Linux 7.3.0, power profile power-saver |
| Run | 2026-12-24T15:05:51Z (suite 6e8466b2) |
| Features found | aiDenoiseEnabled, aiUpscaleEnabled, birefnet_general_lite.onnx, relightNormalMap, shakeReductionEnabled, libonnxruntime_providers_webgpu.so, aiHalfPrecision, aiMigraphx |
| Compared against | [v1.7.4](../v1.7.4/README.md) |

`cpu` runs use the settings `aiGpuAcceleration: false` and `rawDecoding: cpu`; `gpu` runs use the defaults (GPU AI and automatic raw decoding). Times are wall-clock seconds of one headless export including app start, on a shared machine; the load average before and after is listed, so treat them as indicative.

## Notes

- Second release of the [elhigu/RapidRAW](https://github.com/elhigu/RapidRAW) fork, tested from its released Ubuntu 24.04 package. It includes upstream changes up to 24 December 2026. This is the first run with masks, relighting, Half Precision and AMD MIGraphX.
- Developing raws, all encodings, RapidRes and GPU denoise give exactly the same output as 1.7.4. AI denoise on the CPU and masks differ only by rounding (max ΔE 0.4).
- Shake reduction on the GPU now uses upstream's new half precision model (`fp16_v2`). Its output is very close to the CPU's (max ΔE 1.8) and has no black blocks.
- Relighting looks different from 1.7.4 (max ΔE 33). This is expected: upstream replaced the MoGe model with Depth Anything 3 after 1.7.4, and the fork runs it at 518 px instead of 756 px. This comparison can't tell the two changes apart.
- With AMD MIGraphX, AI denoise takes 22 s instead of 77 s on WebGPU, RapidRes 14 s instead of 24 s and shake reduction 68 s instead of 148 s. The one-time model compilation isn't included. Half Precision denoise takes 56 s. The largest difference from the CPU output is ΔE 0.9 for denoise, 0.8 for RapidRes and 1.8 for shake reduction.
- The times were measured on a shared machine, and some runs started while the load was still high from the previous one. Treat small differences as noise.

## Runs

| Case | Image | Provider | Status | Time (s) | Load | Raw decoding | AI | Output |
|---|---|---|---|---:|---|---|---|---|
| develop | dsc05140 | cpu | ok | 5.5 | 2.3–3.5 | cpu | – | 6192x4128, 153.4 MB |
| develop | dsc05163 | cpu | ok | 5.4 | 3.5–3.4 | cpu | – | 6192x4128, 153.4 MB |
| develop | ducks | cpu | ok | 5.0 | 3.2–3.1 | cpu | – | 5472x3648, 119.8 MB |
| develop | town | cpu | ok | 5.1 | 3.1–3.0 | cpu | – | 4992x3328, 99.7 MB |
| develop | plants | cpu | ok | 4.2 | 3.0–3.0 | cpu | – | 3866x2908, 67.5 MB |
| develop | sunset | cpu | ok | 4.5 | 3.0–3.0 | cpu | – | 4272x2848, 73.0 MB |
| develop | toy | cpu | ok | 5.3 | 3.0–2.8 | cpu | – | 3712x5568, 124.0 MB |
| develop | dsc05140 | gpu | ok | 5.4 | 2.8–2.7 | gpu | – | 6192x4128, 153.4 MB |
| develop | dsc05163 | gpu | ok | 5.5 | 2.7–2.5 | gpu | – | 6192x4128, 153.4 MB |
| develop | ducks | gpu | ok | 5.0 | 2.5–4.3 | gpu | – | 5472x3648, 119.8 MB |
| develop | town | gpu | ok | 5.3 | 4.3–4.1 | gpu | – | 4992x3328, 99.7 MB |
| develop | plants | gpu | ok | 4.6 | 4.1–3.9 | gpu | – | 3866x2908, 67.5 MB |
| develop | sunset | gpu | ok | 4.9 | 3.9–3.7 | gpu | – | 4272x2848, 73.0 MB |
| develop | toy | gpu | ok | 5.3 | 3.7–3.6 | gpu | – | 3712x5568, 124.0 MB |
| jpeg75 | ducks | gpu | ok | 4.4 | 3.6–3.4 | gpu | – | 5472x3648, 3.0 MB |
| jpeg75 | town | gpu | ok | 4.4 | 3.4–3.3 | gpu | – | 4992x3328, 2.1 MB |
| jpeg75 | plants | gpu | ok | 3.8 | 3.3–3.2 | gpu | – | 3866x2908, 0.8 MB |
| jpeg90 | ducks | gpu | ok | 4.5 | 3.2–3.0 | gpu | – | 5472x3648, 5.6 MB |
| jpeg90 | town | gpu | ok | 4.5 | 3.0–2.9 | gpu | – | 4992x3328, 3.8 MB |
| jpeg90 | plants | gpu | ok | 3.7 | 2.9–2.7 | gpu | – | 3866x2908, 1.5 MB |
| jpeg100 | ducks | gpu | ok | 4.8 | 2.7–4.6 | gpu | – | 5472x3648, 14.3 MB |
| jpeg100 | town | gpu | ok | 4.8 | 4.6–4.3 | gpu | – | 4992x3328, 10.8 MB |
| jpeg100 | plants | gpu | ok | 3.8 | 4.3–4.1 | gpu | – | 3866x2908, 4.6 MB |
| webp90 | ducks | gpu | ok | 7.4 | 4.1–3.8 | gpu | – | 5472x3648, 4.7 MB |
| webp90 | town | gpu | ok | 6.9 | 3.6–3.4 | gpu | – | 4992x3328, 2.9 MB |
| webp90 | plants | gpu | ok | 4.8 | 3.4–3.2 | gpu | – | 3866x2908, 0.7 MB |
| jxl90 | ducks | gpu | ok | 17.4 | 3.2–2.8 | gpu | – | 5472x3648, 3.5 MB |
| jxl90 | town | gpu | ok | 14.8 | 2.8–2.4 | gpu | – | 4992x3328, 2.4 MB |
| jxl90 | plants | gpu | ok | 9.8 | 2.4–2.2 | gpu | – | 3866x2908, 0.7 MB |
| denoise | dsc05163 | cpu | ok | 150.4 | 2.2–24.7 | cpu | cpu | 6192x4128, 153.4 MB |
| denoise | dsc05163 | gpu | ok | 76.6 | 2.7–1.3 | gpu | webgpu | 6192x4128, 153.4 MB |
| denoise | dsc05163 | half | ok | 56.3 | 24.7–10.2 | gpu | webgpu | 6192x4128, 153.4 MB |
| denoise | dsc05163 | migraphx | ok | 22.2 | 3.3–2.8 | gpu | migraphx | 6192x4128, 153.4 MB |
| rapidres | plants | cpu | ok | 46.3 | 2.8–13.4 | cpu | cpu | 7732x5816, 269.8 MB |
| rapidres | plants | gpu | ok | 23.9 | 13.4–9.8 | gpu | webgpu | 7732x5816, 269.8 MB |
| rapidres | plants | migraphx | ok | 13.7 | 5.9–6.4 | gpu | migraphx | 7732x5816, 269.8 MB |
| shake | dsc05140 | cpu | ok | 710.7 | 6.4–37.6 | cpu | cpu | 6192x4128, 153.4 MB |
| shake | dsc05140 | gpu | ok | 147.9 | 37.6–12.2 | gpu | webgpu | 6192x4128, 153.4 MB |
| shake | dsc05140 | half | ok | 135.4 | 11.5–7.1 | gpu | webgpu | 6192x4128, 153.4 MB |
| shake | dsc05140 | migraphx | ok | 68.1 | 10.8–14.7 | gpu | migraphx | 6192x4128, 153.4 MB |
| mask | ducks | cpu | ok | 17.1 | 14.7–14.6 | cpu | cpu | 5472x3648, 119.8 MB |
| mask | toy | cpu | ok | 17.6 | 14.6–14.8 | cpu | cpu | 3712x5568, 124.0 MB |
| mask | ducks | gpu | ok | 13.6 | 1.3–1.3 | gpu | webgpu | 5472x3648, 119.8 MB |
| mask | toy | gpu | ok | 11.4 | 1.3–2.8 | gpu | webgpu | 3712x5568, 124.0 MB |
| relight | toy | cpu | ok | 49.8 | 14.8–12.5 | cpu | cpu | 3712x5568, 124.0 MB |
| relight | toy | gpu | ok | 9.2 | 12.5–11.7 | gpu | webgpu | 3712x5568, 124.0 MB |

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
| denoise | dsc05163 | half | 70.1 | – | 0.03 | 0.19 | 0.9 | 0 |  |
| denoise | dsc05163 | migraphx | 71.9 | – | 0.02 | 0.17 | 0.9 | 0 |  |
| rapidres | plants | gpu | 96.0 | – | 0.00 | 0.01 | 0.8 | 0 |  |
| rapidres | plants | migraphx | 98.4 | – | 0.00 | 0.01 | 0.8 | 0 |  |
| shake | dsc05140 | gpu | 74.9 | 92.2 | 0.01 | 0.13 | 1.8 | 0 | <a href="img/gpu-shake-dsc05140-vs-cpu.jpg"><img src="img/gpu-shake-dsc05140-vs-cpu.jpg" width="160"></a> |
| shake | dsc05140 | half | 74.9 | 92.2 | 0.01 | 0.13 | 1.8 | 0 | <a href="img/half-shake-dsc05140-vs-cpu.jpg"><img src="img/half-shake-dsc05140-vs-cpu.jpg" width="160"></a> |
| shake | dsc05140 | migraphx | 76.0 | 92.2 | 0.01 | 0.11 | 1.8 | 0 | <a href="img/migraphx-shake-dsc05140-vs-cpu.jpg"><img src="img/migraphx-shake-dsc05140-vs-cpu.jpg" width="160"></a> |
| mask | ducks | gpu | 95.3 | 95.0 | 0.00 | 0.01 | 1.1 | 0 | <a href="img/gpu-mask-ducks-vs-cpu.jpg"><img src="img/gpu-mask-ducks-vs-cpu.jpg" width="160"></a> |
| mask | toy | gpu | 97.1 | – | 0.00 | 0.01 | 0.2 | 0 |  |
| relight | toy | gpu | 68.7 | 91.8 | 0.01 | 0.10 | 5.0 | 0 | <a href="img/gpu-relight-toy-vs-cpu.jpg"><img src="img/gpu-relight-toy-vs-cpu.jpg" width="160"></a> |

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
| shake | dsc05140 | gpu | 74.9 | 92.2 | 0.01 | 0.13 | 1.8 | 0 | <a href="img/gpu-shake-dsc05140-vs-baseline.jpg"><img src="img/gpu-shake-dsc05140-vs-baseline.jpg" width="160"></a> |
| mask | ducks | cpu | 102.7 | – | 0.00 | 0.01 | 0.2 | 0 |  |
| mask | toy | cpu | 105.6 | – | 0.00 | 0.01 | 0.2 | 0 |  |
| mask | ducks | gpu | 102.9 | – | 0.00 | 0.01 | 0.2 | 0 |  |
| mask | toy | gpu | 101.9 | – | 0.00 | 0.01 | 0.2 | 0 |  |
| relight | toy | cpu | 26.0 | 7.6 | 1.86 | 22.15 | 32.9 | 0 | <a href="img/cpu-relight-toy-vs-baseline.jpg"><img src="img/cpu-relight-toy-vs-baseline.jpg" width="160"></a> |
| relight | toy | gpu | 26.0 | 7.7 | 1.86 | 22.16 | 33.0 | 0 | <a href="img/gpu-relight-toy-vs-baseline.jpg"><img src="img/gpu-relight-toy-vs-baseline.jpg" width="160"></a> |

## AI passes

New black blocks: share of 32 px blocks that are pure black in the AI output but not dark in the plain develop of the same provider.

| Case | Image | Provider | Status | Time (s) | AI | Models | New black blocks |
|---|---|---|---|---:|---|---|---:|
| denoise | dsc05163 | cpu | ok | 150.4 | cpu | nind_denoise_utnet_684.onnx | 0 |
| denoise | dsc05163 | gpu | ok | 76.6 | webgpu | nind_denoise_utnet_684.onnx | 0 |
| denoise | dsc05163 | half | ok | 56.3 | webgpu | nind_denoise_utnet_684.onnx | 0 |
| denoise | dsc05163 | migraphx | ok | 22.2 | migraphx | nind_denoise_utnet_684.onnx | 0 |
| rapidres | plants | cpu | ok | 46.3 | cpu | 2xBHI_small_span_rapidraw.onnx, 2xBHI_small_span_rapidraw_v4.onnx | 0 |
| rapidres | plants | gpu | ok | 23.9 | webgpu | 2xBHI_small_span_rapidraw.onnx, 2xBHI_small_span_rapidraw_v4.onnx | 0 |
| rapidres | plants | migraphx | ok | 13.7 | migraphx | 2xBHI_small_span_rapidraw.onnx, 2xBHI_small_span_rapidraw_v4.onnx | 0 |
| shake | dsc05140 | cpu | ok | 710.7 | cpu | fftformer_realblur_j_rapidraw.onnx | 0 |
| shake | dsc05140 | gpu | ok | 147.9 | webgpu | fftformer_realblur_j_rapidraw_fp16_v2.onnx, fftformer_realblur_j_rapidraw.onnx | 0 |
| shake | dsc05140 | half | ok | 135.4 | webgpu | fftformer_realblur_j_rapidraw_fp16_v2.onnx, fftformer_realblur_j_rapidraw.onnx | 0 |
| shake | dsc05140 | migraphx | ok | 68.1 | migraphx | fftformer_realblur_j_rapidraw_fp16_v2.onnx, fftformer_realblur_j_rapidraw.onnx | 0 |
| mask | ducks | cpu | ok | 17.1 | cpu | birefnet_general_lite.onnx | 0 |
| mask | toy | cpu | ok | 17.6 | cpu | birefnet_general_lite.onnx | 0 |
| mask | ducks | gpu | ok | 13.6 | webgpu | birefnet_general_lite.onnx | 0 |
| mask | toy | gpu | ok | 11.4 | webgpu | birefnet_general_lite.onnx | 0 |
| relight | toy | cpu | ok | 49.8 | cpu | depth_anything_3_mono_large_q8.onnx, moge-2-vits-normal-onnx.onnx | 0 |
| relight | toy | gpu | ok | 9.2 | webgpu | depth_anything_3_mono_large_q8.onnx, moge-2-vits-normal-onnx.onnx | 0 |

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
