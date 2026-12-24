# RapidRAW quality results: v1.7.0

[All results](../../RESULTS.md) · [How the suite works](../../README.md)

| | |
|---|---|
| Build | official release `v1.7.0` (`03_RapidRAW_v1.7.0_ubuntu-24.04_amd64.deb`, sha256 `c6ebb6c90b137212e56646c6f415d41d92d58266486937a5d8b8f5b4873796ee`) |
| App version | 1.7.0 |
| GPU | AMD Radeon 890M Graphics (RADV GFX1150) (Vulkan, IntegratedGpu, driver: radv Mesa 25.2.8-0ubuntu0.24.04.5) |
| Container | ubuntu:24.04 `sha256:1e0a86e57d247923571b75e0aaf48a1449cf8c543d51fb3e07a4a7d7bfa79316`, mesa-vulkan-drivers 25.2.8-0ubuntu0.24.04.5 |
| Host | AMD Ryzen AI 9 HX 375 w/ Radeon 890M, Linux 7.3.0, power profile power-saver |
| Run | 2026-12-22T13:32:14Z (suite 256ac1fc) |
| Features found | aiDenoiseEnabled, aiUpscaleEnabled |
| Compared against | – |

`cpu` runs use the settings `aiGpuAcceleration: false` and `rawDecoding: cpu`; `gpu` runs use the defaults (GPU AI and automatic raw decoding). Times are wall-clock seconds of one headless export including app start, on a shared machine; the load average before and after is listed, so treat them as indicative.

## Notes

- This release has no `rawDecoding` setting and no WebGPU AI on Linux, so the `cpu` and `gpu` exports are identical: both decode the raw on the GPU and run the AI models on the CPU.
- The JPEG XL exports of every tested release can not be decoded by jxl-oxide 0.12.6 ("unexpected end of file" in the modular stream); libjxl's `djxl` 0.12 decodes them, and the numbers come from that.

## Runs

