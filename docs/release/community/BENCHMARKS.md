# Performance measurements

These are observed measurements, not a promise for every Mac. The v1.0.0
candidate was measured on an Apple M4 Pro (12 cores), macOS 27.0.1. The
bundled release `bb` ran one warm-up and five samples per item on the
three-project Harness.slnx fixture. [Full method and p95 values](../../plan/bench/bb_GENERAL/BBEOD07/V1.md).

| Measurement | Before BBEOD46, quiet (`3364d1a`) | After BBEOD46, noisy (`7af98fd`) |
|---|---:|---:|
| `bb doctor` cold start | 92.032 ms | 92.346 ms |
| C# outline, generated 51,243-byte file | 7.384 ms | 7.420 ms |
| Harness solution scan, 3 projects | 0.184 ms | 0.203 ms |
| CLI binary | 8,719,760 bytes | 8,719,760 bytes |
| App executable | 16,083,904 bytes | 16,100,368 bytes |

The first load average was 2.48, below the repo's quiet threshold of 3. The
rebased run's load was 6.80 to 6.65. These are published measurements, but
the second run is not a valid quiet-machine regression check.

Historical app measurements below used earlier revisions. Their background
fleet activity made the runs non-quiet, so they do not establish a clean
regression verdict. The source records give their method and limits.

| Measurement | Median | Conditions | Source |
|---|---:|---|---|
| First frame, MbTx folder | 187 ms | 10 samples, release bundle, load 2.6–7.2 | [BBEOD38](../../plan/bench/bb_GENERAL/RERUNS/BBEOD38_FIRST_FRAME_NO_WAIT.md) |
| First frame, 50,000 `.cs` files | 189 ms | 10 samples, same run | [BBEOD38](../../plan/bench/bb_GENERAL/RERUNS/BBEOD38_FIRST_FRAME_NO_WAIT.md) |
| App RSS, 1 second after first frame | 101.4–103.3 MB | range, same run | [BBEOD38](../../plan/bench/bb_GENERAL/RERUNS/BBEOD38_FIRST_FRAME_NO_WAIT.md) |
| Release app binary | 16,050,992 bytes | older BBEOD36 bundle, ad hoc signed | [BBEOD37](../../plan/bench/bb_GENERAL/RERUNS/BBEOD37_BINARY_SIZE_AND_DNAAX.md) |

The historical app runs below used different fixtures and methods; they do not
provide a matched comparison with either v1 candidate run.
