# TODO

## CI fallout from the first macos-latest run (push 426dafe, CI run 46320743121)

CI run 46320743121: `python`, `app`, and the whole Rolling workflow are
green; four jobs failed, each with a distinct root cause:

- **ci-fix-2** — `app-macos`: 3 `saveLocalPaths` folder-upload tests fail.
  `_realpath` (app/lib/src/core/security.dart) resolves only the immediate
  parent of a non-existent path; on macOS the temp dir sits under `/var`
  (symlink to `/private/var`), so nested not-yet-created paths fail the
  containment check. Fix: resolve the longest existing ancestor (Python
  `os.path.realpath` semantics) + a symlink regression test that reproduces
  on Linux.
- **ci-fix-3** — `python-macos`: the two startup smoke tests capture child
  stdout with a blocking `readline()` under a 10 s deadline; on the loaded
  macOS runner only the first line was captured before the deadline.
  Fix: deadline-aware select-based capture, 30 s deadline, child returncode
  in failure messages (tests/test_landir.py only).
- **ci-fix-4** — `test` (ubuntu): `cargo audit` fails on RUSTSEC-2026-0620
  (published 2026-11-29): curve25519-dalek 4.1.3 AVX-512 scalar-multiplication
  bug, patched in >=5.1.0. Pre-existing, unrelated to the push. Fix per repo
  convention: bump x25519-dalek 2.0.1 -> 3.0.0 (same API, pulls
  curve25519-dalek 5), `cargo test --locked` (RFC 7748 vectors + golden
  envelopes assert wire compatibility), regenerate SBOM.spdx.json.
