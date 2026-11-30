# TODO

## v0.1.0 release

State at HEAD (slop @ 1161587): all suites green locally (python 135,
cargo 98, flutter 304) and CI green on all 9 jobs (ubuntu/macos/windows);
rolling pipeline green. What a `v0.1.0` tag currently produces: signed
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

## Windows flake

`python-windows` CI failed once on run 46505384505 (passed on rerun):
`test_concurrent_same_name_uploads_never_collide` saw
`worker 2: status 500` during concurrent same-name uploads. Likely
suspect: on Win32 `os.link`/`os.unlink` can raise `PermissionError`
(an `OSError` subclass) when another handle briefly holds the staged
temp file (AV scan / concurrent reader), which `landir.py` does not
treat as best-effort — `_publish`'s OSError fallback renames into a
possibly-taken target, and the post-publish `os.unlink(tmp)` raises
straight into the 500 handler even though publication succeeded.

- **save-race-1** — Fix the intermittent Win32 500 in the save path:
  make `_publish` distinguish `PermissionError` (retry/re-roll, no
  blind rename-into-taken-target) and make the post-publish
  `os.unlink(tmp)` best-effort (bounded retry, failure logged not
  raised). Landir.py first with a test, then port to Rust + app per
  AGENTS.md. Confirm the fix reproduces/disappears on windows-latest
  (the only environment it shows in).

