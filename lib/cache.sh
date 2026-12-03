# shellcheck shell=bash
# Cache: what one build keeps for the next, in Heroku's build cache (CACHE_DIR).
#
#   CACHE_DIR/ryforge/stack      the stack of the last build: another stack, empty cache
#   CACHE_DIR/ryforge/rythme/    the interpreter, under its checksum (lib/compiler.sh)
#   CACHE_DIR/ryforge/home/      RYTHME_HOME: the packages downloaded by `rythme install`,
#                                with their git history, so they are not downloaded again
#
# The cache can be emptied at any time (heroku builds:cache:purge): the next build only
# takes longer.

# ryforge_cache_prepare CACHE_DIR: empties the cache made on another stack.
ryforge_cache_prepare() {
  local cache=$1/ryforge stack=${STACK:-unknown}
  mkdir -p "$cache"
  if [ -f "$cache/stack" ] && [ "$(<"$cache/stack")" != "$stack" ]; then
    ryforge_info "The stack changed ($(<"$cache/stack") → $stack): the cache is cleared"
    rm -rf "$cache"
    mkdir -p "$cache"
  fi
  echo "$stack" > "$cache/stack"
}

# ryforge_cache_restore_home CACHE_DIR RYTHME_HOME
ryforge_cache_restore_home() {
  local saved=$1/ryforge/home home=$2
  if [ -d "$saved" ]; then
    mkdir -p "$home"
    cp -a "$saved/." "$home/"
    ryforge_info "Packages restored from the cache"
  fi
}

# ryforge_cache_save_home CACHE_DIR RYTHME_HOME: keeps the packages, without the API
# tokens of `rythme login` if there were any.
ryforge_cache_save_home() {
  local saved=$1/ryforge/home home=$2
  rm -rf "$saved"
  [ -d "$home" ] || return 0
  mkdir -p "$saved"
  cp -a "$home/." "$saved/"
  rm -f "$saved/credentials.toml"
}
