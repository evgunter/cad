#!/usr/bin/env bash
# ws-cache-mtimes.sh <cached-sha> — make cargo's mtime freshness agree with
# git about which files changed since the commit a restored workspace-crate
# cache was built at.
#
# Cargo judges a workspace unit fresh when every file its dep-info lists is
# OLDER than the unit's fingerprint stamp. A checkout stamps every file "now",
# so a restored cache would rebuild everything; setting mtimes from commit
# dates (git-restore-mtime) is unsafe, because a PR commit can predate the
# cache and its changes would read as fresh. Instead:
#
#   1. compute the files that differ between <cached-sha> and the WORKING
#      TREE (`git diff <sha>`, so uncommitted edits count too) — before
#      touching anything, so a failure leaves every file at checkout time
#      and the cache merely misses;
#   2. set every TRACKED file to a fixed old epoch, older than any stamp;
#   3. set every file from (1) that exists back to now.
#
# Untracked files are never made old, so anything generated or added outside
# git stays newer than every stamp. Hash-checked inputs (features, flags,
# env-deps, Cargo.lock's resolution, the toolchain) are not mtime business.
set -euo pipefail
cached=${1:?usage: ws-cache-mtimes.sh <cached-sha>}
epoch=${WS_CACHE_EPOCH:-2000-01-01T00:00:00Z}

if ! git cat-file -e "$cached^{commit}" 2>/dev/null; then
  git fetch -q --no-tags --depth=1 origin "$cached"
fi
changed=$(mktemp)
git diff --name-only --no-renames -z "$cached" > "$changed"
n=$(tr -cd '\0' < "$changed" | wc -c)

git ls-files -z | xargs -0 touch -h -c -d "$epoch"
now=$(date -u +%Y-%m-%dT%H:%M:%SZ)
# A deleted path cannot be touched; cargo reads a missing dep-info input as stale.
xargs -0 -r touch -h -c -d "$now" < "$changed"
echo "ws-cache-mtimes: $n path(s) differ from $cached; every other tracked file set to $epoch"
{ xargs -0 -r -n1 < "$changed" | head -50; } || true
rm -f "$changed"
