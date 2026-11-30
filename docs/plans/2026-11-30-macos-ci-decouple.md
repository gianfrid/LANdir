# Plan: Decouple macOS CI from every push (dedicated macos workflow)

Implements: —

## Context

The macos-latest jobs keep getting runner-cancelled (release-1's CI run
46494421609: `python-macos`/`rust-macos` cancelled by the platform),
delaying otherwise-green CI. macOS remains a required platform for
v0.1.0 (release-4 ships the dmg), but its verification no longer needs
to ride on every `slop` push: move the macOS legs into their own
workflow, triggered manually and on a weekly schedule. Release-4's
tag-triggered dmg job (release.yml) is unaffected and remains the
release-time gate.

## Steps

1. `.github/workflows/macos.yml` — new workflow with the three current
   macOS jobs, copied verbatim (same pinned action SHAs, steps, flags):
   - `python` — python suite + host smoke (ex `python-macos`)
   - `rust` — cargo test --locked (Apple Silicon leg) + host smoke
   - `app` — flutter analyze/test + `flutter build macos --debug`
   Triggers: `workflow_dispatch` + weekly `schedule`
   (Monday 04:00 UTC; cheap, off-peak, doesn't block pushes).
   `concurrency` is not needed (no artifacts published).
2. `.github/workflows/ci.yml` — delete the three macOS jobs and the
   comment blocks above them; adjust the trailing comment that lists
   macOS coverage.
3. Docs — the CI sentence (README.md:49, ARCHITECTURE.md:11) becomes:
   ubuntu-latest and windows-latest on every push, macOS in a weekly
   scheduled workflow (`.github/workflows/macos.yml`, also
   manually dispatchable); platform support lists unchanged.
4. Verify: both workflow YAMLs parse; both CLI suites + flutter tests
   pass (repo rule).
5. Commit both workflows + docs, push, watch the push-triggered CI go
   green (now macOS-free), then `gh workflow run macos.yml` and watch
   it green to prove the extracted jobs.

## Consequences (accepted)

- A macOS regression can be up to a week old before CI catches it
  (or caught immediately by a manual dispatch / the release-4 tag job).
- Per-push CI no longer waits on scarce macos-latest runners.

## Out of scope

release-2..7 backlog work, any change to the Linux/Windows CI jobs,
removing or altering macOS platform support (unchanged requirement).
