#!/usr/bin/env bash
# Promote the newest GitHub Release into the stable package repository on R2.
#
# Runs on a Wednesday schedule (see .github/workflows/promote.yml). It does
# nothing unless the release version is newer than the newest version already
# stored, and it keeps only the newest two versions in the repository.
#
# Required environment:
#   R2_ACCOUNT_ID          Cloudflare account id (S3 endpoint host)
#   R2_BUCKET              bucket name
#   R2_ACCESS_KEY_ID       R2 S3 token
#   R2_SECRET_ACCESS_KEY   R2 S3 token
#   REPO_GPG_KEY_ID        signing key id/fingerprint
# Optional:
#   REPO_GPG_PRIVATE_KEY   armored private key (imported if set)
#   REPO_GPG_PASSPHRASE    passphrase for apt signing
#   TAG                    release tag to promote (default: newest v*)
#   FORCE=1                re-publish TAG even when it is the stored version
set -euo pipefail

log() { printf '\n==> %s\n' "$*"; }
die() { printf '\nerror: %s\n' "$*" >&2; exit 1; }

: "${R2_ACCOUNT_ID:?R2_ACCOUNT_ID is required}"
: "${R2_BUCKET:?R2_BUCKET is required}"
: "${R2_ACCESS_KEY_ID:?R2_ACCESS_KEY_ID is required}"
: "${R2_SECRET_ACCESS_KEY:?R2_SECRET_ACCESS_KEY is required}"
: "${REPO_GPG_KEY_ID:?REPO_GPG_KEY_ID is required}"

export AWS_ACCESS_KEY_ID="$R2_ACCESS_KEY_ID"
export AWS_SECRET_ACCESS_KEY="$R2_SECRET_ACCESS_KEY"
export AWS_DEFAULT_REGION=auto
S3=(aws --endpoint-url "https://${R2_ACCOUNT_ID}.r2.cloudflarestorage.com" s3)

# R2 occasionally fails a multipart upload partway through. A fresh attempt is safe: every key is written in full.
s3_upload() {
  local attempt
  for attempt in 1 2 3; do
    "${S3[@]}" "$@" && return 0
    log "S3 command failed (attempt $attempt/3)"
    sleep $((attempt * 5))
  done
  return 1
}

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT

version_gt() {
  [ "$1" != "$2" ] && [ "$(printf '%s\n%s\n' "$1" "$2" | sort -V | tail -n1)" = "$1" ]
}

# ---------------------------------------------------------------- signing key
if [ -n "${REPO_GPG_PRIVATE_KEY:-}" ]; then
  log "importing signing key"
  printf '%s' "$REPO_GPG_PRIVATE_KEY" | gpg --batch --import
fi

GPG=(gpg --batch --yes --local-user "$REPO_GPG_KEY_ID")
if [ -n "${REPO_GPG_PASSPHRASE:-}" ]; then
  GPG+=(--pinentry-mode loopback --passphrase "$REPO_GPG_PASSPHRASE")
fi

# -------------------------------------------------------------------- release
if [ -n "${TAG:-}" ]; then
  [[ "$TAG" == v* ]] || TAG="v$TAG"
else
  TAG=$(gh release list --limit 200 --exclude-drafts --json tagName \
    --jq '.[].tagName' | grep -E '^v[0-9]' | sort -V | tail -n1)
fi
[ -n "$TAG" ] || die "no GitHub release found"
VERSION="${TAG#v}"
log "release $TAG (version $VERSION)"

# ------------------------------------------------------------------- manifest
MANIFEST="$WORK/manifest.json"
if "${S3[@]}" cp "s3://$R2_BUCKET/manifest.json" "$MANIFEST" 2>/dev/null; then
  :
else
  printf '{"order":[],"versions":{}}\n' > "$MANIFEST"
fi
CURRENT=$(jq -r '.order[0] // empty' "$MANIFEST")
if [ -n "$CURRENT" ] && ! version_gt "$VERSION" "$CURRENT"; then
  if [ "${FORCE:-}" != 1 ]; then
    log "stored version $CURRENT is not older than $VERSION; nothing to do"
    exit 0
  fi
  [ "$VERSION" = "$CURRENT" ] ||
    die "cannot force $VERSION: $CURRENT is stored and newer"
  log "forcing a re-publish of $VERSION"
