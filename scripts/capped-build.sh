#!/usr/bin/env bash
# capped-build.sh SWAP HIGH MAX COMMAND... — run a build that outgrows a hosted
# runner's memory without taking the runner with it.
#
#   scripts/capped-build.sh 20G 12G 14G cargo test --workspace --no-run
#
# WHY. Several test binaries of 4 to 9 GB of rustc each compile at once, and
# past the runner's 16 GB and its 3 GB of swap the runner is lost ("starves
# it for CPU/Memory", exit 143), often with its log. So:
# - SWAP more swap goes on the free disk, for the peak to page out to.
# - The build runs in a cgroup of its own whose memory.high (HIGH) sits under
#   the runner's 16 GB: the build reclaims its own pages to swap, and the
#   runner keeps memory free for its agent, which would otherwise be paged out
#   with the rustcs.
# - memory.max (MAX) keeps it loud: if swap fills and the build cannot get
#   back under the cap, the kernel kills a rustc in the cgroup, with a log,
#   rather than letting the build crawl to the job's timeout.
# - The build is niced, and the agent's processes are the OOM killer's last
#   choice.
#
# It prints a resource sample a minute (scripts/ci-resource-sampler.sh), which
# an exit-143 shutdown keeps, and at the end the cgroup's memory.events: `high`
# counts the times the build was held at the cap, `oom_kill` any kill. It
# exits with the command's status. Hosted runners only: it uses sudo and
# cgroup v2.
set -euo pipefail
swap=$1 high=$2 max=$3
shift 3
# The command's stdout is the caller's; what this says goes to stderr.
exec 3>&1 1>&2

file=/capped-build.swap
sudo fallocate -l "$swap" "$file"
sudo chmod 600 "$file"
sudo mkswap "$file" > /dev/null
sudo swapon "$file"
free -m

for pid in $(pgrep -f 'Runner\.(Listener|Worker)'); do
  echo -1000 | sudo tee "/proc/$pid/oom_score_adj" > /dev/null || true
done
cg=/sys/fs/cgroup/capped-build
grep -qw memory /sys/fs/cgroup/cgroup.subtree_control \
  || echo +memory | sudo tee /sys/fs/cgroup/cgroup.subtree_control > /dev/null
sudo mkdir -p "$cg"
echo "$high" | sudo tee "$cg/memory.high" > /dev/null
echo "$max" | sudo tee "$cg/memory.max" > /dev/null
echo $$ | sudo tee "$cg/cgroup.procs" > /dev/null
echo "the build runs in $cg (memory.high $(cat "$cg/memory.high"), memory.max $(cat "$cg/memory.max") bytes)"

"$(dirname "$0")/ci-resource-sampler.sh" 60 &
sampler=$!
rc=0
nice -n 10 "$@" >&3 || rc=$?
# Its sleep too, which would hold a pipe on this script's output open.
pkill -P "$sampler" || true
kill "$sampler" 2> /dev/null || true
echo "the build cgroup's memory.events: $(tr '\n' ' ' < "$cg/memory.events")"
echo "its peak: $(($(cat "$cg/memory.peak" 2> /dev/null || echo 0) / 1048576)) MB of memory, $(($(cat "$cg/memory.swap.peak" 2> /dev/null || echo 0) / 1048576)) MB of swap"
exit "$rc"
