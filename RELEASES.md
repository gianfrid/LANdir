# Releases

What LANdir ships and from where: a rolling channel that tracks every
push to the default branch, and a version-pinned GitHub Release on
every `v*` tag. Per-release notes live in
[CHANGELOG.md](CHANGELOG.md); building any of these artifacts yourself
is covered in [BUILD.md](BUILD.md).

## Rolling builds (always the newest, previous one replaced)

Every push to `slop` publishes under fixed moving names (see
`.github/workflows/rolling.yml`):

- **Image:** `ghcr.io/gianfrid/landir:latest` and `:rolling` (amd64) are
  re-pushed on each build and smoke-tested.
- **APK:** attached to the persistent **rolling** GitHub Release as
  `landir-arm64.apk` (asset replaced on each build). Add the app to Obtanium
  with one tap — it will track that release's APK automatically:

  [![Get it on Obtanium](https://raw.githubusercontent.com/ImranR98/Obtanium/main/assets/get-it-on-obtanium.png)](https://apps.obtainium.imranr.dev/redirect?r=obtainium%3A%2F%2Fapp%2F%257B%2522id%2522%253A%2520%2522gianfrid.landir%2522%252C%2520%2522url%2522%253A%2520%2522https%253A%252F%252Fgithub.com%252Fgianfrid%252Flandir%2522%252C%2520%2522author%2522%253A%2520%2522gianfrid%2522%252C%2520%2522name%2522%253A%2520%2522LANdir%2522%252C%2520%2522additionalSettings%2522%253A%2520%2522%257B%255C%2522useLatestAssetDateAsReleaseDate%255C%2522%253A%2520true%252C%255C%2522releaseDateAsVersion%255C%2522%253A%2520true%257D%2522%257D)

  The link pre-configures Obtanium to take the version from the newest asset
  upload date (the rolling tag and title never change, so the APK's upload
  timestamp — shown as a unix version string — is what makes updates detectable).

## Release artifacts (v* tags)

Pushing a `v*` tag runs `.github/workflows/release.yml` and publishes a
GitHub Release (notes from [CHANGELOG.md](CHANGELOG.md)) with:

- **Signed APK** (Android arm64) — built with the release keystore
  (secrets `ANDROID_KEYSTORE_*`; a missing secret fails the build
  rather than shipping a debug-signed APK).
- **AppImage** (Linux x64) — `landir-x86_64.AppImage`.
- **Windows zip** (x64) — `landir-windows-x64.zip`, unsigned (no
  code-signing certificate yet): SmartScreen warns on first run.
- **macOS dmg** (Apple Silicon) — `landir-macos.dmg`, ad-hoc signed
  until the Apple Developer secrets are configured; see
  [macOS dmg signing](#macos-dmg-signing-optional).
- **Container image** — `ghcr.io/gianfrid/landir:<version>` and
  `:<major>.<minor>` as one multi-arch manifest (amd64 + arm64),
  smoke-tested; e.g. `:0.1.0` and `:0.1` for `v0.1.0`.
- **`landir.py`** — served by the tag itself:
  `https://github.com/gianfrid/LANdir/raw/<tag>/landir.py`.

`alpha`/`beta`/`rc` tags publish as prereleases. Re-running the workflow
on an existing tag (`gh workflow run release.yml --ref <tag>`)
rebuilds and re-attaches every artifact from that tag's sources.

After every publish job, a `verify` job checks what actually shipped —
identity, not behavior (the test suites already prove that): all four
desktop assets attached, the APK signed with the release key, the
AppImage bundle intact, the image manifest multi-arch and distroless,
and the tag-served `landir.py` running — each against the public
release/ghcr/raw URLs, never the build outputs. The checks live in
`.github/workflows/verify-release.yml`.

That file is also dispatchable on its own against an existing tag, which
rebuilds nothing and leaves the tag alone:

```sh
gh workflow run verify-release.yml --ref slop -f tag=v0.1.1
```

Use it to re-check a published release after fixing a check (GitHub runs
a job from the workflow file at the ref being run, so `gh run rerun`
would replay the failing copy). A dispatched run has no build to compare
the APK against: it asserts the published asset is not debug-signed and
prints the signer digest. Pass `-f apk-cert-sha256=<digest>` — the digest
the release run logged — for the full identity check.

## Cutting a release

A release is a prep commit plus an annotated tag on `slop`:

1. Add a `## <version> — <date>` section at the top of `CHANGELOG.md`
   with the per-release download links; the workflow publishes just that
   section (`--notes-file` extraction in release.yml), so older sections
   stay out of the release page.
2. Bump `app/pubspec.yaml` (`version: <version>+<build>`) **and**
   `Cargo.toml` (`version = "<version>"`) — the latter is what `landir
   --version` reports, so it must track the tag (regression-pinned by
   `version_flag_reports_the_crate_version`). `landir.py` stays
   versionless; the git tag is its version.
3. `git tag -a v<version>` and push the tag; `release.yml` builds and
   publishes every artifact and the `verify` job checks them.

## Container image tags

Image tags: `latest` / `:rolling` are rebuilt on every push (amd64), and
each `v*` tag publishes a version-pinned multi-arch image —
`:0.1.0`-style tags and the matching `:<major>.<minor>` tag serve both
amd64 and arm64 from one manifest. `podman pull
ghcr.io/gianfrid/landir:latest` always gets the newest amd64 build (old
digests stay pullable by sha).

## macOS dmg signing (optional)

The macOS dmg attached to `v*` releases is built by
`.github/workflows/release.yml`. Without Apple Developer secrets it is
ad-hoc signed: it runs, but Gatekeeper shows a notice on first open —
right-click the app and choose **Open** to bypass it. To ship a dmg with
no notice instead, configure all five of these repository secrets:

- `APPLE_CERT_P12_BASE64` — your *Developer ID Application* certificate
  exported from Keychain Access as a `.p12`, then base64-encoded
  (`base64 -i certificate.p12`).
- `APPLE_CERT_PASSWORD` — the `.p12` export password.
- `APPLE_ID` — the Apple ID of the developer account.
- `APPLE_APP_PASSWORD` — an app-specific password created at
  appleid.apple.com (notarization API; not the account password).
- `APPLE_TEAM_ID` — the team ID (10-character prefix of the Developer ID).

The job then signs with the Developer ID and notarizes + staples the
dmg automatically. Half-configured secrets fail the job loudly (a
mistake, not a choice). Secrets can be configured at any time — re-run
the workflow on an existing tag
(`gh workflow run release.yml --ref v0.1.0`) to backfill the release
with a notarized dmg.
