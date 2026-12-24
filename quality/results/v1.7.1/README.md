# RapidRAW quality results: v1.7.1

[All results](../../RESULTS.md) · [How the suite works](../../README.md)

| | |
|---|---|
| Build | official release `v1.7.1` (`03_RapidRAW_v1.7.1_ubuntu-24.04_amd64.deb`, sha256 `6a8684d73bbad4750c1253d2c0599478f10bf8e3c74697e4f268e6a2261151e2`) |
| App version | 1.7.1 |
| GPU | AMD Radeon 890M Graphics (RADV GFX1150) (Vulkan, IntegratedGpu, driver: radv Mesa 25.2.8-0ubuntu0.24.04.5) |
| Container | ubuntu:24.04 `sha256:1e0a86e57d247923571b75e0aaf48a1449cf8c543d51fb3e07a4a7d7bfa79316`, mesa-vulkan-drivers 25.2.8-0ubuntu0.24.04.5 |
| Host | AMD Ryzen AI 9 HX 375 w/ Radeon 890M, Linux 7.3.0, power profile power-saver |
| Run | 2026-12-22T14:28:17Z (suite 256ac1fc) |
| Features found | aiDenoiseEnabled, aiUpscaleEnabled |
| Compared against | [v1.7.0](../v1.7.0/README.md) |

`cpu` runs use the settings `aiGpuAcceleration: false` and `rawDecoding: cpu`; `gpu` runs use the defaults (GPU AI and automatic raw decoding). Times are wall-clock seconds of one headless export including app start, on a shared machine; the load average before and after is listed, so treat them as indicative.

## Notes

- The develop look changes against 1.7.0 on every image. This is the new Rec. 2020 pipeline with gamut mapping and the rewritten AgX: the largest differences are on the saturated blue lights of dsc05140 (ΔE up to 99 at the light edges, SSIMULACRA2 56), and the dark high ISO images change more than the daylight ones.
- First release with the `rawDecoding` setting. CPU and GPU raw decoding match closely on Bayer files (PSNR 99 dB or more) but differ on X-Trans (town: max ΔE 11, though 99 % of the pixels differ by less than ΔE 0.1).

## Runs

