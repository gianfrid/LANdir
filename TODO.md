# TODO

Each unit gets its own `docs/plans/<date>-<slug>.md` before
implementation (todo-plan-workflow); the entry is removed in the commit
that completes it.

## Release-asset verification on CI

Thin verify-after-publish layer: check what was actually published
(assets, signatures, manifests, served landir.py), not re-run behavior
suites against released binaries. Discussed 2026-12-02; scope agreed:
identity/integrity checks only, no behavior re-testing.

- `release-9` — run the attached Windows zip on a `windows-latest`
  runner (unzip, launch headless, localhost round trip)
- `release-10` — mount the attached dmg on a `macos-latest` runner and
  launch the app binary headless

## Release polish (noted during v0.1.3)

- **Release notes carry the whole CHANGELOG** — every attach step runs
  `--notes-file CHANGELOG.md`, so the v0.1.3 page repeats all older
  sections below it. Extract just the tagged section once the file grows.
- **`Cargo.toml` version stuck at 0.1.0** — nothing reads
  `CARGO_PKG_VERSION` and clap has no version attr, so it is inert today.
  Bump it (and wire `--version`) when the Rust host grows a version flag.
- **Stale dependabot branch** `dependabot/pub/app/cupertino_icons-2.0.0` —
  left behind with no open PR; safe to delete.
