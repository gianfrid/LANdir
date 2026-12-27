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