fi

# --------------------------------------------------------------------- assets
IN="$WORK/in"
mkdir -p "$IN"
mapfile -t ASSETS < <(
  gh release view "$TAG" --json assets --jq '.assets[].name' \
    | grep -E '^(aztek_.*ubuntu(24\.04|26\.04).*\.deb|aztek-.*\.el[0-9]+\..*\.rpm|aztek-.*\.pkg\.tar\.zst)$'
)
[ "${#ASSETS[@]}" -ge 4 ] ||
  die "expected at least 4 packages in $TAG, found ${#ASSETS[@]}: ${ASSETS[*]:-none}"
for asset in "${ASSETS[@]}"; do
  gh release download "$TAG" --pattern "$asset" --dir "$IN"
done

DEB_NOBLE=$(find "$IN" -name '*ubuntu24.04*.deb' -print -quit)
DEB_RESOLUTE=$(find "$IN" -name '*ubuntu26.04*.deb' -print -quit)
RPM_EL8=$(find "$IN" -name '*.el8.*.rpm' -print -quit)
RPM_EL9=$(find "$IN" -name '*.el9.*.rpm' -print -quit)
for f in "$DEB_NOBLE" "$DEB_RESOLUTE" "$RPM_EL8" "$RPM_EL9"; do
  [ -n "$f" ] && [ -f "$f" ] || die "a package is missing from $TAG"
done
# An EL10 build runs on EL10 and later, and so does the EL9 one: serve el/9 to EL10 until a release carries its own.
RPM_EL10=$(find "$IN" -name '*.el10.*.rpm' -print -quit)
[ -n "$RPM_EL10" ] || RPM_EL10=$RPM_EL9

# Arch Linux is the one package manager whose repository index is built per architecture. x86_64 is required; the ARM
# package is added when the release has one.
ARCH_X86=$(find "$IN" -name '*-x86_64.pkg.tar.zst' -print -quit)
ARCH_ARM=$(find "$IN" -name '*-aarch64.pkg.tar.zst' -print -quit)
[ -n "$ARCH_X86" ] || die "no x86_64 Arch package in $TAG"

# rpm --addsign has no way to pass a passphrase, but it signs through gpg-agent. A first signature with the passphrase
# caches it in the agent, so the rpm calls below do not try to prompt.
if [ -n "${REPO_GPG_PASSPHRASE:-}" ]; then
  log "unlocking signing key"
  printf 'aztek\n' | "${GPG[@]}" --detach-sign -o /dev/null ||
    die "cannot unlock the signing key"
fi

# Ubuntu's rpm is built to call /usr/bin/gpg2, which does not exist there; point it at gpg.
GPG_BIN=$(command -v gpg)
log "signing RPMs"
for rpmfile in $(printf '%s\n' "$RPM_EL8" "$RPM_EL9" "$RPM_EL10" | sort -u); do
  rpm --addsign --define "__gpg $GPG_BIN" --define "_gpg_name $REPO_GPG_KEY_ID" "$rpmfile" >/dev/null
done

log "signing Arch packages"
for pkgfile in "$ARCH_X86" "$ARCH_ARM"; do
  [ -n "$pkgfile" ] || continue
  "${GPG[@]}" --detach-sign --yes "$pkgfile"
done

# ---------------------------------------------------------------------- stage
STAGE="$WORK/stage"
mkdir -p "$STAGE/pool/$VERSION" "$STAGE/el/8/Packages" "$STAGE/el/9/Packages" "$STAGE/el/10/Packages"
cp "$DEB_NOBLE" "$DEB_RESOLUTE" "$STAGE/pool/$VERSION/"
cp "$RPM_EL8" "$STAGE/el/8/Packages/"
cp "$RPM_EL9" "$STAGE/el/9/Packages/"
cp "$RPM_EL10" "$STAGE/el/10/Packages/"
mkdir -p "$STAGE/arch/x86_64" "$STAGE/arch/aarch64"
cp "$ARCH_X86" "$ARCH_X86.sig" "$STAGE/arch/x86_64/"
[ -z "$ARCH_ARM" ] || cp "$ARCH_ARM" "$ARCH_ARM.sig" "$STAGE/arch/aarch64/"

