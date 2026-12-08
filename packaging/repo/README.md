# Stable package repository (Cloudflare R2)

The stable repo is a static tree in R2, served by a passthrough Worker (later by
a custom domain). GitHub Releases stay the WIP channel; this tree only ever
contains versions that were explicitly promoted.

## Layout

```
pool/<version>/aztek_<version>-1_ubuntu24.04_amd64.deb
pool/<version>/aztek_<version>-1_ubuntu26.04_amd64.deb
el/8/Packages/aztek-<version>-1.el8.x86_64.rpm
el/9/Packages/aztek-<version>-1.el9.x86_64.rpm
el/10/Packages/aztek-<version>-1.el9.x86_64.rpm
dists/noble/{Release,InRelease,Release.gpg,main/binary-amd64/Packages*}
dists/resolute/{Release,InRelease,Release.gpg,main/binary-amd64/Packages*}
el/8/repodata/...
el/9/repodata/...
el/10/repodata/...
arch/x86_64/aztek-<version>-1-x86_64.pkg.tar.zst
arch/x86_64/aztek-<version>-1-x86_64.pkg.tar.zst.sig
arch/x86_64/{aztek.db,aztek.files}{,.tar.gz,.sig}
arch/aarch64/aztek-<version>-1-aarch64.pkg.tar.zst
arch/aarch64/aztek-<version>-1-aarch64.pkg.tar.zst.sig
arch/aarch64/{aztek.db,aztek.files}{,.tar.gz,.sig}
aztek.gpg
manifest.json
```

`arch/` holds one pacman repository per architecture. R2 has no symlinks, so each database is stored twice: as
`aztek.db.tar.gz` and as the `aztek.db` name pacman asks for.

`el/10` carries the el9 build: it runs unchanged on EL10, and a release that
ships a native `el10` RPM is used for that tree instead.

`manifest.json` is the source of truth: `order` lists the stored versions
newest first, and `versions` maps each version to its package keys. It is what
makes the "is this release newer?" check and pruning possible.

## Promotion

`.github/workflows/promote.yml` runs every **Wednesday at 06:09 UTC** (and on
demand). `publish.sh`:

1. picks the newest `v*` GitHub Release (or the tag given to a manual run);
2. reads `manifest.json` from R2 and exits if the release is not newer;
3. downloads the packages, signs the RPMs and Arch packages, stages them with
   the previous version already in R2;
4. regenerates the apt, dnf and pacman indexes and signs them;
5. uploads packages, then indexes, then the manifest;
6. deletes the version that fell out of the two-version window.

Ordering matters: indexes are uploaded after the packages they reference, and
old packages are deleted after the index no longer mentions them.

## Repository settings

Secrets:

- `R2_ACCOUNT_ID`
- `R2_ACCESS_KEY_ID`
- `R2_SECRET_ACCESS_KEY`
- `REPO_GPG_PRIVATE_KEY` — armored private key
- `REPO_GPG_PASSPHRASE` — only if the key has one (apt signing; RPM signing
  assumes a passphrase-less key)

Variables:

- `R2_BUCKET` — e.g. `aztek-release`
- `REPO_GPG_KEY_ID` — key id or full fingerprint

## Signing key

```sh
gpg --quick-generate-key "Aztek Packages <packages@aztek.invalid>" rsa4096 sign never
gpg --armor --export-secret-keys <fingerprint>   # REPO_GPG_PRIVATE_KEY
gpg --armor --export <fingerprint>               # public key, also uploaded as aztek.gpg
```

Keep the private key only in the secret. Losing it means every user has to
re-import a new key.

## Worker

`worker/` is the source of the deployed Worker (binding `REPO` → bucket). It is
a pure passthrough, so replacing it later with an R2 custom domain changes only
the hostname. Deploy with Wrangler, or paste `worker/src/index.js` into the
dashboard.

## User install

Debian/Ubuntu (replace `HOST` and the suite):

```sh
curl -fsSL https://HOST/aztek.gpg | gpg --dearmor | sudo tee /usr/share/keyrings/aztek.gpg >/dev/null
echo "deb [signed-by=/usr/share/keyrings/aztek.gpg] https://HOST/ noble main" \
  | sudo tee /etc/apt/sources.list.d/aztek.list
sudo apt update && sudo apt install aztek
```

AlmaLinux, Rocky Linux or RHEL 8, 9 or 10 (use `el/8`, `el/9` or `el/10`):

```sh
sudo rpm --import https://HOST/aztek.gpg
EL=$(rpm -E %rhel)
sudo tee /etc/yum.repos.d/aztek.repo >/dev/null <<EOF
[aztek]
name=Aztek
baseurl=https://HOST/el/$EL
enabled=1
gpgcheck=1
repo_gpgcheck=1
gpgkey=https://HOST/aztek.gpg
EOF
sudo dnf install aztek
```

Arch Linux and Arch Linux ARM:

```sh
curl -fsSL https://HOST/aztek.gpg | sudo pacman-key --add -
sudo pacman-key --lsign-key 3D863352B08AE34832FE546DBBC12A206539009E
sudo tee /etc/pacman.d/aztek.conf >/dev/null <<'EOF'
[aztek]
SigLevel = Required DatabaseRequired
Server = https://HOST/arch/$arch
EOF
grep -qxF 'Include = /etc/pacman.d/aztek.conf' /etc/pacman.conf ||
  echo 'Include = /etc/pacman.d/aztek.conf' | sudo tee -a /etc/pacman.conf
sudo pacman -Syu aztek
```

The key id is `REPO_GPG_KEY_ID`; `$arch` is `x86_64` or `aarch64`.

## Notes

- Metadata is cached for 60s (`dists/`, `repodata/`, `arch/*.db`), packages forever.
- The Worker does not edge-cache responses by default; add the Cache API if R2
  reads become a cost. Direct R2 custom domain caching is the simpler upgrade.
- `repo_gpgcheck=1` uses the signed `repomd.xml.asc`; RPM packages are also
  signed, so `gpgcheck=1` works without `--nogpgcheck`.
