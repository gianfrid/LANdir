# Building

LANdir ships from three hosts; only two of them need a real build. The
Python file has no build step at all. Everything below assumes the repo
root unless stated otherwise.

## Python — `landir.py` (no build)

Single file, zero dependencies, Python 3.7+ standard library only. It
runs directly (`python3 landir.py`); the only "build" step is its test
suite:

```bash
python3 -m unittest discover -s tests   # stdlib unittest, no dependencies
```

## Rust — `src/` (local build)

The Rust implementation (`src/`, Cargo project) is the same server as
`landir.py`, built on axum/tokio. Unlike the Python file it is distributed
as a container image, so it uses crates (versions pinned in `Cargo.lock`).

```bash
cargo build --release   # native binary
cargo test              # unit + in-process endpoint tests (no sockets)
# static musl binary for distroless:
cargo build --release --target x86_64-unknown-linux-musl
```

## Container image

The default `Containerfile` (podman/docker compatible) builds the Rust
implementation as a distroless static image (~4.5 MB; static binary
~1.3 MB, no shell/libc/package manager, runs as UID 65532). Linux-only:

```bash
podman build -f Containerfile -t landir .
# docker build -f Containerfile -t landir .   # also works
```

The published image tags (moving vs version-pinned) are listed in
[RELEASES.md](RELEASES.md).

## Flutter app — `app/`

The Flutter app (what it is and its platform caveats: see the
[README](README.md)) builds with the standard Flutter toolchain:

```bash
cd app
flutter pub get
dart run build_runner build --delete-conflicting-outputs   # regenerate Riverpod providers
flutter test test/core/                                    # core tests on the host machine (no device)
flutter test                                                # widget tests
flutter analyze

# Run on a connected device or desktop:
flutter run                       # debug build
flutter run -d linux              # Linux desktop
flutter run -d macos              # macOS desktop
flutter run -d windows            # Windows desktop

# Release builds:
flutter build apk --release       # Android (sideload; debug-signed until a release key is configured)
flutter build ios --release       # iOS (requires Xcode + Apple Developer account)
flutter build linux --release     # Linux desktop bundle
flutter build macos --release     # macOS desktop bundle (requires Xcode; signing/notarization for distribution)
flutter build windows --release   # Windows desktop bundle (requires MSVC + Windows SDK)
```

## CI

CI runs each test suite plus an end-to-end socket smoke of both hosts
(`scripts/ci_smoke.py`) on `ubuntu-latest` and `windows-latest` on every
push, so a platform regression fails the build; the same macOS legs run
in a weekly scheduled workflow (`.github/workflows/macos.yml`, also
manually dispatchable), so scarce macos-latest runners cannot delay the
per-push pipeline. (The container image is Linux-only. On Windows there
is no stdlib `curses`, so the server runs in plain log mode; the
QR/stdout output is forced to UTF-8 there.)