| Case | Image | Provider | Status | Time (s) | Load | Raw decoding | AI | Output |
|---|---|---|---|---:|---|---|---|---|
| develop | dsc05140 | cpu | ok | 3.5 | 4.4–4.4 | cpu | – | 6192x4128, 153.4 MB |
| develop | dsc05163 | cpu | ok | 3.3 | 4.4–5.6 | cpu | – | 6192x4128, 153.4 MB |
| develop | ducks | cpu | ok | 3.0 | 5.6–6.1 | cpu | – | 5472x3648, 119.8 MB |
| develop | town | cpu | ok | 3.2 | 6.1–6.1 | cpu | – | 4992x3328, 99.7 MB |
| develop | plants | cpu | ok | 2.3 | 6.1–6.8 | cpu | – | 3866x2908, 67.5 MB |
| develop | sunset | cpu | ok | 2.5 | 6.8–6.8 | cpu | – | 4272x2848, 73.0 MB |
| develop | toy | cpu | ok | 3.2 | 6.8–6.5 | cpu | – | 3712x5568, 124.0 MB |
| develop | dsc05140 | gpu | ok | 2.9 | 6.5–6.2 | gpu | – | 6192x4128, 153.4 MB |
| develop | dsc05163 | gpu | ok | 3.0 | 6.2–6.2 | gpu | – | 6192x4128, 153.4 MB |
| develop | ducks | gpu | ok | 2.8 | 6.2–6.0 | gpu | – | 5472x3648, 119.8 MB |
| develop | town | gpu | ok | 3.1 | 6.0–5.7 | gpu | – | 4992x3328, 99.7 MB |
| develop | plants | gpu | ok | 2.7 | 5.7–5.7 | gpu | – | 3866x2908, 67.5 MB |
| develop | sunset | gpu | ok | 2.5 | 5.7–5.7 | gpu | – | 4272x2848, 73.0 MB |
| develop | toy | gpu | ok | 2.8 | 5.7–5.4 | gpu | – | 3712x5568, 124.0 MB |
| jpeg75 | ducks | gpu | ok | 2.5 | 5.4–5.4 | gpu | – | 5472x3648, 3.0 MB |
| jpeg75 | town | gpu | ok | 2.7 | 5.4–5.2 | gpu | – | 4992x3328, 1.9 MB |
| jpeg75 | plants | gpu | ok | 2.5 | 5.2–5.2 | gpu | – | 3866x2908, 0.7 MB |
| jpeg90 | ducks | gpu | ok | 2.6 | 5.2–5.1 | gpu | – | 5472x3648, 5.7 MB |
| jpeg90 | town | gpu | ok | 3.2 | 5.1–5.0 | gpu | – | 4992x3328, 3.4 MB |
| jpeg90 | plants | gpu | ok | 2.2 | 5.0–5.0 | gpu | – | 3866x2908, 1.4 MB |
| jpeg100 | ducks | gpu | ok | 3.0 | 1.8–1.8 | gpu | – | 5472x3648, 14.5 MB |
| jpeg100 | town | gpu | ok | 2.8 | 1.8–1.8 | gpu | – | 4992x3328, 9.8 MB |
| jpeg100 | plants | gpu | ok | 2.0 | 1.8–1.7 | gpu | – | 3866x2908, 4.3 MB |
| webp90 | ducks | gpu | ok | 4.2 | 2.7–2.7 | gpu | – | 5472x3648, 5.1 MB |
| webp90 | town | gpu | ok | 3.9 | 2.7–2.6 | gpu | – | 4992x3328, 2.4 MB |
| webp90 | plants | gpu | ok | 2.7 | 2.6–2.6 | gpu | – | 3866x2908, 0.5 MB |
| jxl90 | ducks | gpu | ok | 9.2 | 2.6–2.6 | gpu | – | 5472x3648, 3.5 MB |
| jxl90 | town | gpu | ok | 8.0 | 2.6–2.5 | gpu | – | 4992x3328, 2.1 MB |
| jxl90 | plants | gpu | ok | 5.5 | 2.8–2.9 | gpu | – | 3866x2908, 0.6 MB |
| denoise | dsc05163 | cpu | ok | 195.2 | 2.9–25.5 | cpu | cpu | 6192x4128, 153.4 MB |
| denoise | dsc05163 | gpu | ok | 247.5 | 25.5–38.0 | gpu | cpu | 6192x4128, 153.4 MB |
| rapidres | plants | cpu | ok | 51.1 | 38.0–30.1 | cpu | cpu | 7732x5816, 269.8 MB |
| rapidres | plants | gpu | ok | 49.9 | 30.1–27.3 | gpu | cpu | 7732x5816, 269.8 MB |

## GPU against CPU

The outputs on the graphics card compared with the `cpu` output of the same build. PSNR and ΔE (CIEDE2000) are computed on the full image; black blocks is the share of 32 px blocks that are pure black in one output but not dark in the other. Heat maps show the largest ΔE per area (black 0, yellow 10 or more).

| Case | Image | Provider | PSNR (dB) | SSIMULACRA2 | ΔE mean | ΔE p99 | ΔE max | Black blocks | Heat map |
|---|---|---|---:|---:|---:|---:|---:|---:|---|
| develop | dsc05140 | gpu | 103.9 | – | 0.00 | 0.01 | 0.2 | 0 |  |
| develop | dsc05163 | gpu | 99.2 | 94.8 | 0.00 | 0.01 | 3.9 | 0 | <a href="img/gpu-develop-dsc05163-vs-cpu.jpg"><img src="img/gpu-develop-dsc05163-vs-cpu.jpg" width="160"></a> |
| develop | ducks | gpu | 107.3 | 96.7 | 0.00 | 0.01 | 1.1 | 0 | <a href="img/gpu-develop-ducks-vs-cpu.jpg"><img src="img/gpu-develop-ducks-vs-cpu.jpg" width="160"></a> |
| develop | town | gpu | 73.6 | 92.2 | 0.00 | 0.06 | 11.4 | 0 | <a href="img/gpu-develop-town-vs-cpu.jpg"><img src="img/gpu-develop-town-vs-cpu.jpg" width="160"></a> |
| develop | plants | gpu | 110.7 | – | 0.00 | 0.01 | 0.2 | 0 |  |
| develop | sunset | gpu | 109.5 | – | 0.00 | 0.01 | 0.5 | 0 |  |
| develop | toy | gpu | 114.0 | – | 0.00 | 0.01 | 0.1 | 0 |  |
| denoise | dsc05163 | gpu | 98.7 | – | 0.00 | 0.01 | 0.8 | 0 |  |
| rapidres | plants | gpu | 99.7 | – | 0.00 | 0.01 | 0.8 | 0 |  |

