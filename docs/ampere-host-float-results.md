# NVIDIA float-lowering latency experiment

Status: promising synthetic GPU result; keep opt-in. No production default change.

Base: v1.3.1-rc.2 (3c47b30). Test implementation: 411a498.
Hardware class: NVIDIA RTX 3090, native Windows D3D12.

Run:

    cargo test --release --locked -p larp-shader benchmark_host_float_dispatch_latency -- --ignored --nocapture

Five measured rounds, five internal bitmasks, 128 dispatches per round/mask
(3,200 measured dispatches; warm-up excluded). Each dispatch is a one-thread
synthetic dependent arithmetic chain. GPU timestamp queries bracket dispatch,
not the subsequent copy. All tested readbacks matched mask 0 under the
benchmark's NaN-aware comparison. The table aggregates round medians and
round P95s; its P95 column is not a pooled percentile.

| Internal mask | Median of medians (us) | Median of P95s (us) | DXIL bytes |
|---:|---:|---:|---:|
| 0 | 7.168 | 7.904 | 31272 |
| 1 | 4.848 | 5.120 | 22332 |
| 2 | 7.168 | 7.872 | 31272 |
| 4 | 6.144 | 6.912 | 23188 |
| 7 | 3.872 | 4.096 | 14092 |

Mask 7 versus 0: approximately 46.0% lower dispatch latency and 54.9% smaller
DXIL in this particular synthetic program. Mask 2 alone did not change the
reported latency or DXIL byte count; identical size does not establish
identical bytecode. The existing arithmetic correctness tests passed as well.

Limitations: a single machine, artificial instruction distribution,
one-thread latency rather than occupancy or shader throughput, fixed dispatch
and query overhead included, no graphics workload or visual equivalence
measurement. Do not extrapolate to FPS. The runtime environment value
LARP_HOST_FLOAT=1 enables all three bits; the benchmark uses internal masks.
Translation identities distinguish this option. Keep the existing default
off pending representative visual and performance validation.

Only aggregate synthetic results are recorded. No raw device reports,
identifiers, local paths, proprietary shader inputs, or application logs.
