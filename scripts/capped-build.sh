#!/usr/bin/env bash
# capped-build.sh SWAP MAX COMMAND... — run a build that outgrows a hosted
# runner's memory without taking the runner with it. Once per job.
#
#   scripts/capped-build.sh 20G 12G cargo test --workspace --no-run
#
# WHY. Several test binaries of 4 to 9 GB of rustc each compile at once, and
# past the runner's 16 GB and its 3 GB of swap the runner is lost ("starves
# it for CPU/Memory", exit 143), often with its log. So:
# - SWAP more swap goes on the free disk, for the peak to page out to.
# - The build runs in a cgroup of its own whose memory.max (MAX) sits under
#   the runner's 16 GB: past it the build reclaims its own pages to swap, and
#   the runner keeps memory free for its agent, which would otherwise be paged
#   out with the rustcs. With the swap full too, the kernel kills a rustc in
#   the cgroup, with a log.
# - There is no memory.high under it: with nothing left to reclaim to, that
#   puts every allocating task to sleep (0.4 s per 256 KB at 1 GB over), so the
#   build would crawl to the job's timeout and never reach the kill.
# - The build is niced, and the agent's processes are the OOM killer's last
#   choice.
# The nightly's full-suite legs cap their tests the same way (nightly.yml's
# `cap_suite`), but run uncapped where the cgroup cannot be set up; this stops.
#
# On stderr it prints a resource sample a minute (scripts/ci-resource-sampler.sh),
# which an exit-143 shutdown keeps, and at the end the cgroup's memory.events:
# `max` counts the times the build was held at the cap, `oom_kill` any kill.
# Stdout is the command's alone, and so is the exit status. Hosted runners
# only: it uses sudo and cgroup v2.
set -euo pipefail
swap=$1 max=$2
shift 2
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
echo "$max" | sudo tee "$cg/memory.max" > /dev/null
echo $$ | sudo tee "$cg/cgroup.procs" > /dev/null
echo "the build runs in $cg (memory.max $(cat "$cg/memory.max") bytes)"

# In a process group of its own, so that its sleep ends with it and holds no
# pipe on this script's output open.
setsid "$(dirname "$0")/ci-resource-sampler.sh" 60 3>&- &
sampler=$!
rc=0
nice -n 10 "$@" >&3 3>&- || rc=$?
kill -- "-$sampler" || true
echo "the build cgroup's memory.events: $(tr '\n' ' ' < "$cg/memory.events")"
echo "its peak: $(($(cat "$cg/memory.peak" 2> /dev/null || echo 0) / 1048576)) MB of memory, $(($(cat "$cg/memory.swap.peak" 2> /dev/null || echo 0) / 1048576)) MB of swap"
exit "$rc"
