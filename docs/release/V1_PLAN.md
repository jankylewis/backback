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

## Candidate observed on 2026-11-29

- Workspace version `1.0.0`; local ad hoc bundle built for arm64. Its plist
  reports `3364d1a`; `codesign --verify` passed. `verify_bundle.sh` observed a
  visible window and zero leftover processes after quit.
- The quiet v1 candidate bench is in `docs/plan/bench/bb_GENERAL/BBEOD07/V1.md`.
- Full local gate was RED: 69 suites, 769 passed, 6 failed because the private
  Apex CLI is absent; one .NET list test was idle and stopped (BB-GAT-022).
- After the BBEOD46 merge, the branch was rebased on `d80facb`. Its full gate
  was RED: 70 suites, 780 passed, 9 failed. Every failure reported missing
  private `apex.cli 0.8.2-pre`; the list test did not stall on this run.
- The rebased app bundle `7af98fd` reported version 1.0.0 and arm64. Its
  16,100,368-byte app executable passed ad hoc signature verification and
  opened a visible window, then quit with zero leftovers. Visual content was
  not captured. The rebased bench ran under load 6.80 to 6.65, so a quiet
  performance comparison remains open.

## Release handoff once a real Developer ID is available

1. Run `gate.sh --full` and resolve every red result. Build the final app with
   `bb_bundle.sh` and inspect its version, icon, executables, and live window.
2. Configure a real `BACKBACK_DEVELOPER_ID` and `BACKBACK_NOTARY_PROFILE` in the
   operator's keychain; run `sign_release.sh`. It refuses an unavailable ID,
   requires Apple's Accepted status, staples the ticket, checks Gatekeeper,
   and prints the final archive path and SHA-256.
3. Generate the cask with `cask/bb_make.sh <archive> 1.0.0`; the script extracts
   the archive and checks version, Developer ID signature, stapling, and
   Gatekeeper before writing Ruby. Run `ruby -c` and `brew audit --cask --strict`.
4. The matemaster checks CI and the final archive, then creates the tag and
   GitHub release and publishes the cask. The workflow in this branch only
   checks a local candidate and has no automatic release action.
