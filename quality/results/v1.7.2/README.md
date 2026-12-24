# RapidRAW quality results: v1.7.2

[All results](../../RESULTS.md) · [How the suite works](../../README.md)

| | |
|---|---|
| Build | official release `v1.7.2` (`03_RapidRAW_v1.7.2_ubuntu-24.04_amd64.deb`, sha256 `099f3b275f7431c15a878407c46a2d001c49ca0694819e8faa095866bd018e92`) |
| App version | 1.7.2 |
| GPU | AMD Radeon 890M Graphics (RADV GFX1150) (Vulkan, IntegratedGpu, driver: radv Mesa 25.2.8-0ubuntu0.24.04.5) |
| Container | ubuntu:24.04 `sha256:1e0a86e57d247923571b75e0aaf48a1449cf8c543d51fb3e07a4a7d7bfa79316`, mesa-vulkan-drivers 25.2.8-0ubuntu0.24.04.5 |
| Host | AMD Ryzen AI 9 HX 375 w/ Radeon 890M, Linux 7.3.0, power profile power-saver |
| Run | 2026-12-22T11:35:52Z (suite 47a0b54e) |
| Features found | aiDenoiseEnabled, aiUpscaleEnabled, libonnxruntime_providers_webgpu.so |
| Compared against | [v1.7.1](../v1.7.1/README.md) |

`cpu` runs use the settings `aiGpuAcceleration: false` and `rawDecoding: cpu`; `gpu` runs use the defaults (GPU AI and automatic raw decoding). Times are wall-clock seconds of one headless export including app start, on a shared machine; the load average before and after is listed, so treat them as indicative.

## Notes

- First release with WebGPU AI on Linux. GPU and CPU AI outputs match (max ΔE 2.1 for denoise, 0.8 for RapidRes). RapidRes is 2.4 times faster on the GPU (21 s against 51 s), but AI denoise of the 25 MP image is slower on this integrated GPU than on the CPU (421 s against 254 s, under load).
- The Pixel 7 Pro DNG (plants) changes more than the other images (mean ΔE 2.2): DNG files now get the corrections stored in them, such as lens shading.

## Runs

