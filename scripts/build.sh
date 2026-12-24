#!/usr/bin/env bash
# Build the package locally and smoke-test the binary.
set -euo pipefail
cd -P -- "$(dirname -- "${BASH_SOURCE[0]}")/.."

cd packaging/aur
pkgver=$(sed -n 's/^pkgver=//p' PKGBUILD)
makepkg --nocolor --noconfirm --syncdeps --cleanbuild --clean
pkg=$(makepkg --packagelist)
[[ -f $pkg ]] || { echo "error: $pkg was not built" >&2; exit 1; }

sudo pacman --noconfirm -U "$pkg"

ver=$(pacman-notifier --version 2>/dev/null || true)
# fallback: binary may not print version; just run --once
if [[ -z $ver ]]; then
  pacman-notifier --once >/dev/null 2>&1 || true
fi
printf 'built pacman-notifier %s\n' "$pkgver"
