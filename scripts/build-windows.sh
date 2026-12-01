#!/usr/bin/env bash
# Build the Windows desktop app (x64) and zip the release bundle as
# landir-windows-x64.zip at the repo root. Called by the release.yml
# windows job; runnable locally with the Flutter SDK + MSVC + the
# Windows SDK.
#
# The bundle is NOT code-signed (no certificate is configured) — Windows
# SmartScreen will show a warning on first run. That is honest and
# documented in the release notes; do not add signing silently.
set -euo pipefail

cd "$(dirname "$0")/.."

(cd app && flutter pub get && flutter build windows --release)

# The release bundle: landir_app.exe plus the DLLs and data/ it needs
# (relative-path resolution, same as the Linux bundle's usr/bin layout).
BUNDLE=app/build/windows/x64/runner/Release
if [ ! -f "$BUNDLE/landir_app.exe" ]; then
  echo "missing $BUNDLE/landir_app.exe — Flutter moved the Windows build layout?" >&2
  exit 1
fi

# Compress-Archive (PowerShell is guaranteed on the runner; zip/7z are
# not). .FullName matters: the Get-ChildItem objects themselves
# stringify to their bare Name ("data"), which Compress-Archive then
# resolves against the working directory — the first live v0.1.0 run
# failed exactly there; .FullName hands it absolute paths instead.
powershell -NoProfile -Command "Compress-Archive -Path (Get-ChildItem '$BUNDLE').FullName -DestinationPath 'landir-windows-x64.zip' -Force"

echo "Windows zip written to $(pwd)/landir-windows-x64.zip"