| Case | Image | Provider | Status | Time (s) | Load | Raw decoding | AI | Output |
|---|---|---|---|---:|---|---|---|---|
| develop | dsc05140 | cpu | ok | 5.5 | 13.8–12.9 | cpu | – | 6192x4128, 153.4 MB |
| develop | dsc05163 | cpu | ok | 5.9 | 14.5–15.6 | cpu | – | 6192x4128, 153.4 MB |
| develop | ducks | cpu | ok | 8.5 | 19.0–20.3 | cpu | – | 5472x3648, 119.8 MB |
| develop | town | cpu | ok | 5.3 | 33.2–30.8 | cpu | – | 4992x3328, 99.7 MB |
| develop | plants | cpu | ok | 4.1 | 30.8–28.5 | cpu | – | 3866x2908, 67.5 MB |
| develop | sunset | cpu | ok | 4.5 | 28.5–26.6 | cpu | – | 4272x2848, 73.0 MB |
| develop | toy | cpu | ok | 6.2 | 26.6–26.2 | cpu | – | 3712x5568, 124.0 MB |
| develop | dsc05140 | gpu | ok | 6.1 | 26.6–24.8 | gpu | – | 6192x4128, 153.4 MB |
| develop | dsc05163 | gpu | ok | 5.4 | 24.8–23.2 | gpu | – | 6192x4128, 153.4 MB |
| develop | ducks | gpu | ok | 4.6 | 23.2–21.7 | gpu | – | 5472x3648, 119.8 MB |
| develop | town | gpu | ok | 5.0 | 21.7–20.5 | gpu | – | 4992x3328, 99.7 MB |
| develop | plants | gpu | ok | 4.5 | 20.2–19.6 | gpu | – | 3866x2908, 67.5 MB |
| develop | sunset | gpu | ok | 5.1 | 17.6–16.6 | gpu | – | 4272x2848, 73.0 MB |
| develop | toy | gpu | ok | 5.1 | 12.6–11.9 | gpu | – | 3712x5568, 124.0 MB |
| jpeg75 | ducks | gpu | ok | 4.2 | 10.8–10.2 | gpu | – | 5472x3648, 3.0 MB |
| jpeg75 | town | gpu | ok | 4.5 | 9.1–8.7 | gpu | – | 4992x3328, 2.1 MB |
| jpeg75 | plants | gpu | ok | 3.5 | 8.7–8.2 | gpu | – | 3866x2908, 0.8 MB |
| jpeg90 | ducks | gpu | ok | 4.4 | 8.2–8.0 | gpu | – | 5472x3648, 5.6 MB |
| jpeg90 | town | gpu | ok | 7.2 | 8.0–9.3 | gpu | – | 4992x3328, 3.8 MB |
| jpeg90 | plants | gpu | ok | 12.1 | 45.2–43.5 | gpu | – | 3866x2908, 1.5 MB |
| jpeg100 | ducks | gpu | ok | 13.7 | 39.8–39.7 | gpu | – | 5472x3648, 14.3 MB |
| jpeg100 | town | gpu | ok | 4.9 | 36.0–33.4 | gpu | – | 4992x3328, 10.8 MB |
| jpeg100 | plants | gpu | ok | 3.6 | 30.1–27.9 | gpu | – | 3866x2908, 4.6 MB |
| webp90 | ducks | gpu | ok | 9.5 | 23.4–22.1 | gpu | – | 5472x3648, 4.7 MB |
| webp90 | town | gpu | ok | 7.1 | 21.8–20.8 | gpu | – | 4992x3328, 2.9 MB |
| webp90 | plants | gpu | ok | 4.4 | 20.8–19.5 | gpu | – | 3866x2908, 0.7 MB |
| jxl90 | ducks | gpu | ok | 17.4 | 19.5–16.4 | gpu | – | 5472x3648, 3.5 MB |
| jxl90 | town | gpu | ok | 15.1 | 15.4–13.0 | gpu | – | 4992x3328, 2.4 MB |
| jxl90 | plants | gpu | ok | 9.9 | 13.0–11.8 | gpu | – | 3866x2908, 0.7 MB |
| denoise | dsc05163 | cpu | ok | 253.7 | 11.8–31.3 | cpu | cpu | 6192x4128, 153.4 MB |
| denoise | dsc05163 | gpu | ok | 420.8 | 11.3–4.5 | gpu | webgpu | 6192x4128, 153.4 MB |
| rapidres | plants | cpu | ok | 50.8 | 14.5–23.4 | cpu | cpu | 7732x5816, 269.8 MB |
| rapidres | plants | gpu | ok | 21.0 | 23.0–16.8 | gpu | webgpu | 7732x5816, 269.8 MB |

## GPU against CPU

The outputs on the graphics card compared with the `cpu` output of the same build. PSNR and ΔE (CIEDE2000) are computed on the full image; black blocks is the share of 32 px blocks that are pure black in one output but not dark in the other. Heat maps show the largest ΔE per area (black 0, yellow 10 or more).

| Case | Image | Provider | PSNR (dB) | SSIMULACRA2 | ΔE mean | ΔE p99 | ΔE max | Black blocks | Heat map |
|---|---|---|---:|---:|---:|---:|---:|---:|---|
| develop | dsc05140 | gpu | 105.9 | – | 0.00 | 0.01 | 0.3 | 0 |  |
| develop | dsc05163 | gpu | 101.8 | 94.7 | 0.00 | 0.01 | 2.9 | 0 | <a href="img/gpu-develop-dsc05163-vs-cpu.jpg"><img src="img/gpu-develop-dsc05163-vs-cpu.jpg" width="160"></a> |
| develop | ducks | gpu | 107.7 | 96.7 | 0.00 | 0.01 | 1.1 | 0 | <a href="img/gpu-develop-ducks-vs-cpu.jpg"><img src="img/gpu-develop-ducks-vs-cpu.jpg" width="160"></a> |
| develop | town | gpu | 70.7 | 92.0 | 0.00 | 0.07 | 13.2 | 0 | <a href="img/gpu-develop-town-vs-cpu.jpg"><img src="img/gpu-develop-town-vs-cpu.jpg" width="160"></a> |
| develop | plants | gpu | 110.3 | – | 0.00 | 0.01 | 0.1 | 0 |  |
| develop | sunset | gpu | 110.9 | – | 0.00 | 0.01 | 0.4 | 0 |  |
| develop | toy | gpu | 114.7 | – | 0.00 | 0.01 | 0.1 | 0 |  |
| denoise | dsc05163 | gpu | 95.6 | 93.5 | 0.00 | 0.01 | 2.1 | 0 | <a href="img/gpu-denoise-dsc05163-vs-cpu.jpg"><img src="img/gpu-denoise-dsc05163-vs-cpu.jpg" width="160"></a> |
| rapidres | plants | gpu | 95.7 | – | 0.00 | 0.01 | 0.8 | 0 |  |

