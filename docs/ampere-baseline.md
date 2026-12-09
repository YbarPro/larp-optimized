# Ampere baseline and A/B protocol

Pinned baseline: `00af3db58c7dd218888584cac1f94c7232286f49` (Windows v1.2.4).
Target: NVIDIA Ampere, 24 GiB VRAM, 32 GiB host RAM, 1440p.
Scope: open-source compatibility layer and trusted test workloads only.
No proprietary assets, downloaded executables, security exclusions, or protection changes.

## Reproducible build

Use the repository-pinned Rust toolchain (`rust-toolchain.toml`) and MSVC C++ build tools.
From the root:

    cargo test --workspace --locked
    cargo build --release --locked -p larp

For targeted profiling the existing `diag` and `tracy` profiles can be used
with their corresponding features. Do not compare a diagnostic build against
a release build as a performance A/B.

## Measurement

1. Keep the driver, executable, workload, resolution, settings and scene fixed.
   Warm up the workload and shader cache; disable frame generation for native FPS.
2. Run three 300-second captures per variant, alternating A/B when feasible.
3. Collect GPU telemetry independently while the trusted workload is active:

       .\tools\measure\Collect-GpuSamples.ps1 -OutputPath .\baseline-01.csv

   The CSV is whole-device telemetry, not per-process FPS; other GPU workloads
   must be kept consistent. Use a frame-time capture separately (e.g. PresentMon).
4. Use the existing tools/frame-report/frame_report.py for compatible timestamped
   logs, and tools/measure/analyze.py for compatible measurement bundles.
   Do not derive a full-run percentile from aggregated window percentiles.
5. Record native FPS, frame-time p95/p99, GPU power, GPU clocks, RAM and VRAM
   pressure, plus GPU hotspot and memory-junction temperature where available.
   Do not upload unredacted logs or personal paths to the public repository.

## First experiments (not validated)

| Test | Single change from control | Rationale |
| --- | --- | --- |
| A | none | reference |
| B | LARP_PIPELINE_WAIT_MS=4 | trade CPU waiting for fewer missing-pipeline hitches |
| C | LARP_DESCRIPTOR_STRIPES=1 | test descriptor lock contention |
| D | LARP_CVV on versus off | test CPU-visible VRAM where the backend supports it |

These switches are documented in docs/environment-variables.md. The stock
launcher clears inherited LARP_* values; verify actual startup settings before
interpreting measurements. Do not change multiple switches in one comparison.
Do not override preload worker count without measuring host memory: explicit
counts bypass the automatic RAM cap (12 workers at 32 GiB in this build).
No proposed switch is a guaranteed speedup.

## Acceptance

Prefer repeatable frame-time improvements without rendering defects, crashes,
increased memory pressure or unacceptable power/temperature changes. If a
candidate is within run-to-run variance, keep the control. Keep shader cache
identity and adapter/driver scoping unchanged. No engine change is claimed
validated until hardware results and relevant regression tests are recorded.

Cache impact: NONE. No engine code, shader cache keys, GPU settings or CI changes.
