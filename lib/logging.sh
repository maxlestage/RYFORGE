# shellcheck shell=bash
# Logging: the build log in the shape Heroku shows it.
#
#   ryforge_step   "-----> A step"
#   ryforge_info   "       a detail"
#   ryforge_warn   " !     Warning: ..." on the error output
#   ryforge_fail   " !     Error: ..." on the error output, then the build stops
#
# Every step prints the time it took when the next one starts (and at the end), so
# a slow build says where the time went.

RYFORGE_STEP_NAME=""
RYFORGE_STEP_START=0

ryforge_step() {
  ryforge_step_done
  RYFORGE_STEP_NAME=$1
  RYFORGE_STEP_START=$SECONDS
  echo "-----> $*"
}

# Closes the current step: its duration, when it took a second or more.
ryforge_step_done() {
  if [ -n "$RYFORGE_STEP_NAME" ]; then
    local took=$((SECONDS - RYFORGE_STEP_START))
    if [ "$took" -ge 1 ]; then
      echo "       (${took}s)"
    fi
  fi
  RYFORGE_STEP_NAME=""
}

ryforge_info() {
  local line
  for line in "$@"; do
    echo "       $line"
  done
}

# Indents the output of a command under the current step.
ryforge_indent() {
  sed -u 's/^/       /'
}

ryforge_warn() {
  local line
  echo " !     Warning: $1" >&2
  shift
  for line in "$@"; do
    echo " !     $line" >&2
  done
}

# ryforge_fail "What went wrong" "How to fix it" ...: the build stops.
ryforge_fail() {
  local line
  echo >&2
  echo " !     Error: $1" >&2
  shift
  for line in "$@"; do
    echo " !     $line" >&2
  done
  echo >&2
  exit 1
}