## Changes against v1.7.1

| Case | Image | Provider | PSNR (dB) | SSIMULACRA2 | ΔE mean | ΔE p99 | ΔE max | Black blocks | Heat map |
|---|---|---|---:|---:|---:|---:|---:|---:|---|
| develop | dsc05140 | cpu | 45.8 | 86.5 | 0.31 | 1.74 | 15.5 | 0 | <a href="img/cpu-develop-dsc05140-vs-baseline.jpg"><img src="img/cpu-develop-dsc05140-vs-baseline.jpg" width="160"></a> |
| develop | dsc05163 | cpu | 41.6 | 80.5 | 0.53 | 2.61 | 16.9 | 0 | <a href="img/cpu-develop-dsc05163-vs-baseline.jpg"><img src="img/cpu-develop-dsc05163-vs-baseline.jpg" width="160"></a> |
| develop | ducks | cpu | 49.7 | 90.8 | 0.17 | 0.95 | 9.9 | 0 | <a href="img/cpu-develop-ducks-vs-baseline.jpg"><img src="img/cpu-develop-ducks-vs-baseline.jpg" width="160"></a> |
| develop | town | cpu | 41.5 | 83.5 | 0.38 | 3.17 | 19.2 | 0 | <a href="img/cpu-develop-town-vs-baseline.jpg"><img src="img/cpu-develop-town-vs-baseline.jpg" width="160"></a> |
| develop | plants | cpu | 30.7 | 73.6 | 2.18 | 7.60 | 17.6 | 0 | <a href="img/cpu-develop-plants-vs-baseline.jpg"><img src="img/cpu-develop-plants-vs-baseline.jpg" width="160"></a> |
| develop | sunset | cpu | 51.6 | 90.1 | 0.13 | 0.90 | 8.9 | 0 | <a href="img/cpu-develop-sunset-vs-baseline.jpg"><img src="img/cpu-develop-sunset-vs-baseline.jpg" width="160"></a> |
| develop | toy | cpu | 50.2 | 89.2 | 0.14 | 0.97 | 9.7 | 0 | <a href="img/cpu-develop-toy-vs-baseline.jpg"><img src="img/cpu-develop-toy-vs-baseline.jpg" width="160"></a> |
| develop | dsc05140 | gpu | 45.8 | 86.4 | 0.31 | 1.74 | 15.5 | 0 | <a href="img/gpu-develop-dsc05140-vs-baseline.jpg"><img src="img/gpu-develop-dsc05140-vs-baseline.jpg" width="160"></a> |
| develop | dsc05163 | gpu | 41.6 | 80.5 | 0.53 | 2.61 | 16.9 | 0 | <a href="img/gpu-develop-dsc05163-vs-baseline.jpg"><img src="img/gpu-develop-dsc05163-vs-baseline.jpg" width="160"></a> |
| develop | ducks | gpu | 49.7 | 90.8 | 0.17 | 0.95 | 9.9 | 0 | <a href="img/gpu-develop-ducks-vs-baseline.jpg"><img src="img/gpu-develop-ducks-vs-baseline.jpg" width="160"></a> |
| develop | town | gpu | 41.5 | 83.4 | 0.38 | 3.17 | 19.2 | 0 | <a href="img/gpu-develop-town-vs-baseline.jpg"><img src="img/gpu-develop-town-vs-baseline.jpg" width="160"></a> |
| develop | plants | gpu | 30.7 | 73.6 | 2.18 | 7.60 | 17.6 | 0 | <a href="img/gpu-develop-plants-vs-baseline.jpg"><img src="img/gpu-develop-plants-vs-baseline.jpg" width="160"></a> |
| develop | sunset | gpu | 51.6 | 90.2 | 0.13 | 0.90 | 8.9 | 0 | <a href="img/gpu-develop-sunset-vs-baseline.jpg"><img src="img/gpu-develop-sunset-vs-baseline.jpg" width="160"></a> |
| develop | toy | gpu | 50.2 | 89.2 | 0.14 | 0.97 | 9.7 | 0 | <a href="img/gpu-develop-toy-vs-baseline.jpg"><img src="img/gpu-develop-toy-vs-baseline.jpg" width="160"></a> |
| jpeg75 | ducks | gpu | 40.8 | 69.6 | 0.65 | 3.15 | 18.1 | 0 |  |
| jpeg75 | town | gpu | 37.7 | 70.8 | 0.73 | 4.65 | 25.4 | 0 |  |
| jpeg75 | plants | gpu | 30.5 | 63.8 | 2.35 | 7.77 | 18.7 | 0 |  |
| jpeg90 | ducks | gpu | 41.5 | 81.0 | 0.73 | 2.66 | 14.3 | 0 |  |
| jpeg90 | town | gpu | 38.1 | 76.6 | 0.80 | 4.13 | 23.5 | 0 |  |
| jpeg90 | plants | gpu | 30.5 | 68.8 | 2.37 | 7.69 | 15.6 | 0 |  |
| jpeg100 | ducks | gpu | 46.8 | 88.9 | 0.52 | 2.45 | 9.9 | 0 |  |
| jpeg100 | town | gpu | 41.0 | 82.5 | 0.64 | 3.35 | 19.4 | 0 |  |
| jpeg100 | plants | gpu | 30.6 | 71.3 | 2.38 | 7.64 | 17.3 | 0 |  |
| webp90 | ducks | gpu | 40.0 | 71.6 | 1.32 | 3.98 | 11.1 | 0 |  |
| webp90 | town | gpu | 38.2 | 73.2 | 1.06 | 4.19 | 21.2 | 0 |  |
| webp90 | plants | gpu | 30.5 | 63.8 | 2.41 | 7.79 | 17.3 | 0 |  |
| jxl90 | ducks | gpu | 39.8 | 71.1 | 0.97 | 3.10 | 12.4 | 0 |  |
| jxl90 | town | gpu | 38.4 | 74.3 | 0.89 | 3.97 | 22.2 | 0 |  |
| jxl90 | plants | gpu | 30.5 | 68.8 | 2.35 | 7.69 | 16.6 | 0 |  |
| denoise | dsc05163 | cpu | 35.2 | 49.2 | 1.20 | 5.23 | 17.0 | 0 | <a href="img/cpu-denoise-dsc05163-vs-baseline.jpg"><img src="img/cpu-denoise-dsc05163-vs-baseline.jpg" width="160"></a> |
| denoise | dsc05163 | gpu | 35.2 | 49.2 | 1.20 | 5.23 | 17.0 | 0 | <a href="img/gpu-denoise-dsc05163-vs-baseline.jpg"><img src="img/gpu-denoise-dsc05163-vs-baseline.jpg" width="160"></a> |
| rapidres | plants | cpu | 30.6 | 76.9 | 2.21 | 7.58 | 11.9 | 0 | <a href="img/cpu-rapidres-plants-vs-baseline.jpg"><img src="img/cpu-rapidres-plants-vs-baseline.jpg" width="160"></a> |
| rapidres | plants | gpu | 30.6 | 76.9 | 2.21 | 7.58 | 11.9 | 0 | <a href="img/gpu-rapidres-plants-vs-baseline.jpg"><img src="img/gpu-rapidres-plants-vs-baseline.jpg" width="160"></a> |

