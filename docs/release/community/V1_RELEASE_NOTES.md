# backback v1.0.0 release notes (draft)

backback is a lightweight, dark-by-default macOS IDE focused on C# solutions.
The v1 app opens `.sln`, `.slnx`, or a folder. It provides an Explorer, editor
tabs and panes, C# highlighting, Roslyn completion and navigation, project
search, build and test controls, a terminal, and netcoredbg debugging.

## Requirements

- macOS 13 or newer. The prepared binary distribution is for Apple silicon.
- A .NET SDK for C# projects. Roslyn language server and netcoredbg are
  separate tools; `bb doctor` reports whether they are available.
- Rust and the .NET SDK to build from source.

## Install and verify

Until a signed and notarised v1 archive is published, build from source with
`bash docs/release/scripts/install.sh`, then run the bundled
`/Applications/backback.app/Contents/Resources/bb doctor`. The Homebrew cask
is generated from the final archive and its SHA-256 after signing.

The original scientist mascot is included as the app icon. The source is MIT
licensed. See [contributing](bb_CONTRIBUTING.md), [security](SECURITY.md),
and [benchmark measurements](BENCHMARKS.md).

## Known limits

- Set Next Statement requires a compatible local netcoredbg build; stock
  netcoredbg does not advertise that adapter capability.
- C# semantics and debugging depend on separately installed .NET tools.
- Signed download, notarisation, Gatekeeper check, and cask installation are
  pending a real Developer ID and the final published archive.