## Changes against v1.7.0

| Case | Image | Provider | PSNR (dB) | SSIMULACRA2 | ΔE mean | ΔE p99 | ΔE max | Black blocks | Heat map |
|---|---|---|---:|---:|---:|---:|---:|---:|---|
| develop | dsc05140 | cpu | 32.7 | 55.7 | 0.87 | 5.56 | 98.7 | 0 | <a href="img/cpu-develop-dsc05140-vs-baseline.jpg"><img src="img/cpu-develop-dsc05140-vs-baseline.jpg" width="160"></a> |
| develop | dsc05163 | cpu | 38.0 | 68.8 | 1.02 | 3.25 | 14.3 | 0 | <a href="img/cpu-develop-dsc05163-vs-baseline.jpg"><img src="img/cpu-develop-dsc05163-vs-baseline.jpg" width="160"></a> |
| develop | ducks | cpu | 59.2 | 93.4 | 0.28 | 0.70 | 4.9 | 0 | <a href="img/cpu-develop-ducks-vs-baseline.jpg"><img src="img/cpu-develop-ducks-vs-baseline.jpg" width="160"></a> |
| develop | town | cpu | 58.6 | 89.8 | 0.08 | 0.35 | 13.0 | 0 | <a href="img/cpu-develop-town-vs-baseline.jpg"><img src="img/cpu-develop-town-vs-baseline.jpg" width="160"></a> |
| develop | plants | cpu | 69.7 | 94.6 | 0.06 | 0.15 | 2.0 | 0 | <a href="img/cpu-develop-plants-vs-baseline.jpg"><img src="img/cpu-develop-plants-vs-baseline.jpg" width="160"></a> |
| develop | sunset | cpu | 61.6 | 93.0 | 0.10 | 0.39 | 4.2 | 0 | <a href="img/cpu-develop-sunset-vs-baseline.jpg"><img src="img/cpu-develop-sunset-vs-baseline.jpg" width="160"></a> |
| develop | toy | cpu | 45.1 | 83.6 | 0.23 | 2.57 | 19.9 | 0 | <a href="img/cpu-develop-toy-vs-baseline.jpg"><img src="img/cpu-develop-toy-vs-baseline.jpg" width="160"></a> |
| develop | dsc05140 | gpu | 32.7 | 55.7 | 0.87 | 5.56 | 98.7 | 0 | <a href="img/gpu-develop-dsc05140-vs-baseline.jpg"><img src="img/gpu-develop-dsc05140-vs-baseline.jpg" width="160"></a> |
| develop | dsc05163 | gpu | 38.0 | 68.8 | 1.02 | 3.25 | 14.3 | 0 | <a href="img/gpu-develop-dsc05163-vs-baseline.jpg"><img src="img/gpu-develop-dsc05163-vs-baseline.jpg" width="160"></a> |
| develop | ducks | gpu | 59.2 | 93.4 | 0.28 | 0.70 | 4.9 | 0 | <a href="img/gpu-develop-ducks-vs-baseline.jpg"><img src="img/gpu-develop-ducks-vs-baseline.jpg" width="160"></a> |
| develop | town | gpu | 58.7 | 90.0 | 0.08 | 0.34 | 13.0 | 0 | <a href="img/gpu-develop-town-vs-baseline.jpg"><img src="img/gpu-develop-town-vs-baseline.jpg" width="160"></a> |
| develop | plants | gpu | 69.7 | 94.6 | 0.06 | 0.15 | 2.0 | 0 | <a href="img/gpu-develop-plants-vs-baseline.jpg"><img src="img/gpu-develop-plants-vs-baseline.jpg" width="160"></a> |
| develop | sunset | gpu | 61.6 | 92.9 | 0.10 | 0.39 | 4.2 | 0 | <a href="img/gpu-develop-sunset-vs-baseline.jpg"><img src="img/gpu-develop-sunset-vs-baseline.jpg" width="160"></a> |
| develop | toy | gpu | 45.1 | 83.6 | 0.23 | 2.57 | 19.9 | 0 | <a href="img/gpu-develop-toy-vs-baseline.jpg"><img src="img/gpu-develop-toy-vs-baseline.jpg" width="160"></a> |
| jpeg75 | ducks | gpu | 45.1 | 79.1 | 0.57 | 3.14 | 10.2 | 0 |  |
| jpeg75 | town | gpu | 49.7 | 85.2 | 0.21 | 2.64 | 15.7 | 0 |  |
| jpeg75 | plants | gpu | 53.2 | 87.1 | 0.15 | 1.82 | 6.9 | 0 |  |
| jpeg90 | ducks | gpu | 45.0 | 85.3 | 0.68 | 2.71 | 8.2 | 0 |  |
| jpeg90 | town | gpu | 49.5 | 87.6 | 0.27 | 2.11 | 10.4 | 0 |  |
| jpeg90 | plants | gpu | 52.6 | 89.7 | 0.18 | 1.83 | 4.6 | 0 |  |
| jpeg100 | ducks | gpu | 49.2 | 91.0 | 0.53 | 2.54 | 5.7 | 0 |  |
| jpeg100 | town | gpu | 51.1 | 89.2 | 0.28 | 2.11 | 12.2 | 0 |  |
| jpeg100 | plants | gpu | 52.3 | 92.4 | 0.24 | 2.01 | 4.2 | 0 |  |
| webp90 | ducks | gpu | 41.6 | 75.3 | 1.15 | 3.84 | 11.6 | 0 |  |
| webp90 | town | gpu | 43.4 | 79.4 | 0.73 | 2.97 | 10.0 | 0 |  |
| webp90 | plants | gpu | 47.9 | 83.3 | 0.41 | 2.29 | 6.5 | 0 |  |
| jxl90 | ducks | gpu | 42.2 | 77.0 | 0.78 | 2.83 | 8.6 | 0 |  |
| jxl90 | town | gpu | 48.1 | 85.4 | 0.33 | 1.94 | 10.6 | 0 |  |
| jxl90 | plants | gpu | 52.7 | 88.8 | 0.28 | 1.70 | 5.8 | 0 |  |
| denoise | dsc05163 | cpu | 38.1 | 68.3 | 1.32 | 4.00 | 15.3 | 0 | <a href="img/cpu-denoise-dsc05163-vs-baseline.jpg"><img src="img/cpu-denoise-dsc05163-vs-baseline.jpg" width="160"></a> |
| denoise | dsc05163 | gpu | 38.1 | 68.3 | 1.32 | 4.00 | 15.3 | 0 | <a href="img/gpu-denoise-dsc05163-vs-baseline.jpg"><img src="img/gpu-denoise-dsc05163-vs-baseline.jpg" width="160"></a> |
| rapidres | plants | cpu | 60.5 | 92.3 | 0.19 | 0.65 | 3.2 | 0 | <a href="img/cpu-rapidres-plants-vs-baseline.jpg"><img src="img/cpu-rapidres-plants-vs-baseline.jpg" width="160"></a> |
| rapidres | plants | gpu | 60.5 | 92.3 | 0.19 | 0.65 | 3.2 | 0 | <a href="img/gpu-rapidres-plants-vs-baseline.jpg"><img src="img/gpu-rapidres-plants-vs-baseline.jpg" width="160"></a> |