## AI passes

New black blocks: share of 32 px blocks that are pure black in the AI output but not dark in the plain develop of the same provider.

| Case | Image | Provider | Status | Time (s) | AI | Models | New black blocks |
|---|---|---|---|---:|---|---|---:|
| denoise | dsc05163 | cpu | ok | 253.7 | cpu | nind_denoise_utnet_684.onnx | 0 |
| denoise | dsc05163 | gpu | ok | 420.8 | webgpu | nind_denoise_utnet_684.onnx | 0 |
| rapidres | plants | cpu | ok | 50.8 | cpu | 2xBHI_small_span_rapidraw.onnx | 0 |
| rapidres | plants | gpu | ok | 21.0 | webgpu | 2xBHI_small_span_rapidraw.onnx | 0 |

| Case | Image | Develop (gpu) | gpu | cpu |
|---|---|---|---|---|
| denoise | dsc05163 | <a href="img/gpu-develop-dsc05163.jpg"><img src="img/gpu-develop-dsc05163.jpg" width="240"></a> | <a href="img/gpu-denoise-dsc05163.jpg"><img src="img/gpu-denoise-dsc05163.jpg" width="240"></a> | <a href="img/cpu-denoise-dsc05163.jpg"><img src="img/cpu-denoise-dsc05163.jpg" width="240"></a> |
| rapidres | plants | <a href="img/gpu-develop-plants.jpg"><img src="img/gpu-develop-plants.jpg" width="240"></a> | <a href="img/gpu-rapidres-plants.jpg"><img src="img/gpu-rapidres-plants.jpg" width="240"></a> | <a href="img/cpu-rapidres-plants.jpg"><img src="img/cpu-rapidres-plants.jpg" width="240"></a> |

