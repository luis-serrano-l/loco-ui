#!/usr/bin/env sh
# The Rust API of the three published crates beside an older commit, with cargo-semver-checks.
# docs/stability.md says a break ships only in a minor release with a migration note; this
# is the tool behind that sentence.
#
#   scripts/semver.sh [<rev>]            the CI rule, between releases: a break since <rev>
#                                        passes only when the same commits add a
#                                        "**Breaking**" bullet to CHANGELOG.md
#   scripts/semver.sh --release [<rev>]  the release rule: a break passes only when the
#                                        version in the manifests allows it (0.2 to 0.3)
#
# <rev> defaults to the last release: the newest `v*` tag, or before the first tag the
# newest commit whose subject starts with "Release ". Needs cargo-semver-checks and the
# full history (`fetch-depth: 0` in CI).
set -eu
cd "$(dirname "$0")/.."

release=0
if [ "${1:-}" = "--release" ]; then
  release=1
  shift
fi

base="${1:-}"
if [ -z "$base" ]; then
  base="$(git tag --list 'v*' --sort=-version:refname | head -n 1)"
fi
if [ -z "$base" ]; then
  base="$(git log --grep '^Release ' -n 1 --format=%H)"
fi
if [ -z "$base" ]; then
  echo "semver: no release to compare with (no v* tag, no \"Release\" commit)" >&2
  exit 1
fi
echo "semver: comparing with $(git log -n 1 --format='%h %s' "$base" | cut -c1-72)"

log="$(mktemp)"
trap 'rm -f "$log"' EXIT
if cargo semver-checks -p loco-ui -p loco-ui-caps -p loco-ui-macros --baseline-rev "$base" >"$log" 2>&1; then
  grep -E 'Summary|Checking' "$log"
  exit 0
fi
cat "$log"

# Anything but a semver verdict (a build that failed, a revision that does not exist) is a
# failure of the check itself.
if ! grep -q 'semver requires new' "$log"; then
  echo "semver: the check did not run to a verdict" >&2
  exit 1
fi
if [ "$release" = 1 ]; then
  echo "semver: the API broke and the version in the manifests does not say so; bump the minor" >&2
  exit 1
fi
if git diff "$base" -- CHANGELOG.md | grep -q '^+.*\*\*Breaking\*\*'; then
  echo "semver: the API broke and the changelog says so; the next release is a minor one"
  exit 0
fi
echo "semver: the API broke and CHANGELOG.md gained no **Breaking** bullet since $base" >&2
echo "semver: write what changed and what to write instead (docs/stability.md), or undo the break" >&2
exit 1