## AI passes

New black blocks: share of 32 px blocks that are pure black in the AI output but not dark in the plain develop of the same provider.

| Case | Image | Provider | Status | Time (s) | AI | Models | New black blocks |
|---|---|---|---|---:|---|---|---:|
| denoise | dsc05163 | cpu | ok | 195.2 | cpu | nind_denoise_utnet_684.onnx | 0 |
| denoise | dsc05163 | gpu | ok | 247.5 | cpu | nind_denoise_utnet_684.onnx | 0 |
| rapidres | plants | cpu | ok | 51.1 | cpu | 2xBHI_small_span_rapidraw.onnx | 0 |
| rapidres | plants | gpu | ok | 49.9 | cpu | 2xBHI_small_span_rapidraw.onnx | 0 |

| Case | Image | Develop (gpu) | gpu | cpu |
|---|---|---|---|---|
| denoise | dsc05163 | <a href="img/gpu-develop-dsc05163.jpg"><img src="img/gpu-develop-dsc05163.jpg" width="240"></a> | <a href="img/gpu-denoise-dsc05163.jpg"><img src="img/gpu-denoise-dsc05163.jpg" width="240"></a> | <a href="img/cpu-denoise-dsc05163.jpg"><img src="img/cpu-denoise-dsc05163.jpg" width="240"></a> |
| rapidres | plants | <a href="img/gpu-develop-plants.jpg"><img src="img/gpu-develop-plants.jpg" width="240"></a> | <a href="img/gpu-rapidres-plants.jpg"><img src="img/gpu-rapidres-plants.jpg" width="240"></a> | <a href="img/cpu-rapidres-plants.jpg"><img src="img/cpu-rapidres-plants.jpg" width="240"></a> |