KEEP=("$VERSION")
# The version to carry over: the newest stored one that is not this one (they differ when FORCE re-publishes).
PREV=$(jq -r --arg v "$VERSION" '[.order[] | select(. != $v)][0] // empty' "$MANIFEST")
if [ -n "$PREV" ] && [ "$PREV" != "$VERSION" ]; then
  KEEP+=("$PREV")
  log "fetching previous version $PREV from R2"
  while IFS= read -r key; do
    [ -n "$key" ] || continue
    mkdir -p "$STAGE/$(dirname "$key")"
    "${S3[@]}" cp "s3://$R2_BUCKET/$key" "$STAGE/$key"
    # Carry the Arch package signature over too, so a re-publish can never leave a package without one.
    case "$key" in
      arch/*.pkg.tar.zst) "${S3[@]}" cp "s3://$R2_BUCKET/$key.sig" "$STAGE/$key.sig" 2>/dev/null || true ;;
    esac
  done < <(jq -r --arg v "$PREV" \
    '(.versions[$v].deb // {}), (.versions[$v].rpm // {}), (.versions[$v].arch // {}) | .[]' "$MANIFEST")
fi

# ----------------------------------------------------------------- apt indexes
for codename in noble resolute; do
  case "$codename" in
    noble) glob='*ubuntu24.04*.deb' ;;
    resolute) glob='*ubuntu26.04*.deb' ;;
  esac

  tmp="$WORK/apt-$codename"
  rm -rf "$tmp"
  mkdir -p "$tmp"
  for v in "${KEEP[@]}"; do
    mkdir -p "$tmp/pool/$v"
    cp "$STAGE/pool/$v/"$glob "$tmp/pool/$v/"
  done

  dir="$STAGE/dists/$codename/main/binary-amd64"
  mkdir -p "$dir"
  ( cd "$tmp" && apt-ftparchive packages pool > "$dir/Packages" )
  gzip -9 -c "$dir/Packages" > "$dir/Packages.gz"

  # Generate outside the tree so the empty Release file is not hashed into itself.
  ( cd "$STAGE/dists/$codename" && apt-ftparchive \
      -o APT::FTPArchive::Release::Origin=Aztek \
      -o APT::FTPArchive::Release::Label=Aztek \
      -o APT::FTPArchive::Release::Suite="$codename" \
      -o APT::FTPArchive::Release::Codename="$codename" \
      -o APT::FTPArchive::Release::Architectures=amd64 \
      -o APT::FTPArchive::Release::Components=main \
      release . > "$WORK/Release-$codename" )
  mv "$WORK/Release-$codename" "$STAGE/dists/$codename/Release"

  ( cd "$STAGE/dists/$codename" && "${GPG[@]}" --clearsign -o InRelease Release )
  ( cd "$STAGE/dists/$codename" && "${GPG[@]}" -abs -o Release.gpg Release )
done

# ----------------------------------------------------------------- rpm indexes
for el in 8 9 10; do
  createrepo_c --quiet "$STAGE/el/$el"
  ( cd "$STAGE/el/$el" && "${GPG[@]}" -abs -o repodata/repomd.xml.asc repodata/repomd.xml )
done

# ---------------------------------------------------------------- arch indexes
# repo-add is not packaged for Ubuntu, so fall back to the Arch image the build already uses. The databases are signed
# here rather than with repo-add --sign so that the passphrase handling is the same as everywhere else in this script.
repo_add() {
  local dir=$1
  if command -v repo-add >/dev/null 2>&1; then
    ( cd "$dir" && repo-add -q aztek.db.tar.gz ./*.pkg.tar.zst )
  else
    docker run --rm -v "$dir:/repo:Z" -w /repo "$ARCH_IMAGE" \
      bash -ec 'repo-add -q aztek.db.tar.gz ./*.pkg.tar.zst'
  fi
}
ARCH_IMAGE=${ARCH_IMAGE:-archlinux:base}
for arch in x86_64 aarch64; do
  dir="$STAGE/arch/$arch"
  [ -d "$dir" ] || continue
  compgen -G "$dir/*.pkg.tar.zst" >/dev/null || { rmdir "$dir"; continue; }
  log "indexing Arch Linux $arch"
  repo_add "$dir"
  for db in aztek.db.tar.gz aztek.files.tar.gz; do
    [ -f "$dir/$db" ] || continue
    ( cd "$dir" && "${GPG[@]}" --detach-sign --yes "$db" )
    base=${db%%.tar.gz}
    # R2 has no symlinks: pacman asks for aztek.db, so the same bytes live under both names.
    rm -f "$dir/$base" "$dir/$base.sig"
    cp "$dir/$db" "$dir/$base"
    cp "$dir/$db.sig" "$dir/$base.sig"
  done
done

gpg --armor --export "$REPO_GPG_KEY_ID" > "$STAGE/aztek.gpg"

# ------------------------------------------------------------------- manifest
log "updating manifest"
cp "$MANIFEST" "$WORK/manifest.old.json"
printf '%s\n' "${KEEP[@]}" | sort -Vr > "$WORK/order.txt"
ORDER_JSON=$(jq -R . "$WORK/order.txt" | jq -s .)
ARCH_ARM_KEY=
[ -z "$ARCH_ARM" ] || ARCH_ARM_KEY="arch/aarch64/$(basename "$ARCH_ARM")"
jq --arg v "$VERSION" \
   --arg noble "pool/$VERSION/$(basename "$DEB_NOBLE")" \
   --arg resolute "pool/$VERSION/$(basename "$DEB_RESOLUTE")" \
   --arg el8 "el/8/Packages/$(basename "$RPM_EL8")" \
   --arg el9 "el/9/Packages/$(basename "$RPM_EL9")" \
   --arg el10 "el/10/Packages/$(basename "$RPM_EL10")" \
   --arg archx86 "arch/x86_64/$(basename "$ARCH_X86")" \
   --arg archarm "$ARCH_ARM_KEY" \
   --argjson order "$ORDER_JSON" \
   '.order = $order
    | .versions[$v] = {
        deb: { noble: $noble, resolute: $resolute },
        rpm: { "8": $el8, "9": $el9, "10": $el10 },
        arch: ({ "x86_64": $archx86 }
               + (if $archarm == "" then {} else { "aarch64": $archarm } end))
      }
    | .versions = (.versions | with_entries(select(.key as $k | $order | index($k))))' \
   "$MANIFEST" > "$WORK/manifest.new.json"
mv "$WORK/manifest.new.json" "$MANIFEST"

# --------------------------------------------------------------------- upload
log "uploading packages"
s3_upload sync "$STAGE/pool" "s3://$R2_BUCKET/pool" --only-show-errors
s3_upload sync "$STAGE/el" "s3://$R2_BUCKET/el" --only-show-errors
# Arch packages first, then the databases that point at them.
s3_upload sync "$STAGE/arch" "s3://$R2_BUCKET/arch" --exclude 'aztek.*' --only-show-errors

log "uploading indexes"
s3_upload sync "$STAGE/dists" "s3://$R2_BUCKET/dists" --only-show-errors
s3_upload sync "$STAGE/arch" "s3://$R2_BUCKET/arch" --exclude '*' --include 'aztek.*' --only-show-errors
s3_upload cp "$MANIFEST" "s3://$R2_BUCKET/manifest.json" --only-show-errors
s3_upload cp "$STAGE/aztek.gpg" "s3://$R2_BUCKET/aztek.gpg" --only-show-errors

# ---------------------------------------------------------------------- prune
mapfile -t DROPPED < <(
  jq -r '.order[]' "$WORK/manifest.old.json" |
    grep -vxF -f <(printf '%s\n' "${KEEP[@]}") || true
)
for v in "${DROPPED[@]:-}"; do
  [ -n "$v" ] || continue
  log "pruning $v"
  "${S3[@]}" rm "s3://$R2_BUCKET/pool/$v/" --recursive --only-show-errors || true
  while IFS= read -r key; do
    [ -n "$key" ] || continue
    "${S3[@]}" rm "s3://$R2_BUCKET/$key" --only-show-errors || true
    "${S3[@]}" rm "s3://$R2_BUCKET/$key.sig" --only-show-errors || true
  done < <(jq -r --arg v "$v" '(.versions[$v].rpm // {}), (.versions[$v].arch // {}) | .[]' \
    "$WORK/manifest.old.json")
done

log "done: $VERSION is stable; kept ${KEEP[*]}"
