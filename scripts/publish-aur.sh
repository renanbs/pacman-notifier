#!/usr/bin/env bash
# Push packaging/aur/PKGBUILD + .SRCINFO to the AUR package base.
set -euo pipefail
cd -P -- "$(dirname -- "${BASH_SOURCE[0]}")/.."

aur_dir="packaging/aur"
[[ -f $aur_dir/PKGBUILD ]] || { echo "error: $aur_dir/PKGBUILD not found" >&2; exit 1; }
[[ -f $aur_dir/.SRCINFO ]] || { echo "error: $aur_dir/.SRCINFO not found" >&2; exit 1; }

if [[ -z ${AUR_SSH_PRIVATE_KEY:-} ]]; then
  echo '::notice::AUR_SSH_PRIVATE_KEY is not set; skipping the AUR push'
  exit 0
fi

pkgbase=$(sed -n 's/^pkgbase=//p' "$aur_dir/PKGBUILD")
[[ -n $pkgbase ]] || pkgbase=$(sed -n 's/^pkgname=//p' "$aur_dir/PKGBUILD")
pkgver=$(sed -n 's/^pkgver=//p' "$aur_dir/PKGBUILD")
[[ -n $pkgbase && -n $pkgver ]] || { echo 'error: cannot read pkgbase/pkgver' >&2; exit 1; }

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
printf '%s\n' "$AUR_SSH_PRIVATE_KEY" >"$tmp/id"
chmod 600 "$tmp/id"
known_hosts="$tmp/known_hosts"
export GIT_SSH_COMMAND="ssh -i \"$tmp/id\" -o IdentitiesOnly=yes -o StrictHostKeyChecking=yes -o UserKnownHostsFile=\"$known_hosts\""

bash scripts/check-aur.sh "$tmp/id" "$known_hosts"

git -c advice.defaultBranchName=false -c init.defaultBranch=master \
  clone --quiet "ssh://aur@aur.archlinux.org/${pkgbase}.git" "$tmp/aur"

install -m644 "$aur_dir/PKGBUILD" "$aur_dir/.SRCINFO" "$tmp/aur/"
git -C "$tmp/aur" add PKGBUILD .SRCINFO
if git -C "$tmp/aur" rev-parse --verify -q HEAD >/dev/null; then
  if git -C "$tmp/aur" diff --cached --quiet; then
    echo "${pkgbase} is already at ${pkgver}"
    exit 0
  fi
  message="update to ${pkgver}"
else
  message="initial upload: ${pkgver}"
fi

git -C "$tmp/aur" -c user.name='aur-updater' -c user.email='aur-updater@localhost' \
  commit --quiet -m "$message"
git -C "$tmp/aur" push --quiet origin HEAD:master
echo "published ${pkgbase} ${pkgver} to the AUR"
