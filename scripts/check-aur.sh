#!/usr/bin/env bash
# Report whether the AUR accepts our SSH key.
set -euo pipefail
cd -P -- "$(dirname -- "${BASH_SOURCE[0]}")/.."

key=${1:-}
if [[ -z $key ]]; then
  if [[ -z ${AUR_SSH_PRIVATE_KEY:-} ]]; then
    echo '::notice::AUR_SSH_PRIVATE_KEY is not set; the AUR push is disabled'
    exit 0
  fi
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT
  printf '%s\n' "$AUR_SSH_PRIVATE_KEY" >"$tmp/id"
  chmod 600 "$tmp/id"
  key=$tmp/id
fi

known_hosts=${2:-"${key}.known_hosts"}
expected_fingerprint='SHA256:RFzBCUItH9LZS0cKB5UE6ceAYhBD5C8GeOBip8Z11+4'
if ! ssh-keyscan -T 15 -t ed25519 aur.archlinux.org >"$known_hosts"; then
  echo '::error::Could not retrieve the AUR SSH host key' >&2
  exit 1
fi

fingerprints=$(ssh-keygen -lf "$known_hosts" -E sha256 | awk '{print $2}' | sort -u)
if [[ $fingerprints != "$expected_fingerprint" ]]; then
  printf '::error::AUR SSH host-key fingerprint mismatch: %s\n' "${fingerprints:-no key returned}" >&2
  exit 1
fi

greeting=$(ssh -T -o BatchMode=yes -o IdentitiesOnly=yes -o ConnectTimeout=15 \
  -i "$key" -o StrictHostKeyChecking=yes -o UserKnownHostsFile="$known_hosts" \
  aur@aur.archlinux.org 2>&1 || true)
if [[ $greeting == *'Welcome to AUR'* ]]; then
  printf '%s\n' "$greeting" | grep -m1 'Welcome to AUR'
  exit 0
fi
printf '::error::AUR rejected the private key\n%s\n' "$greeting" >&2
exit 1
