# Native CPU code generation: preliminary result

Control source and candidate source: dc001d93b9eb307717a43ef655f0934863ae342d.
Windows x64, Intel Core i9-12900K, Rust 1.98.1, release profile.
Candidate built with RUSTFLAGS="-C target-cpu=native" in a separate target directory.
The mip-tail patch was not present in this comparison.

One invocation per configuration; each benchmark has internal repeats.
Both candidate benchmark tests passed. No full native build or hardware FPS
comparison was reported.

| Case | Generic detile (us) | Native detile (us) | Generic tile (us) | Native tile (us) |
| --- | ---: | ---: | ---: | ---: |
| 4K BC7 mip0 | 908.83 | 926.88 | 846.26 | 859.11 |
| 4K BC1 mip0 | 335.28 | 363.44 | 291.11 | 296.70 |
| 2K RGBA8 mip0 | 946.90 | 973.24 | 891.64 | 966.25 |
| 2K R8 mip0 | 196.01 | 187.64 | 184.59 | 177.72 |
| 2K RGBA8 64KB_D mip0 | 911.57 | 927.65 | 901.91 | 935.67 |
| 4K BC7 all mips | 1414.42 | 1336.28 | 1375.56 | 1235.83 |
| 2K RGBA8 all mips | 1396.40 | 1432.61 | 1361.39 | 1388.04 |

Decision: retain generic codegen as the default. The native candidate is mixed,
and may not be portable to other CPUs. Repeat paired runs before drawing a
strong conclusion. Do not infer frame-rate gains.

## Next validation gate

Run existing synthetic D3D12 hardware tests, separately, on the unchanged
baseline with the normal environment and a stock GPU profile:

- native_windows_compute_blob_dispatch
- readback_write_ranges_on_hardware

These tests use generated resources and no proprietary title assets.
They validate functionality, not FPS. A passing result is a prerequisite
for investigating hardware-facing changes; a failure should be diagnosed
before any patch is accepted. Keep existing adapter/driver cache identity.