## Encodings

Each encoding compared with the 16-bit TIFF develop of the same build and provider.

| Image | Case | Size (KB) | Bits per pixel | PSNR (dB) | SSIMULACRA2 | ΔE mean | ΔE p99 | ΔE max | Black blocks | Note |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| ducks | jpeg75 | 2921 | 1.20 | 36.0 | 66.1 | 1.64 | 4.11 | 13.6 | 0 |  |
| town | jpeg75 | 2010 | 0.99 | 37.4 | 72.6 | 1.37 | 4.03 | 14.7 | 0 |  |
| plants | jpeg75 | 765 | 0.56 | 43.1 | 78.4 | 0.85 | 2.36 | 8.4 | 0 |  |
| ducks | jpeg90 | 5495 | 2.25 | 39.6 | 80.7 | 1.16 | 2.74 | 9.2 | 0 |  |
| town | jpeg90 | 3757 | 1.85 | 40.7 | 82.1 | 0.97 | 2.60 | 7.2 | 0 |  |
| plants | jpeg90 | 1468 | 1.07 | 45.5 | 85.8 | 0.69 | 1.75 | 5.3 | 0 |  |
| ducks | jpeg100 | 14008 | 5.75 | 49.0 | 89.7 | 0.77 | 2.02 | 4.5 | 0 |  |
| town | jpeg100 | 10546 | 5.20 | 49.1 | 88.3 | 0.67 | 1.68 | 3.9 | 0 |  |
| plants | jpeg100 | 4454 | 3.25 | 49.8 | 89.5 | 0.60 | 1.46 | 4.4 | 0 |  |
| ducks | webp90 | 4614 | 1.89 | 41.2 | 77.9 | 1.39 | 3.56 | 9.4 | 0 |  |
| town | webp90 | 2880 | 1.42 | 41.8 | 80.5 | 1.07 | 2.87 | 8.1 | 0 |  |
| plants | webp90 | 637 | 0.46 | 44.0 | 79.6 | 0.83 | 2.34 | 7.2 | 0 |  |
| ducks | jxl90 | 3455 | 1.42 | 39.6 | 75.8 | 1.22 | 3.13 | 10.8 | 0 | decoded with djxl |
| town | jxl90 | 2365 | 1.17 | 40.7 | 80.6 | 0.93 | 2.73 | 10.1 | 0 | decoded with djxl |
| plants | jxl90 | 731 | 0.53 | 45.1 | 84.7 | 0.65 | 1.83 | 7.2 | 0 | decoded with djxl |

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
