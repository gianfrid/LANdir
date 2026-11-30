# TODO

## Windows port

Windows is not a Unix: the CLI hosts need a handful of platform branches
(`%APPDATA%` key dir, no `SO_REUSEADDR` on the listener, portable RNG
instead of `/dev/urandom`, Win32 filename rules, `\\?\` verbatim path
prefixes, and `select()` does not work on pipes). CI on `windows-latest`
is the verification backbone — same pattern as the macOS port: wire the
legs, then fix what they catch. Reference-first rule applies: `landir.py`
with a test, then Rust (and the Dart core) with an equivalent test.

- **windows-1** — CI legs on `windows-latest` + portable harness: add
  `python-windows` and `rust-windows` jobs (test suite + `scripts/ci_smoke.py`);
  replace `select()`-on-pipe with a thread+queue stdout reader in
  `scripts/ci_smoke.py` and `tests/test_landir.py::_capture_startup`
  (`select` only supports sockets on Windows); drop the hardcoded
  `--dir /tmp` in the tests (no `/tmp` on Windows).
- **windows-2** — portable RNG in the Rust host: replace the
  `/dev/urandom` read in `src/main.rs::urandom_into` with the `getrandom`
  crate (already in the Cargo.lock graph transitively) so it works on
  Windows; keep the golden-vector tests proving the wire is unchanged.
- **windows-3** — socket semantics: on Windows `SO_REUSEADDR` allows
  another process to hijack the port; skip it on `win32` in `landir.py`'s
  `Server` (`allow_reuse_address`) and in the `_find_available_port`
  probes, and confirm the Rust listener (tokio/mio) is exclusive by
  default — busy-port tests must hold on `windows-latest`.
- **windows-4** — host key dir on Windows: `%APPDATA%\landir` branch in
  `landir.py::host_key_dir()` and `src/crypto.rs::choose_key_dir` (+ unit
  tests for the new branch, README + ADR 0004 updates).
- **windows-5** — Win32 filename hardening in the sanitizer (all three
  implementations + SPEC.md rule 1): reject reserved device names
  (CON, PRN, AUX, NUL, COM1-9, LPT1-9 — any extension, case-insensitive)
  and names with trailing dots/spaces. They pass today's whitelist but
  cannot be created on Win32 (device attach / silent strip, which would
  corrupt listings). Apply on every platform so stored names stay
  portable; invalid names fall back to the generated `file_<ts>` name.
- **windows-6** — Win32 path handling in the containment check: on
  Windows `os.path.commonpath` raises `ValueError` ("Paths don't have the
  same drive") for cross-drive paths instead of returning a mismatch —
  `_inside_uploads`/`safe_name` must catch it and treat it as "not
  inside" (CI showed an uncaught 500); also make the check robust to
  `\\?\` verbatim prefixes (Rust `starts_with` helper, Dart
  `_realpath`/`_commonpath` normalization + case-insensitive compare).
  Unit tests on synthetic paths so they run on Linux CI too.
- **windows-7** — docs + console polish: README/ARCHITECTURE support
  matrix (Windows CLI hosts, `windows-latest` CI coverage), ADR 0004
  key-dir note, and a guarded win32-only VT/ANSI-enable shim (ctypes
  `SetConsoleMode`) so the QR renders in classic conhost — interactive
  consoles are CI-unverifiable, recorded as a caveat like the macOS TUI.
- **windows-8** — (optional, desktop scale) Flutter Windows desktop host:
  `flutter create --platforms=windows .` runner, implement the
  `app/lib/src/platform/` channels for Windows (folder_picker,
  save_download/local_downloads; hotspot N/A on desktop), `app-windows`
  CI job (analyze + tests + `flutter build windows --debug`). The
  pure-Dart core in `app/lib/src/core/` runs as-is on `dart:io`.
