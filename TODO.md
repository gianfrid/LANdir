# TODO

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

- **docs-split-1** — Split the README before the tag (user ask,
  2026-12-01): build instructions → BUILD.md; distribution channels
  (rolling builds, v* release artifacts, dmg signing, image-tag
  policy) → RELEASES.md; fix the stale `dart test test/core/`
  command to `flutter test test/core/` (3 of 13 core test files
  need the Flutter harness); update cross-links (AGENTS, SPEC,
  ARCHITECTURE, CHANGELOG). Doc-only — no code or test changes; the
  curl one-liner stays on the moving `slop` branch (user decision).

- **release-7** — Cut the release: push tag `v0.1.0`, watch
  `release.yml` end-to-end (first live run), verify all assets on the
  GitHub Release and `ghcr.io/<owner>/landir:0.1.0` pulls and smoke-passes;
  optionally attach `landir.py` itself to the release.

Each unit gets its own `docs/plans/<date>-<slug>.md` before
implementation (todo-plan-workflow); the entry is removed in the commit
that completes it.