## Encodings

Each encoding compared with the 16-bit TIFF develop of the same build and provider.

| Image | Case | Size (KB) | Bits per pixel | PSNR (dB) | SSIMULACRA2 | ΔE mean | ΔE p99 | ΔE max | Black blocks | Note |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| ducks | jpeg75 | 2977 | 1.22 | 35.9 | 66.2 | 1.65 | 4.05 | 11.1 | 0 |  |
| town | jpeg75 | 1829 | 0.90 | 39.4 | 75.4 | 1.24 | 3.23 | 12.1 | 0 |  |
| plants | jpeg75 | 694 | 0.51 | 44.3 | 79.5 | 0.84 | 2.15 | 8.0 | 0 |  |
| ducks | jpeg90 | 5586 | 2.29 | 39.5 | 80.8 | 1.17 | 2.74 | 8.2 | 0 |  |
| town | jpeg90 | 3356 | 1.65 | 42.0 | 83.2 | 0.90 | 2.28 | 6.6 | 0 |  |
| plants | jpeg90 | 1342 | 0.98 | 46.4 | 86.2 | 0.71 | 1.68 | 5.2 | 0 |  |
| ducks | jpeg100 | 14181 | 5.82 | 49.0 | 89.7 | 0.77 | 2.02 | 4.6 | 0 |  |
| town | jpeg100 | 9554 | 4.71 | 49.3 | 88.2 | 0.65 | 1.59 | 3.6 | 0 |  |
| plants | jpeg100 | 4245 | 3.09 | 49.8 | 89.5 | 0.64 | 1.51 | 4.1 | 0 |  |
| ducks | webp90 | 4960 | 2.04 | 41.5 | 79.4 | 1.34 | 3.43 | 10.3 | 0 |  |
| town | webp90 | 2342 | 1.15 | 41.9 | 80.0 | 1.04 | 2.76 | 7.7 | 0 |  |
| plants | webp90 | 501 | 0.37 | 44.5 | 79.8 | 0.85 | 2.27 | 7.2 | 0 |  |
| ducks | jxl90 | 3437 | 1.41 | 39.3 | 75.4 | 1.23 | 3.10 | 9.7 | 0 | jxl-oxide could not decode it |
| town | jxl90 | 2067 | 1.02 | 41.7 | 81.9 | 0.87 | 2.37 | 10.0 | 0 | jxl-oxide could not decode it |
| plants | jxl90 | 623 | 0.45 | 46.1 | 85.4 | 0.63 | 1.65 | 6.3 | 0 | jxl-oxide could not decode it |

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
