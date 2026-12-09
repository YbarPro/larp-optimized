# Native D3D12 descriptor writes: preliminary measurements

Source: 3f3907cb9d20608b8e0e41a8530318c14bef865d.
Environment: Windows x64, NVIDIA GeForce RTX 3090, Rust 1.98.1.
Six measured rounds per combination, eight threads, 131072 calls per round.
User-provided local output: test passed, 0 failures.

| Pattern | Mode | Median ms | Median failed try_lock | Min ms | Max ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sequential | 0 | 2.12965 | 18822.5 | 1.4110 | 2.2932 |
| Sequential | 1 | 1.49125 | 969.5 | 1.4396 | 1.6682 |
| Sequential | 2 | 1.16130 | 4.5 | 1.1130 | 1.3859 |
| Stride 64 | 0 | 14.91115 | 2806 | 14.2699 | 15.9926 |
| Stride 64 | 1 | 1.58300 | 1848 | 1.4013 | 1.9079 |
| Stride 64 | 2 | 1.64510 | 380 | 1.4857 | 1.8259 |

Baseline hardware tests native_windows_compute_blob_dispatch and
readback_write_ranges_on_hardware both passed on the RTX 3090.

Decision: mode 1 is the initial opt-in candidate (up to 64 KiB of locks
per large heap versus 1 MiB for mode 2). Mode 2 may be preferable for
sequential writes; actual workload mix is unknown. No production default
change. The benchmark calls CreateShaderResourceView for null SRVs on a
CPU-only descriptor heap; it does not dispatch shaders or render frames.
Timing includes worker scheduling/join overhead. Failed try_lock counts
are not a measure of cumulative waiting time. Neither the FPS impact nor
the distribution of real descriptor accesses is established.

Next: validate with a trusted graphics workload, frame-time measurements
and identical runtime/settings. Keep the shader and PSO caches intact.
The supplied NVIDIA capabilities report contained only a command-line
parse error and cannot establish GPU_UPLOAD or BAR1 support.
