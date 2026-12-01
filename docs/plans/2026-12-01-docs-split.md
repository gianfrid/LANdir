# Plan: docs-split-1 — split the README before the tag

Implements: TODO.md #docs-split-1

## Finding

- README.md is 291 lines and mixes three audiences: usage (run the
  server from Python, container, or app), building from source, and
  distribution channels (rolling builds, v* artifacts, signing).
- `dart test test/core/` (README + ARCHITECTURE) fails on HEAD: 3 of
  13 core test files need the Flutter test harness —
  `lan_host_test.dart` (imports flutter_test for plain
  expect/group/test) and `reconnect_test.dart` / `share_flow_test.dart`
  (import the `shared_preferences` plugin; never dart-runnable). CI
  runs `flutter test`, green (304) — only the doc command is wrong.
- The encrypted-mode model is explained twice in full (Running
  paragraph + Flutter section) — condense to once + a reference.
- Cross-links to update: AGENTS.md doc list; SPEC.md and
  ARCHITECTURE.md "See Also"; ARCHITECTURE.md "testable … with
  `dart test`" claim; CHANGELOG.md:36 "the README's macOS signing
  section". ADR 0002 ("the README container section") and design 001
  stay valid — container usage stays in the README.
- User decisions (2026-12-01): 3-file split (BUILD.md + RELEASES.md);
  the curl one-liner stays on the moving `slop` branch; the
  dart-test fix is doc-only — no test code touched.

## Decisions

1. Pure documentation move, no behavior change anywhere. Sections
   move near-verbatim except: (a) one short image-tag sentence stays
   in the README container section, the policy paragraph moves;
   (b) encrypted mode is stated fully once in Running, referenced
   from the Flutter section; (c) `dart test test/core/` becomes
   `flutter test test/core/` in README and ARCHITECTURE.
2. RELEASES.md is user-facing distribution info (what to download:
   rolling vs pinned channels, Obtanium, artifact list per v* tag,
   optional Apple/Android signing setup). BUILD.md is
   build-from-source instructions for all four hosts plus the test
   suites. The README keeps quickstart-first usage and a one-line
   Downloads pointer to RELEASES.md.

## Steps

1. Create RELEASES.md — move verbatim: Rolling builds (+ Obtanium
   link), Release artifacts (v* tags), macOS dmg signing (optional),
   the image-tag policy paragraph; add a short header linking
   CHANGELOG.md for per-release notes.
2. Create BUILD.md — move: Rust build (local), container build,
   Flutter pub get / build_runner / analyze / test commands
   (core via `flutter test test/core/`) and per-platform release
   builds; note Python needs no build (single file, test command
   listed).
3. Rewrite README.md — keep intro/badges/warning, Scope, Layout,
   Running (python + curl + flags + secret/encrypted/TUI prose,
   deduplicated), container usage (pull/run, `--url`, HTTPS behind a
   reverse proxy, one-line image-tag note), Flutter app description
   + platform caveats (commands out); add a Downloads pointer;
   expand See Also (BUILD, RELEASES, CHANGELOG, ARCHITECTURE, SPEC,
   GLOSSARY); License stays.
4. Update cross-links: AGENTS.md (doc list + See Also), SPEC.md
   (See Also), ARCHITECTURE.md (See Also + dart-test claim),
   CHANGELOG.md (signing-section reference → RELEASES.md).
5. Verify: grep that no moved section is lost or duplicated; every
   repo-internal .md link resolves; run `python3 -m unittest
   discover -s tests`, `cargo test`, and `flutter test` (docs
   shouldn't move them, but AGENTS.md requires the first two).
6. Commit the restructure; remove the docs-split-1 entry from
   TODO.md in the same commit. release-7 (push + tag) follows after
   this lands and CI is green.

## Out of scope

- Any code or test change (including the lan_host_test.dart import).
- The `.gitignore` `uploads` anchoring nit.
- The release-7 unit itself (push, tag, pipeline watch).
