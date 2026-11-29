# TODO

## macOS port

macOS is a Unix, so both CLI hosts should already work there (ncurses TUI,
BSD `SO_REUSEADDR`, APFS filenames all behave like the Linux case).
Verification and CI are done: both suites plus an end-to-end socket smoke
(`scripts/ci_smoke.py`) run on ubuntu-latest and macos-latest in CI; the
one piece CI cannot exercise is the interactive curses TUI on a Mac
terminal (needs a real TTY). Remaining work: docs and the optional units
below. Any code fix follows the reference-first rule: `landir.py` with a
test, then Rust with an equivalent test.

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
