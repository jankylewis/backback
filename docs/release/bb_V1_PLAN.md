# BBEOD07 v1 release preparation

## What v1 needs

1. Freeze a `1.0.0` version and describe the supported macOS and C# toolchain.
2. Build the original icon into a verified app, then sign, notarise, staple, and
   archive it with a real Developer ID before offering a download.
3. Publish release notes and measured benchmarks with their conditions and
   limits. Make the README and contribution guide point to them.
4. Produce a Homebrew cask from the exact signed release archive and its SHA-256.
5. Run the full gate, inspect the bundle, and hand the artifacts to the
   matemaster for the tag, draft release, and any public publication.

## Already present on `origin/master` (`f8c989a`)

- An original mascot SVG, PNG, and `.icns` plus an app bundler and live bundle
  verification script under `docs/release/`.
- `sign_release.sh` has signing and notarisation steps, but release CI currently
  archives an ad hoc signed app. No Developer ID Application identity was found
  on this Mac on 2026-11-29; signing credentials are not assumed.
- MIT `LICENSE`, `README.md`, security, conduct, and contribution docs.
- Bench records in `docs/plan/bench/`; some runs explicitly missed the quiet
  machine threshold. No public benchmark summary or cask exists yet.
- Cargo workspace version is `0.0.1`; the release workflow checks the tag
  against that version and creates a draft.

## Boundary

This branch prepares and verifies. It creates no tag, GitHub release, or public
asset. Final signing, archive hash, cask validation, and publication require
the real release identity and final archive.
