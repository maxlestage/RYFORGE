# shellcheck shell=bash
# Configuration: what the app asks for, from its files and its config vars.
#
# Heroku hands the config vars over as files in ENV_DIR (one file per variable). Only
# the ones RYFORGE needs are read, never all of them: `rythme check` and `rythme
# install` see no secret they do not use.
#
#   RYTHME_VERSION        the version of Rythme: `latest` (default), `1.2.0`, `v1.2.0`;
#                         a `.rythme-version` file at the root says the same, and the
#                         config var wins
#   RYTHME_DOWNLOAD_URL   where the releases of Rythme are downloaded from (a mirror)
#   RYTHME_LANG           the language of the messages of Rythme in the build log
#   RYFORGE_CHECK         `0` skips `rythme check` (default `1`)
#   REPOS_TOKEN           a GitHub token that can read private git dependencies

RYFORGE_DEFAULT_DOWNLOAD_URL="https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases"

# The config vars RYFORGE reads from ENV_DIR.
RYFORGE_CONFIG_VARS=(RYTHME_VERSION RYTHME_DOWNLOAD_URL RYTHME_LANG RYFORGE_CHECK REPOS_TOKEN)

# ryforge_read_env ENV_DIR: exports the config vars above that are set.
ryforge_read_env() {
  local env_dir=$1 name value
  [ -n "$env_dir" ] && [ -d "$env_dir" ] || return 0
  for name in "${RYFORGE_CONFIG_VARS[@]}"; do
    if [ -f "$env_dir/$name" ]; then
      value=$(<"$env_dir/$name")
      export "$name=$value"
    fi
  done
}

# Prints the version asked for, normalized: `latest` or `vX.Y.Z`. Fails on anything
# else, which keeps the download address to known shapes.
ryforge_rythme_version() {
  local build_dir=$1 version source
  if [ -n "${RYTHME_VERSION:-}" ]; then
    version=$RYTHME_VERSION
    source="the RYTHME_VERSION config var"
  elif [ -f "$build_dir/.rythme-version" ]; then
    version=$(tr -d ' \t\r\n' < "$build_dir/.rythme-version")
    source=".rythme-version"
  else
    echo latest
    return 0
  fi
  case "$version" in
    "" | latest | stable)
      echo latest
      return 0
      ;;
  esac
  if [[ ! ${version#v} =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    ryforge_fail "\"$version\" in $source is not a version of Rythme" \
      "Write three numbers, like 1.2.0, or latest."
  fi
  echo "v${version#v}"
}

# Prints where the releases are downloaded from, without a final slash.
ryforge_download_url() {
  local url=${RYTHME_DOWNLOAD_URL:-$RYFORGE_DEFAULT_DOWNLOAD_URL}
  case "$url" in
    https://* | file://*) ;;
    http://*) ryforge_warn "RYTHME_DOWNLOAD_URL is not https: the download is not encrypted." ;;
    *) ryforge_fail "RYTHME_DOWNLOAD_URL must start with https://, not \"$url\"" ;;
  esac
  echo "${url%/}"
}

# Gives git a GitHub token for private git dependencies, through a credential helper:
# the token stays out of every URL, of rythme.lock and of the log.
ryforge_git_credentials() {
  if [ -n "${REPOS_TOKEN:-}" ]; then
    # shellcheck disable=SC2016 # git's shell expands $1 and $REPOS_TOKEN, not this one
    export GIT_CONFIG_COUNT=1 \
      GIT_CONFIG_KEY_0=credential.https://github.com.helper \
      GIT_CONFIG_VALUE_0='!f() { test "$1" = get && echo username=x-access-token && echo "password=$REPOS_TOKEN"; }; f'
    ryforge_info "REPOS_TOKEN set: private GitHub dependencies can be read"
  fi
}
