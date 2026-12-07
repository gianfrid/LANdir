#!/usr/bin/env bash
# Dev helper: reclaim disk space by deleting compilation caches.
#
# Everything removed here is gitignored and rebuilt by the next `cargo build` /
# `flutter build` / test run, so the only cost is rebuild time. uploads/ is
# never touched: it holds test assets that are not regenerable.
#
# Usage: scripts/clean-caches.sh [options]
#
# With no target flag, every in-repo cache is cleaned.
#   --rust               target/ (Rust)
#   --rust-debug-only    only target/debug, keeping the release/musl cache
#   --flutter            app/build/, app/.dart_tool/, platform ephemeral dirs,
#                        app/android/.gradle/
#   --python             __pycache__/ and *.pyc
#   --gradle             ~/.gradle/caches (global, shared with other projects)
#   --dry-run            report what would be removed, delete nothing
#   -h, --help
set -euo pipefail

REPO=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$REPO"

DRY_RUN=0
RUST=0
RUST_DEBUG_ONLY=0
FLUTTER=0
PYTHON=0
GRADLE=0
TOTAL_KB=0

usage() {
  cat <<'EOF'
Usage: scripts/clean-caches.sh [options]

With no target flag, every in-repo cache is cleaned.
  --rust               target/ (Rust)
  --rust-debug-only    only target/debug, keeping the release/musl cache
  --flutter            app/build/, app/.dart_tool/, platform ephemeral dirs,
                       app/android/.gradle/
  --python             __pycache__/ and *.pyc
  --gradle             ~/.gradle/caches (global, shared with other projects)
  --dry-run            report what would be removed, delete nothing
  -h, --help           this text
EOF
}

while [ $# -gt 0 ]; do
  case $1 in
    --rust) RUST=1 ;;
    --rust-debug-only) RUST=1; RUST_DEBUG_ONLY=1 ;;
    --flutter) FLUTTER=1 ;;
    --python) PYTHON=1 ;;
    --gradle) GRADLE=1 ;;
    --dry-run) DRY_RUN=1 ;;
    -h|--help) usage; exit 0 ;;
    *) echo "clean-caches: unknown option '$1' (try --help)" >&2; exit 2 ;;
  esac
  shift
done

# No target chosen: clean everything inside the repo.
if [ $((RUST + FLUTTER + PYTHON + GRADLE)) -eq 0 ]; then
  RUST=1; FLUTTER=1; PYTHON=1
fi

kb_of() { du -sk "$@" 2>/dev/null | awk '{s += $1} END {print s + 0}'; }

human() {
  awk -v k="${1:-0}" 'BEGIN {
    n = split("KiB MiB GiB TiB", unit, " ")
    v = k; i = 0
    while (v >= 1024 && i < n) { v /= 1024; i++ }
    if (i == 0) printf "%d KiB", v
    else printf "%.1f %s", v, unit[i + 1]
  }'
}

# drop <label> <path>...
# Prints and removes a group of paths as one line, e.g. "flutter  4.5 GiB".
drop() {
  local label=$1; shift
  local paths=() p kb=0 any=0
  for p in "$@"; do
    [ -e "$p" ] || continue
    paths+=("$p")
    kb=$((kb + $(kb_of "$p")))
    any=1
  done
  if [ "$any" -eq 0 ]; then
    printf '  %-10s nothing to clean\n' "$label"
    return 0
  fi
  TOTAL_KB=$((TOTAL_KB + kb))
  if [ "$DRY_RUN" -eq 1 ]; then
    printf '  %-10s %10s  would remove %s\n' \
      "$label" "$(human "$kb")" "$(short "$@")"
  else
    printf '  %-10s %10s  removed %s\n' \
      "$label" "$(human "$kb")" "$(short "$@")"
    rm -rf -- "${paths[@]}"
  fi
}

# Space-separated, repo-relative paths for display (long lists get truncated).
short() {
  local out='' p n=0
  for p in "$@"; do
    [ -e "$p" ] || continue
    [ "$n" -ge 3 ] && { out+=" …"; break; }
    out+="${out:+ }${p#"$REPO"/}"
    n=$((n + 1))
  done
  printf '%s' "$out"
}

if [ "$DRY_RUN" -eq 1 ]; then
  echo "landir cache cleanup (dry run)"
else
  echo "landir cache cleanup"
fi

if [ "$RUST" -eq 1 ]; then
  if [ "$RUST_DEBUG_ONLY" -eq 1 ]; then
    drop rust-debug "$REPO/target/debug"
  else
    drop rust "$REPO/target"
  fi
fi

if [ "$FLUTTER" -eq 1 ]; then
  ephemeral=()
  for d in "$REPO"/app/*/flutter/ephemeral "$REPO"/app/*/Flutter/ephemeral; do
    [ -d "$d" ] && ephemeral+=("$d")
  done
  drop flutter "$REPO/app/build" "$REPO/app/.dart_tool" \
    "$REPO/app/android/.gradle" ${ephemeral[@]+"${ephemeral[@]}"}
fi

if [ "$PYTHON" -eq 1 ]; then
  py=()
  while IFS= read -r d; do py+=("$d"); done < <(
    find "$REPO" -name __pycache__ -type d -prune \
      -not -path "$REPO/app/*" -not -path "$REPO/target/*" 2>/dev/null
  )
  while IFS= read -r f; do py+=("$f"); done < <(
    # *.pyc inside a __pycache__ dir goes away with the dir; only stray ones here.
    find "$REPO" -name '*.pyc' -type f -not -path '*/__pycache__/*' \
      -not -path "$REPO/app/*" -not -path "$REPO/target/*" 2>/dev/null
  )
  drop python ${py[@]+"${py[@]}"}
fi

if [ "$GRADLE" -eq 1 ]; then
  # Outside the repo and shared with every other Android/Gradle project on
  # this machine, hence opt-in only. Caches are re-downloaded on next build.
  drop gradle "$HOME/.gradle/caches"
fi

if [ "$TOTAL_KB" -eq 0 ]; then
  echo "nothing to reclaim"
elif [ "$DRY_RUN" -eq 1 ]; then
  echo "$(human "$TOTAL_KB") would be freed (re-run without --dry-run)"
else
  echo "$(human "$TOTAL_KB") freed"
fi
