#!/usr/bin/env bash
# Build the macOS desktop app and package it as landir-macos.dmg at the
# repo root. Called by the release.yml macos job; runnable locally with
# the Flutter SDK + Xcode and create-dmg (brew install create-dmg).
# arm64-only (built on an Apple Silicon runner/localhost).
#
# Signing modes (environment):
#  - APPLE_SIGNING_IDENTITY + APPLE_ID + APPLE_APP_PASSWORD +
#    APPLE_TEAM_ID all set: codesign with the Developer ID
#    (hardened runtime), then notarize the dmg and staple the ticket.
#  - none set: ad-hoc signed (Flutter's default) — macOS runs it, with
#    a Gatekeeper notice on first open (right-click → Open).
#  - some but not all set: fail — half-configured is a mistake, not a
#    choice.
set -euo pipefail

cd "$(dirname "$0")/.."

SIGNING="${APPLE_SIGNING_IDENTITY:-}"
NOTARY=1
for v in APPLE_ID APPLE_APP_PASSWORD APPLE_TEAM_ID; do
  if [ -z "${!v:-}" ]; then NOTARY=0; fi
done
if [ -n "$SIGNING" ] && [ "$NOTARY" -ne 1 ]; then
  echo "APPLE_SIGNING_IDENTITY is set but the notarization env (APPLE_ID, APPLE_APP_PASSWORD, APPLE_TEAM_ID) is incomplete" >&2
  exit 1
fi
if [ -z "$SIGNING" ] && [ "$NOTARY" -eq 1 ]; then
  echo "notarization env is set but APPLE_SIGNING_IDENTITY is missing" >&2
  exit 1
fi

(cd app && flutter pub get && flutter build macos --release)

APP=app/build/macos/Build/Products/Release/landir_app.app
if [ ! -d "$APP" ]; then
  echo "missing $APP — Flutter moved the macOS build layout?" >&2
  exit 1
fi

if [ -n "$SIGNING" ]; then
  echo "signing with: $SIGNING"
  codesign --deep --force --options runtime --sign "$SIGNING" "$APP"
else
  echo "warning: no Apple signing env — the dmg is ad-hoc signed;" >&2
  echo "         Gatekeeper shows a notice on first open (right-click → Open)." >&2
fi

rm -f landir-macos.dmg
create-dmg --volname "LANdir" --window-size 520 360 \
  --icon "landir_app.app" 180 170 --app-drop-link 380 170 \
  landir-macos.dmg "$APP"

if [ -n "$SIGNING" ]; then
  xcrun notarytool submit landir-macos.dmg \
    --apple-id "$APPLE_ID" --password "$APPLE_APP_PASSWORD" \
    --team-id "$APPLE_TEAM_ID" --wait
  xcrun stapler staple landir-macos.dmg
fi

echo "macOS dmg written to $(pwd)/landir-macos.dmg"
