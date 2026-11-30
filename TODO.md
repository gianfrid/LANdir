# TODO

## Windows port

The CLI hosts are verified on `windows-latest` CI (both suites + smoke
green): portable harness (thread+queue instead of `select` on pipes),
`getrandom` instead of `/dev/urandom`, no `SO_REUSEADDR` on win32,
`%APPDATA%\landir` key dir, Win32 filename rules in the sanitizer, and
`\\?\`-robust containment checks. CI-unverifiable, recorded in
ARCHITECTURE.md: the curses TUI on a macOS TTY and VT/ANSI rendering on
a classic Windows conhost (plain UTF-8 log mode is the fallback).

- **windows-8** — (optional, desktop scale) Flutter Windows desktop host:
  `flutter create --platforms=windows .` runner, implement the
  `app/lib/src/platform/` channels for Windows (folder_picker,
  save_download/local_downloads; hotspot N/A on desktop), `app-windows`
  CI job (analyze + tests + `flutter build windows --debug`). The
  pure-Dart core in `app/lib/src/core/` runs as-is on `dart:io`.
