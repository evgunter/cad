---
name: agent-lane-operations
description: Lane rules — creation, machine-wide build slots, disk, liveness, death recovery
metadata:
  type: project
---

What the committed scripts cannot say. Four principles are behind nearly
all of it:

1. **A lane's files are its own.** Two lanes that share a build
   directory, a branch or a scratch file change each other's results,
   and nothing says so.
2. **A green name is not a run.** Read the record of what ran.
3. **Silence is not death, and it is not success either.** Look for what
   the lane is doing before you act.
4. **What is not pushed is not saved.**

`scripts/` is what hosted CI runs. `local-scripts/` is for local use
only: workflow jobs delete it after checkout, so that CI does not come
to depend on it. (The lint job keeps it, to lint its Python.)

## Creating a lane

- Clones and worktrees go in `~/.local/share/cad-work/<purpose>/` or the
  main checkout's `.claude/worktrees/`, **never in the session's
  scratchpad**, which is deleted without notice.
- Create one with `local-scripts/new-lane.sh <lane> [branch]`. It
  installs the pre-push format hook, which a plain `git clone` lacks.
- Keep outputs that must survive outside the clone, since the clone is
  what cleanup removes.
- **The scratchpad is shared by every agent of a session.** Each brief
  names a private directory for the lane's scripts, logs and PR bodies.
  In a shared one, lanes overwrite each other, and a reviewer may see
  what must stay hidden from it.

## Builds

- **One target directory for each worktree, never shared.** Cargo gives
  a crate of this repo the same hash in every checkout, so a lane with a
  shared one runs the other lane's binary. `~/.cache/gmp-mpfr-sys` can
  be shared.
- **Heavy cargo work takes a slot**: `local-scripts/with-build-slot.sh`,
  whose header has the modes and the reason that the width is one.
  `test-fast.sh` takes its own. Wrap any other `cargo` command yourself.
  For a long queue use `-n` and retry, since a blocking wait can use up
  a Bash call's time limit.
- **A slot is held until every process that has its lock is gone.** So:
  - start no daemon under a slot;
  - when a call times out, kill its waiter before you issue it again,
    since the waiter is still in the queue;
  - record the PID of a detached job when you launch it, and **kill it
    as soon as its evidence is superseded**: children first, then check
    with `fuser -v` that the lock is free.
- **Kill only PIDs that you recorded**, never by a pattern.
- `-x` needs every slot at once and has no place in a queue, so any
  later arrival can starve it. It needs the whole machine quiet.
  Meanwhile the blocked lane can still push and open its PR, since
  hosted CI needs no local slot.
- Do not pipe a slot-wrapped command through `tail` or `head`. That
  hides its progress lines, and a wait then looks like a hang.
- A job that has to outlive a Bash call runs under `setsid`, with its
  output in a file that you poll.
- A test that shows only "Terminated" was probably killed for memory.
  See what else was running, and run it again on a quiet machine before
  you look for a bug.

## Disk

- **Reclaiming a finished lane is the orchestrator's job**, since only
  it knows which agents have reported. Do it when a review returns, and
  not when the disk is full.
- Use `local-scripts/clean-lanes.sh [--dry-run]` with absolute paths. It
  refuses a lane with unpushed commits, modified tracked files or a
  stash. It **deletes untracked files**, and handles only clones under
  `~/.local/share/cad-work`. Remove any other target directory by hand.
- **Before you delete a build directory**, confirm that its agent has
  ended and that nothing was written there in the last few minutes.
- **Before you delete a clone**, look for clones that borrow its
  objects, since deleting it corrupts them:
  `grep -l <path> ~/.local/share/cad-work/*/cad/.git/objects/info/alternates`. To repair
  one, remove its `alternates` file, drop stale remote refs and tags,
  and run `git fetch --refetch`.
- When space is short, look for build directories in places no brief
  named (`du -sh /root/* /home/user/*`), and in your own worktree.
- After the disk has filled up, delete torn binaries, and do not trust
  test results from that time.
- Remove worktrees one `git worktree remove` to a call. The permission
  classifier blocks loops.

## Is a lane alive?

- Look at each running lane at least once an hour, since wake-ups are
  often lost.
- **A transcript that is not growing proves nothing**: a lane that waits
  for a slot writes nothing for an hour. So first send a message. Then
  look for real progress: its processes, the lock holders, the times in
  `target/`. Stop it only after the length of a whole battery, since
  stopping it wrongly throws away its run.
- **Once an agent's report is final, stop it.** Its leftover timers
  would wake it for ever. A lane should cancel its own before it
  reports.
- Run a background waiter's test once in the foreground before you arm
  it. With a catch-all retry, a permanent error is a wait that never
  ends.
- **Before you work in a lane whose agent may be alive, tell the
  agent.**

## Death and restart

- A dead agent's transcript and worktree survive. Find it with `git
  worktree list` from the main checkout, and a message resumes it.
  **Start a fresh agent instead** where the old one stalled over an hour
  ago and what is left is small and can be specified from pushed
  commits.
- A resumed agent starts in the orchestrator's worktree, so every
  command needs its own `cd <clone> &&`. Trust a test result from after
  a resume only if its command had one.
- **A restart loses queued messages and keeps the worktree.** So a lane
  may wake with a change that nothing on record asked for. It reverts
  the change and asks, and does not conclude that nobody had asked.
- Implementers commit and push after each coherent piece.

## Branches

**Never move a branch that is checked out in a live lane's worktree**
(`git branch -f`, `git reset`). The lane's own commits would be left on
no branch. To gate it again, make a real commit on a detached HEAD, or
in the lane's worktree if its agent is dead, and push it by hash: `git
push origin <sha>:refs/heads/<branch>`. The lane merges origin before
its next push.

Where subagents share the orchestrator's checkout, as in remote
sessions, this goes both ways: each side's checkout or merge moves the
other's HEAD. The sign is a lane that reports a pushed hash which the
remote does not have. Its checks then ran on a tree without its work.
The commit still exists: merge it, never force-push, and confirm that
the remote moved.
