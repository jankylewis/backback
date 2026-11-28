# Homebrew cask

`bb_make.sh` renders the cask from the final, stapled release archive. Its SHA
must describe the exact zip uploaded by the matemaster. Generate it only after
`sign_release.sh` succeeds and the archive has been inspected:

```sh
bash docs/release/cask/bb_make.sh .target/bundle/backback-v1.0.0-macos-arm64.zip 1.0.0 > backback.rb
ruby -c backback.rb
brew audit --cask --strict backback.rb
```

The cask targets Apple silicon and macOS 13 or later. The Homebrew install
path stays pending until a signed, notarised archive exists at the release URL.
Run `python3 docs/release/cask/test_cask.py` to check the large-ZIP guard.
