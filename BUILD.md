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
Building from source needs **Rust 1.85 or newer** (`rust-version` in
`Cargo.toml`; `getrandom` 0.4 is edition 2024). Released binaries and the
image are unaffected — CI and the `Containerfile` pin their toolchains.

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

### Running the published image

The image is public, no login needed:

```bash
podman pull ghcr.io/gianfrid/landir:latest
podman run --rm -it -p 8000:8000 -v ./uploads:/app/uploads ghcr.io/gianfrid/landir:latest
# open http://<host-ip>:8000/
```

### Publishing on a different host port

The container cannot know which host port you mapped, so always pass `--url`
with the origin clients should use. Without it the printed URL and QR code
advertise the port bound *inside* the container, which is unreachable:

```bash
podman run --rm -it -p 18080:8000 -v ./uploads:/app/uploads \
  landir --url http://192.168.1.50:18080
# QR and printed URL now say http://192.168.1.50:18080/<token>/
```

`--url` takes a full origin (`http` or `https`, host, optional port, no path);
the secret token path is still appended. With `--url` set, an occupied listen
port is a fatal error rather than a silent fallback to a random port, since
the mapping is fixed and a fallback would print a URL that cannot work.

`--url` exists only in the Rust implementation — the one the container ships
(see [ADR 0002](docs/adr/0002-advertised-url-override.md)); `landir.py` and the
Flutter app are never behind a port mapping.

#### HTTPS behind a reverse proxy

The server itself only speaks plain HTTP. `--url https://…` is correct only
when a TLS-terminating reverse proxy sits in front of it; without one, clients
scanning the QR get a TLS handshake error (the server cannot answer it).
For example, with Caddy fronting the container:

```bash
# Caddyfile: terminates TLS for clients, proxies plain HTTP to LANdir
#   landir.example.com {
#       reverse_proxy localhost:18080
#   }
podman run --rm -d -p 18080:8000 -v ./uploads:/app/uploads \
  landir --url https://landir.example.com
```

The QR then advertises `https://landir.example.com/<token>/`; clients reach
LANdir through the proxy's TLS. Note the proxy can also see all traffic —
only front it with software you trust on a network you trust.

## Flutter app — `app/`

The Flutter app (what it is and its platform caveats: see
[app/README.md](app/README.md)) builds with the standard Flutter toolchain:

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
