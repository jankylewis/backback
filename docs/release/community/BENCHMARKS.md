# Performance measurements

These are observed measurements, not a promise for every Mac. They were made
on an Apple M4 Pro (12 cores), macOS 27, with release builds. Background
fleet activity made these runs non-quiet, so they do not establish a clean
regression verdict. The source records include method, samples, and limits.

| Measurement | Median | Conditions | Source |
|---|---:|---|---|
| First frame, MbTx folder | 187 ms | 10 samples, release bundle, load 2.6–7.2 | [BBEOD38](../../plan/bench/bb_GENERAL/RERUNS/BBEOD38_FIRST_FRAME_NO_WAIT.md) |
| First frame, 50,000 `.cs` files | 189 ms | 10 samples, same run | [BBEOD38](../../plan/bench/bb_GENERAL/RERUNS/BBEOD38_FIRST_FRAME_NO_WAIT.md) |
| App RSS, 1 second after first frame | 101.4–103.3 MB | range, same run | [BBEOD38](../../plan/bench/bb_GENERAL/RERUNS/BBEOD38_FIRST_FRAME_NO_WAIT.md) |
| Release app binary | 16,050,992 bytes | older BBEOD36 bundle, ad hoc signed | [BBEOD37](../../plan/bench/bb_GENERAL/RERUNS/BBEOD37_BINARY_SIZE_AND_DNAAX.md) |

The v1.0.0 release candidate needs its own bundle size and benchmark run
before publication. These historical numbers identify the method and scale;
they do not describe an unbuilt v1 binary.
