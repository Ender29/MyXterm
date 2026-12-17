#!/usr/bin/env bash
# Interface size (issue #347): what the compiler cannot check about crates/ui-scale, the GPUI platform decorator.
#
#   scripts/vendor/gpui_ui_scale.sh check    CI: fail when GPUI's Window starts calling another PlatformWindow method
#   scripts/vendor/gpui_ui_scale.sh update   rewrite the list after reviewing the decorator against the new calls
#
# `clippy::missing_trait_methods` (denied in crates/ui-scale) proves every trait method is forwarded. It cannot see
# *how GPUI uses them*: if a GPUI bump starts reading, say, `bounds()` or `display()` for layout, the decorator's unit
# table (OS px vs layout px, docs/design/UI_SCALE.md §4.2) must be re-read. So the names of the `platform_window.*`
# methods called in gpui/src/window.rs at the pinned revision are kept in crates/ui-scale/GPUI_WINDOW_CALLS.txt, and
# any change fails here. Also checks that crates/ui-scale pins the same gpui revision as the app.
# Needs: cargo (dependencies fetched), python3, perl.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
list="$root/crates/ui-scale/GPUI_WINDOW_CALLS.txt"
die() { echo "gpui_ui_scale.sh: $*" >&2; exit 1; }

app_rev="$(grep -o 'zed-industries/zed", rev = "[0-9a-f]*"' "$root/apps/desktop/Cargo.toml" | sed 's/.*rev = "\(.*\)"/\1/' | sort -u)"
crate_rev="$(grep -o 'zed-industries/zed", rev = "[0-9a-f]*"' "$root/crates/ui-scale/Cargo.toml" | sed 's/.*rev = "\(.*\)"/\1/' | sort -u)"
[ "$app_rev" = "$crate_rev" ] || die "crates/ui-scale pins gpui at '$crate_rev', the app at '$app_rev'"

manifest="$(cargo metadata --format-version 1 --locked --manifest-path "$root/crates/ui-scale/Cargo.toml" |
  python3 -c 'import json,sys; print(next(p["manifest_path"] for p in json.load(sys.stdin)["packages"] if p["name"] == "gpui"))')"
src="$(dirname "$manifest")/src/window.rs"
[ -f "$src" ] || die "no $src"
calls="$(perl -0777 -ne 'while (/platform_window\s*\.\s*([a-z_0-9]+)/g) { print "$1\n" }' "$src" | sort -u)"

case "${1:-}" in
  check)
    [ -f "$list" ] || die "crates/ui-scale/GPUI_WINDOW_CALLS.txt is missing"
    if ! diff <(grep -v '^#' "$list") <(printf '%s\n' "$calls") >&2; then
      die "gpui's Window calls other PlatformWindow methods than crates/ui-scale was reviewed against (diff above: < reviewed, > now). Check each new one against the unit table in crates/ui-scale/src/window.rs, then run: scripts/vendor/gpui_ui_scale.sh update"
    fi
    echo "gpui Window -> PlatformWindow calls ($(printf '%s\n' "$calls" | wc -l | tr -d ' ')) as reviewed for crates/ui-scale: OK"
    ;;
  update)
    {
      echo "# PlatformWindow methods that gpui/src/window.rs calls at gpui $app_rev (scripts/vendor/gpui_ui_scale.sh)."
      printf '%s\n' "$calls"
    } >"$list"
    echo "wrote crates/ui-scale/GPUI_WINDOW_CALLS.txt"
    ;;
  *)
    sed -n '2,12p' "$0"
    exit 2
    ;;
esac
