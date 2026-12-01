# TODO

## Save-path follow-ups (save-race-1 review)

From the review of save-race-1 (514d0a4). Accepted deviation, not a
backlog item: Rust's staged-temp cleanup is silent where Python emits an
event (no ActivityLog in the security layer) — diagnostics-only.

- **save-race-2** — Close, or formally accept, the checked-rename
  fallback's overwrite window. The no-hardlink fallback
  (`_rename_into_place` / `rename_into_place_with`) checks `exists()`
  and then renames; if a concurrent same-name upload claims the target
  inside that window, the rename silently replaces it — violating SPEC
  rule 4's exclusivity there. Pre-existing, not worsened by save-race-1,
  but note the asymmetry the fix introduced: the collision mapping only
  fires where the platform refuses to replace, which POSIX never does,
  and Rust's `fs::rename` uses `MOVEFILE_REPLACE_EXISTING` on Windows,
  so the new `AlreadyExists` branch is dead code for regular files.
  Plan should evaluate a no-replace rename — `renameat2`
  (`RENAME_NOREPLACE`) via ctypes on Linux, `MoveFileExW` without
  `MOVEFILE_REPLACE_EXISTING` via an extern block in Rust (no new
  crate) — and where neither exists (vfat/exfat, the very filesystems
  that trigger the fallback) either close the window another way or
  document it as a SPEC accepted limitation. landir.py first with a
  test, then Rust per AGENTS.md.
- **save-race-3** — Startup hardening: don't let a transient Win32 lock
  kill encrypted mode. Correction from the save-race-1 review (which
  wrongly claimed an unhandled traceback): the corrupt-key unlink in
  `load_or_create_host_key` is guarded (`except OSError: pass`), but a
  locked file then fails the `O_EXCL` regeneration twice and startup
  dies with `RuntimeError: cannot establish a host key` (Rust is
  symmetric: removal ignored, `create_new` fails twice, error
  returned). A 100 ms AV scan of the key file is enough to cause it.
  Retry the removal (bounded, `_drop_temp`-style) and/or retry the
  regeneration pass before giving up; landir.py first with a test,
  then Rust per AGENTS.md.
- **save-race-4** — save-race-1 review nits: (a) `_publish`/`publish`
  docstrings still say only "false if already taken" — mention the
  raise/`Err` path (transient locks retried, then a real failure);
  (b) add the missing Python test: a non-collision, non-permission
  `os.rename` failure in the fallback propagates to a 500 (Rust covers
  the mapping via `rename_outcome_maps_kinds`, Python does not);
  (c) drop the redundant `_TEMP_RETRY_DELAYS` re-patch in
  `test_drop_temp_retries_then_gives_up_quietly` (setUp already
  patches it).

## v0.1.0 release

State at HEAD (514d0a4): python 145 and cargo 106 green locally;
flutter last green at 1161587 (304 tests, app untouched since); CI was
last verified green on all 9 jobs at 1161587 — save-race-1 (514d0a4) is
committed locally, not yet pushed/watched. What a `v0.1.0` tag currently produces: signed
APK + AppImage via `release.yml`, container image only under the moving
tags `:latest`/`:rolling`/`:arm64`. Missing for a full 0.1.0: a
version-pinned image tag, a Windows exe artifact, a macOS dmg artifact,
aligned version strings, and release notes. `release.yml` has never run
(no `v*` tag exists yet), so the first tag is a live-fire run.

- **release-2** — Version-pinned container images on `v*` tags, arm64
  included: add an image job to `release.yml` that builds the
  `Containerfile` for **amd64 and arm64** (buildx + qemu, as
  arm64-monthly.yml does today) and pushes
  `ghcr.io/<owner>/landir:<tag>` and `:<major>.<minor>` for both
  architectures next to the moving tags, then smoke-tests the tagged
  images like rolling.yml does. Removes
  `.github/workflows/arm64-monthly.yml` — the monthly scheduled arm64
  build is superseded by the tag build (rolling `:latest`/`:rolling`
  stay amd64-only per push); update the README/ARCHITECTURE references
  to the monthly workflow and the `:arm64` tag accordingly.
- **release-3** — Windows exe release artifact: `scripts/build-windows.sh`
  (`flutter build windows --release`, zip the bundle as
  `landir-windows-x64.zip`) + a `windows` job in `release.yml` on
  `windows-latest` attaching it to the tag release (same
  create-or-upload race-tolerant pattern as the APK/AppImage jobs).
  Unsigned — no code-signing cert configured; note it in the release
  notes.
- **release-4** — macOS dmg release artifact: `scripts/build-dmg.sh`
  (`flutter build macos --release`, package the app bundle into a dmg
  via create-dmg, `landir-macos.dmg`) + a `macos` job in `release.yml`
  on `macos-latest`. Signing/notarization needs Apple Developer secrets
  (`APPLE_*`) with the same fail-fast missing-secret check as the
  Android keystore; until those exist the job must fail loudly, not
  publish an unsigned dmg. Document the secret setup in README.
- **release-5** — Release notes: add `CHANGELOG.md` (0.1.0 entry) and
  have `release.yml` use it instead of bare `--generate-notes`; mention
  the five artifacts (landir.py via the tag/raw URL, AppImage, container
  image `:0.1.0`, windows zip, macOS dmg, plus the signed APK).
- **release-6** — Pre-tag hygiene: regenerate `SBOM.spdx.json` if stale
  (`cargo sbom`), `cargo audit` clean, README "release artifacts"
  section listing what a `v*` tag publishes, all suites + smoke green
  on ubuntu/macos/windows.
- **release-7** — Cut the release: push tag `v0.1.0`, watch
  `release.yml` end-to-end (first live run), verify all assets on the
  GitHub Release and `ghcr.io/<owner>/landir:0.1.0` pulls and smoke-passes;
  optionally attach `landir.py` itself to the release.

Each unit gets its own `docs/plans/<date>-release-N.md` before
implementation (todo-plan-workflow); the entry is removed in the commit
that completes it.
