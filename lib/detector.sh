# shellcheck shell=bash
# Detector: is this a Rythme app, which kind, where does it start, how is it launched.
#
# Two kinds of apps:
#   project   a folder with rythme.toml (from `rythme new`): its program is the
#             `entry` of rythme.toml, src/main.ry by default; launched by `rythme run`
#   files     .ry files at the root, without rythme.toml: the program is main.ry,
#             app.ry, server.ry or web.ry, or the only .ry file there; launched by
#             `rythme FILE`

# ryforge_detect BUILD_DIR: succeeds when the folder holds a Rythme app.
ryforge_detect() {
  local dir=$1
  [ -f "$dir/rythme.toml" ] && return 0
  [ -f "$dir/.rythme-version" ] && return 0
  compgen -G "$dir/*.ry" > /dev/null
}

# Prints `project` or `files`.
ryforge_app_kind() {
  if [ -f "$1/rythme.toml" ]; then echo project; else echo files; fi
}

# Prints a value of the top of rythme.toml (before any section): `name`, `version`,
# `entry`. Every value of rythme.toml is a text in quotes ("..." or '...').
ryforge_manifest_value() {
  local file=$1/rythme.toml key=$2
  awk -v key="$key" '
    /^[[:space:]]*\[/ { exit }
    {
      line = $0
      sub(/^[[:space:]]+/, "", line)
      if (index(line, key) != 1) next
      rest = substr(line, length(key) + 1)
      if (rest !~ /^[[:space:]]*=/) next
      sub(/^[[:space:]]*=[[:space:]]*/, "", rest)
      q = substr(rest, 1, 1)
      if (q != "\"" && q != "'\''") next
      rest = substr(rest, 2)
      end = index(rest, q)
      if (end == 0) next
      print substr(rest, 1, end - 1)
      exit
    }
  ' "$file"
}

# Succeeds when rythme.toml lists at least one dependency.
ryforge_has_dependencies() {
  local file=$1/rythme.toml
  [ -f "$file" ] || return 1
  awk '
    /^[[:space:]]*\[[[:space:]]*dependencies[[:space:]]*\]/ { inside = 1; next }
    /^[[:space:]]*\[/ { inside = 0 }
    inside && /^[[:space:]]*[A-Za-z_][A-Za-z0-9_]*[[:space:]]*=/ { found = 1 }
    END { exit found ? 0 : 1 }
  ' "$file"
}

# Prints the program of the app, relative to BUILD_DIR, or nothing when it cannot be
# told (several .ry files and none with a usual name).
ryforge_entry() {
  local dir=$1 entry candidate
  if [ -f "$dir/rythme.toml" ]; then
    entry=$(ryforge_manifest_value "$dir" entry)
    echo "${entry:-src/main.ry}"
    return 0
  fi
  for candidate in main.ry app.ry server.ry web.ry; do
    if [ -f "$dir/$candidate" ]; then
      echo "$candidate"
      return 0
    fi
  done
  local files=("$dir"/*.ry)
  if [ "${#files[@]}" -eq 1 ] && [ -f "${files[0]}" ]; then
    basename "${files[0]}"
  fi
}

# The Rythme files of the app: the .ry files of the root, src/ and tests/ (and their
# folders), not those of the packages it downloaded nor of RYFORGE's own folders.
ryforge_sources() {
  local dir=$1
  find "$dir" -maxdepth 1 -type f -name '*.ry'
  local sub
  for sub in src tests lib; do
    [ -d "$dir/$sub" ] && find "$dir/$sub" -type f -name '*.ry'
  done
  return 0
}

# ryforge_grep_sources BUILD_DIR PATTERN: succeeds when a Rythme file of the app
# matches the extended regular expression.
ryforge_grep_sources() {
  local dir=$1 pattern=$2 file
  while IFS= read -r file; do
    grep -qE -- "$pattern" "$file" && return 0
  done < <(ryforge_sources "$dir")
  return 1
}

# Succeeds when the app is a web server: one of its files calls `serve`.
ryforge_is_web() {
  ryforge_grep_sources "$1" '(^|[^A-Za-z0-9_.])serve[[:space:]]*\('
}

# Succeeds when the app reads the PORT variable that Heroku gives.
ryforge_reads_port() {
  ryforge_grep_sources "$1" '"PORT"'
}

# Prints the command that starts the app.
ryforge_command() {
  local dir=$1 entry=$2
  if [ -f "$dir/rythme.toml" ]; then
    echo "rythme run"
  else
    echo "rythme $entry"
  fi
}