| Case | Image | Provider | Status | Time (s) | Load | Raw decoding | AI | Output |
|---|---|---|---|---:|---|---|---|---|
| develop | dsc05140 | cpu | ok | 4.6 | 15.1–14.5 | gpu | – | 6192x4128, 153.4 MB |
| develop | dsc05163 | cpu | ok | 3.0 | 26.7–24.7 | gpu | – | 6192x4128, 153.4 MB |
| develop | ducks | cpu | ok | 2.7 | 8.6–8.1 | gpu | – | 5472x3648, 119.8 MB |
| develop | town | cpu | ok | 2.7 | 13.2–13.2 | gpu | – | 4992x3328, 99.7 MB |
| develop | plants | cpu | ok | 2.1 | 9.6–9.6 | gpu | – | 3866x2908, 67.5 MB |
| develop | sunset | cpu | ok | 3.2 | 5.7–5.7 | gpu | – | 4272x2848, 73.0 MB |
| develop | toy | cpu | ok | 3.3 | 4.4–4.2 | gpu | – | 3712x5568, 124.0 MB |
| develop | dsc05140 | gpu | ok | 3.0 | 13.0–12.1 | gpu | – | 6192x4128, 153.4 MB |
| develop | dsc05163 | gpu | ok | 2.6 | 6.6–6.2 | gpu | – | 6192x4128, 153.4 MB |
| develop | ducks | gpu | ok | 3.9 | 10.2–9.7 | gpu | – | 5472x3648, 119.8 MB |
| develop | town | gpu | ok | 11.0 | 23.2–24.3 | gpu | – | 4992x3328, 99.7 MB |
| develop | plants | gpu | ok | 10.2 | 24.3–25.9 | gpu | – | 3866x2908, 67.5 MB |
| develop | sunset | gpu | ok | 8.6 | 25.9–27.9 | gpu | – | 4272x2848, 73.0 MB |
| develop | toy | gpu | ok | 8.7 | 27.9–28.1 | gpu | – | 3712x5568, 124.0 MB |
| jpeg75 | ducks | gpu | ok | 2.4 | 2.4–2.3 | gpu | – | 5472x3648, 3.0 MB |
| jpeg75 | town | gpu | ok | 2.5 | 2.3–2.3 | gpu | – | 4992x3328, 1.9 MB |
| jpeg75 | plants | gpu | ok | 1.8 | 2.3–2.1 | gpu | – | 3866x2908, 0.7 MB |
| jpeg90 | ducks | gpu | ok | 2.4 | 3.8–3.6 | gpu | – | 5472x3648, 5.7 MB |
| jpeg90 | town | gpu | ok | 2.5 | 3.6–3.6 | gpu | – | 4992x3328, 3.4 MB |
| jpeg90 | plants | gpu | ok | 2.1 | 3.6–5.8 | gpu | – | 3866x2908, 1.4 MB |
| jpeg100 | ducks | gpu | ok | 2.7 | 10.0–10.0 | gpu | – | 5472x3648, 14.5 MB |
| jpeg100 | town | gpu | ok | 2.9 | 10.0–9.5 | gpu | – | 4992x3328, 9.8 MB |
| jpeg100 | plants | gpu | ok | 2.1 | 9.5–9.5 | gpu | – | 3866x2908, 4.3 MB |
| webp90 | ducks | gpu | ok | 3.6 | 6.1–5.7 | gpu | – | 5472x3648, 5.1 MB |
| webp90 | town | gpu | ok | 3.6 | 5.7–5.4 | gpu | – | 4992x3328, 2.4 MB |
| webp90 | plants | gpu | ok | 2.3 | 5.4–5.4 | gpu | – | 3866x2908, 0.5 MB |
| jxl90 | ducks | gpu | ok | 8.5 | 3.8–3.6 | gpu | – | 5472x3648, 3.5 MB |
| jxl90 | town | gpu | ok | 7.5 | 3.6–3.5 | gpu | – | 4992x3328, 2.1 MB |
| jxl90 | plants | gpu | ok | 5.0 | 3.5–3.4 | gpu | – | 3866x2908, 0.6 MB |
| denoise | dsc05163 | cpu | ok | 136.7 | 6.4–25.8 | gpu | cpu | 6192x4128, 153.4 MB |
| denoise | dsc05163 | gpu | ok | 177.1 | 3.6–29.6 | gpu | cpu | 6192x4128, 153.4 MB |
| rapidres | plants | cpu | ok | 52.0 | 5.6–18.0 | gpu | cpu | 7732x5816, 269.8 MB |
| rapidres | plants | gpu | ok | 49.2 | 2.7–15.2 | gpu | cpu | 7732x5816, 269.8 MB |

## GPU against CPU

The outputs on the graphics card compared with the `cpu` output of the same build. PSNR and ΔE (CIEDE2000) are computed on the full image; black blocks is the share of 32 px blocks that are pure black in one output but not dark in the other. Heat maps show the largest ΔE per area (black 0, yellow 10 or more).

| Case | Image | Provider | PSNR (dB) | SSIMULACRA2 | ΔE mean | ΔE p99 | ΔE max | Black blocks | Heat map |
|---|---|---|---:|---:|---:|---:|---:|---:|---|
| develop | dsc05140 | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| develop | dsc05163 | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| develop | ducks | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| develop | town | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| develop | plants | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| develop | sunset | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| develop | toy | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| denoise | dsc05163 | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |
| rapidres | plants | gpu | identical | 100 | 0 | 0 | 0 | 0 |  |

## AI passes

New black blocks: share of 32 px blocks that are pure black in the AI output but not dark in the plain develop of the same provider.

