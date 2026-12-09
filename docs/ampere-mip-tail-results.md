# Single-element mip tail: preliminary benchmark

Status: HOLD — correctness tests pass, performance acceptance pending.
Cache impact: NONE. No shader or PSO cache keys changed.

Control: dc001d93b9eb307717a43ef655f0934863ae342d.
Candidate: e7694a2bf0c9f93b74b8723b2a56c88ec686bfbb.
Environment: Windows x64, Intel Core i9-12900K, Rust 1.98.1, release profile.
One invocation per revision; each case uses the existing benchmark's internal repeats.

User-provided local results: cargo test --release --locked -p larp-formats
53 passed, 0 failed, 4 ignored (library); the two ignored texture benchmarks
were subsequently run explicitly and both completed successfully.
No hardware rendering or whole-workspace candidate validation performed.

## Targeted detile medians (ns)

| Case | Control | Candidate |
| --- | ---: | ---: |
| RGBA8 mip 11 | 23.9 | 10.4 |
| BC7 mip 10 | 23.9 | 11.2 |
| BC7 mip 11 | 23.9 | 11.1 |
| BC7 mip 12 | 23.8 | 10.4 |

## Large-texture medians (microseconds)

| Case | Control detile | Candidate detile | Control tile | Candidate tile |
| --- | ---: | ---: | ---: | ---: |
| 4K BC7 mip0 | 908.83 | 987.46 | 846.26 | 908.21 |
| 4K BC1 mip0 | 335.28 | 349.19 | 291.11 | 304.84 |
| 2K RGBA8 mip0 | 946.90 | 1023.59 | 891.64 | 1019.98 |
| 2K R8 mip0 | 196.01 | 189.76 | 184.59 | 178.59 |
| 2K RGBA8 64KB_D mip0 | 911.57 | 976.74 | 901.91 | 1005.35 |
| 4K BC7 all mips | 1414.42 | 1368.44 | 1375.56 | 1314.70 |
| 2K RGBA8 all mips | 1396.40 | 1426.79 | 1361.39 | 1424.81 |

The fast path improves its specific nanosecond-scale operations, but the
larger cases show possible regressions, notably RGBA8 mip0. Their cause is
not established. Internal p10-p90 bands are not independent run-level
confidence intervals. Do not infer frame-rate gains.

## Gate

Repeat alternating control/candidate runs after compilation is complete,
with the same compiler, flags, power profile and comparable CPU load.
Keep this patch isolated unless the large-texture regressions disappear or
are resolved. Prefer the unchanged baseline if benefits remain immaterial.
No game files or proprietary binaries are needed for these tests.
