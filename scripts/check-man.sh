#!/bin/sh
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# Every program under PREFIX/bin has a manual page under PREFIX/share/man,
# and man has nothing to say about it.
#
# usage: check-man.sh PREFIX

set -eu

prefix=${1:?usage: check-man.sh PREFIX}
status=0

fail() {
  echo "check-man: $1" >&2
  status=1
}

for program in "$prefix"/bin/*; do
  [ -f "$program" ] || { fail "no program in $prefix/bin"; break; }
  name=$(basename "$program")
  page="$prefix/share/man/man1/$name.1"
  if [ ! -s "$page" ]; then
    fail "$name has no manual page at $page"
    continue
  fi
  said=$(LC_ALL=C.UTF-8 MANWIDTH=80 \
    man --warnings -E UTF-8 -l -Tutf8 -Z "$page" 2>&1 >/dev/null) \
    || fail "man cannot read $page"
  [ -z "$said" ] || fail "$page: $said"
  [ "$status" -ne 0 ] || echo "check-man: $name.1 is there, no warnings"
done

exit "$status"
