# TODO

## macOS port

macOS is a Unix, so both CLI hosts should already work there (ncurses TUI,
`~/.config` key dir, BSD `SO_REUSEADDR`, APFS filenames all behave like the
Linux case). Remaining work is verification, CI, docs, and two optional
units. Any fix that falls out of verification follows the reference-first
rule: `landir.py` with a test, then Rust with an equivalent test.

- **macos-1** — Verification pass on real macOS hardware: run
  `python3 -m unittest discover -s tests` and `cargo test`; smoke-test both
  CLI hosts end to end (secret-mode browser upload/download, `--encrypt`
  with the app client, curses TUI, QR half-blocks in Terminal.app/iTerm2,
  occupied-port fallback, `lan_ip()` with and without a route). Fix whatever
  falls out, reference-first.
- **macos-2** — CI: add a `macos-latest` matrix leg to the Python and Rust
  jobs in `.github/workflows/ci.yml` (the app job stays Linux until macos-5
  exists).
- **macos-3** — Docs: state macOS support explicitly — README (the curses
  note says "Unix only", the platform list and caveats only name
  iOS/Android/Linux), ARCHITECTURE.md (app platform list), and SPEC.md if it
  gains any macOS-specific convention.
- **macos-4** — (optional polish) Idiomatic host-key dir: try
  `~/Library/Application Support/landir` before the XDG/HOME fallback in
  `host_key_dir()` (landir.py) and `src/crypto.rs::host_key_dir`, with tests
  in both suites. Current `~/.config/landir` works; this is convention, not a
  defect.
- **macos-5** — (optional, Linux-desktop scale) Flutter macOS desktop host:
  `flutter create --platforms=macos .` runner, implement the
  `app/lib/src/platform/` channels for macOS (folder_picker,
  save_download/local_downloads; hotspot N/A on desktop). The pure-Dart core
  in `app/lib/src/core/` runs as-is on `dart:io`.