| Case | Image | Provider | Status | Time (s) | AI | Models | New black blocks |
|---|---|---|---|---:|---|---|---:|
| denoise | dsc05163 | cpu | ok | 136.7 | cpu | nind_denoise_utnet_684.onnx | 0 |
| denoise | dsc05163 | gpu | ok | 177.1 | cpu | nind_denoise_utnet_684.onnx | 0 |
| rapidres | plants | cpu | ok | 52.0 | cpu | 2xBHI_small_span_rapidraw.onnx | 0 |
| rapidres | plants | gpu | ok | 49.2 | cpu | 2xBHI_small_span_rapidraw.onnx | 0 |

| Case | Image | Develop (gpu) | gpu | cpu |
|---|---|---|---|---|
| denoise | dsc05163 | <a href="img/gpu-develop-dsc05163.jpg"><img src="img/gpu-develop-dsc05163.jpg" width="240"></a> | <a href="img/gpu-denoise-dsc05163.jpg"><img src="img/gpu-denoise-dsc05163.jpg" width="240"></a> | <a href="img/cpu-denoise-dsc05163.jpg"><img src="img/cpu-denoise-dsc05163.jpg" width="240"></a> |
| rapidres | plants | <a href="img/gpu-develop-plants.jpg"><img src="img/gpu-develop-plants.jpg" width="240"></a> | <a href="img/gpu-rapidres-plants.jpg"><img src="img/gpu-rapidres-plants.jpg" width="240"></a> | <a href="img/cpu-rapidres-plants.jpg"><img src="img/cpu-rapidres-plants.jpg" width="240"></a> |

## Encodings

Each encoding compared with the 16-bit TIFF develop of the same build and provider.

| Image | Case | Size (KB) | Bits per pixel | PSNR (dB) | SSIMULACRA2 | ΔE mean | ΔE p99 | ΔE max | Black blocks | Note |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| ducks | jpeg75 | 2972 | 1.22 | 36.0 | 66.1 | 1.65 | 4.04 | 10.7 | 0 |  |
| town | jpeg75 | 1827 | 0.90 | 39.4 | 75.4 | 1.23 | 3.23 | 12.2 | 0 |  |
| plants | jpeg75 | 694 | 0.51 | 44.3 | 79.5 | 0.85 | 2.15 | 8.4 | 0 |  |
| ducks | jpeg90 | 5577 | 2.29 | 39.5 | 80.7 | 1.17 | 2.73 | 8.7 | 0 |  |
| town | jpeg90 | 3352 | 1.65 | 42.0 | 83.2 | 0.90 | 2.28 | 7.8 | 0 |  |
| plants | jpeg90 | 1340 | 0.98 | 46.4 | 86.3 | 0.71 | 1.68 | 5.2 | 0 |  |
| ducks | jpeg100 | 14146 | 5.81 | 49.0 | 89.7 | 0.77 | 2.00 | 4.8 | 0 |  |
| town | jpeg100 | 9539 | 4.70 | 49.3 | 88.2 | 0.65 | 1.59 | 3.8 | 0 |  |
| plants | jpeg100 | 4244 | 3.09 | 49.7 | 89.5 | 0.65 | 1.51 | 4.0 | 0 |  |
| ducks | webp90 | 4952 | 2.03 | 41.5 | 79.4 | 1.33 | 3.43 | 8.1 | 0 |  |
| town | webp90 | 2339 | 1.15 | 41.9 | 80.4 | 1.05 | 2.79 | 7.9 | 0 |  |
| plants | webp90 | 500 | 0.36 | 44.5 | 79.7 | 0.85 | 2.28 | 7.0 | 0 |  |
| ducks | jxl90 | 3435 | 1.41 | 39.3 | 75.4 | 1.22 | 3.07 | 9.3 | 0 | decoded with djxl |
| town | jxl90 | 2071 | 1.02 | 41.7 | 81.9 | 0.87 | 2.36 | 10.9 | 0 | decoded with djxl |
| plants | jxl90 | 621 | 0.45 | 46.1 | 85.4 | 0.63 | 1.65 | 6.2 | 0 | decoded with djxl |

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
