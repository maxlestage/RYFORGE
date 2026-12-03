# shellcheck shell=bash
# Compiler: installs the Rythme interpreter the app asks for, from its ready-made
# releases (the ones install.sh uses), checked against their SHA-256 checksums.
#
# The releases live at DOWNLOAD_URL/<vX.Y.Z or latest>/: rythme-linux-<arch>.tar.gz
# and SHA256SUMS. The interpreter is kept in the build cache under its checksum:
#
#   CACHE_DIR/ryforge/rythme/<sha256>/rythme     the program
#   CACHE_DIR/ryforge/rythme/<version>.sha256    the checksum last seen for a version
#
# so a build downloads only SHA256SUMS (a few hundred bytes) when nothing changed, and
# picks up a new `latest` as soon as it is released. When the releases cannot be
# reached, the interpreter cached for that version is used, with a warning.

# The name of the archive for this machine.
ryforge_asset() {
  local arch
  case "$(uname -m)" in
    x86_64 | amd64) arch=x86_64 ;;
    aarch64 | arm64) arch=arm64 ;;
    *) ryforge_fail "no ready-made Rythme for the processor $(uname -m)" \
      "Rythme publishes programs for x86_64 and arm64 (aarch64) Linux." ;;
  esac
  echo "rythme-linux-$arch.tar.gz"
}

# ryforge_download URL FILE
ryforge_download() {
  curl -fsSL --retry 3 --retry-delay 2 --connect-timeout 15 --max-time 300 -o "$2" "$1"
}

ryforge_sha256() {
  sha256sum "$1" | awk '{print $1}'
}

# ryforge_install_rythme VERSION CACHE_DIR DEST_BIN_DIR
# VERSION is `latest` or `vX.Y.Z`. Installs DEST_BIN_DIR/rythme.
ryforge_install_rythme() {
  local version=$1 cache=$2/ryforge/rythme dest=$3
  local base asset tmp expected="" remembered=""
  base=$(ryforge_download_url)
  asset=$(ryforge_asset)
  mkdir -p "$cache" "$dest"
  # RYFORGE_TMP is removed when the build ends (bin/compile).
  tmp=$(mktemp -d "${RYFORGE_TMP:-${TMPDIR:-/tmp}}/rythme.XXXXXX")

  [ -f "$cache/$version.sha256" ] && remembered=$(<"$cache/$version.sha256")

  local fetched=0
  ryforge_download "$base/$version/SHA256SUMS" "$tmp/SHA256SUMS" || fetched=$?
  if [ "$fetched" -eq 0 ]; then
    expected=$(awk -v f="$asset" '$2 == f || $2 == "*" f {print $1; exit}' "$tmp/SHA256SUMS")
    if [ -z "$expected" ]; then
      ryforge_fail "$asset is not in the checksums of Rythme $version" \
        "This release has no program for this machine; choose another version with RYTHME_VERSION."
    fi
    if [[ ! $expected =~ ^[0-9a-f]{64}$ ]]; then
      ryforge_fail "the checksum of $asset in $base/$version/SHA256SUMS is not a SHA-256"
    fi
  elif [ "$fetched" -eq 22 ] && [ "$version" != latest ]; then
    # curl's 22: the server answered, with an error (404): no such release.
    ryforge_fail "there is no Rythme $version ($base/$version/SHA256SUMS)" \
      "Check the version in .rythme-version or RYTHME_VERSION: the releases are listed" \
      "on GitHub (maxlestage/Rythme), or write latest."
  elif [ -n "$remembered" ] && [ -x "$cache/$remembered/rythme" ]; then
    ryforge_warn "could not reach $base/$version/SHA256SUMS" \
      "The Rythme $version kept by the last build is used instead."
    expected=$remembered
  else
    ryforge_fail "Rythme $version could not be downloaded ($base/$version/SHA256SUMS)" \
      "The releases did not answer: try the build again in a moment," \
      "or set RYTHME_DOWNLOAD_URL to a mirror."
  fi

  # The interpreter of that checksum, from the cache if it is there and intact.
  if [ -x "$cache/$expected/rythme" ] && [ -f "$cache/$expected/rythme.sha256" ] &&
    [ "$(ryforge_sha256 "$cache/$expected/rythme")" = "$(<"$cache/$expected/rythme.sha256")" ]; then
    ryforge_info "Using the cached $asset"
  else
    ryforge_info "Downloading $asset ($version)"
    if ! ryforge_download "$base/$version/$asset" "$tmp/$asset"; then
      ryforge_fail "could not download $base/$version/$asset" \
        "Try the build again in a moment, or set RYTHME_DOWNLOAD_URL to a mirror."
    fi
    local actual
    actual=$(ryforge_sha256 "$tmp/$asset")
    if [ "$actual" != "$expected" ]; then
      ryforge_fail "the SHA-256 checksum of $asset is wrong" \
        "expected $expected" \
        "got      $actual" \
        "The download was damaged or changed on the way: nothing was installed."
    fi
    ryforge_info "Checksum verified (SHA-256)"
    mkdir -p "$tmp/out"
    tar -xzf "$tmp/$asset" -C "$tmp/out" || ryforge_fail "could not extract $asset"
    [ -f "$tmp/out/rythme" ] || ryforge_fail "$asset does not contain the rythme program"
    chmod 755 "$tmp/out/rythme"
    # Only the interpreter of this checksum stays in the cache.
    find "$cache" -mindepth 1 -maxdepth 1 -type d -exec rm -rf {} +
    mkdir -p "$cache/$expected"
    cp "$tmp/out/rythme" "$cache/$expected/rythme"
    ryforge_sha256 "$cache/$expected/rythme" > "$cache/$expected/rythme.sha256"
  fi
  echo "$expected" > "$cache/$version.sha256"

  cp "$cache/$expected/rythme" "$dest/rythme"
  chmod 755 "$dest/rythme"

  # The interpreter must start, and be the version asked for.
  local reported
  if ! reported=$("$dest/rythme" --version 2>&1); then
    ryforge_fail "the Rythme interpreter does not start on this stack" "$reported"
  fi
  # `rythme --version` prints `rythme X.Y.Z`: the whole version must match.
  if [ "$version" != latest ] && [[ " $reported " != *" ${version#v} "* ]]; then
    ryforge_fail "Rythme $version was asked for, but the release says: $reported"
  fi
  # shellcheck disable=SC2034 # shown by bin/compile
  RYFORGE_RYTHME_REPORTED=$reported
  rm -rf "$tmp"
}
