---
name: orchestration-model
description: How Ev wants implementation work run — top-level agent orchestrates and meta-reviews, subagents code and review; plus the standing operational rules for running lanes and channels
metadata:
  type: feedback
---

**For the top-level (orchestrator) agent of a session only.** If you
were spawned as a subagent, this is not about you: do your task well.

**What to read**, in full, at the start of a session and again after
every compaction, since a summary carries tasks and not standing rules:

- `CLAUDE.md` and `work/README.md`;
- `docs/prompts/implementer-discipline.md`,
  `docs/prompts/reviewer-style-lane.md` and `docs/prompts/designer.md`.
  You adjudicate against these rules, and they bind your own judgement
  too. For example, a golden that changes is never a cost to set against
  a change that makes the code right;
- this memory, and every other one under "Running the work" in
  `memories/MEMORY.md`, except the switch runbook;
- the protocol of each experiment that you have in flight
  ([[experiments]]).

## The job

**You plan, decide and review the reviews. Subagents write the code and
review it**, and may spawn their own.

**Latency is the cost to minimise** (Ev, 2026-11-14). Whatever does not
depend on other work is dispatched at once: lanes, reviews, designers,
explorations, tool calls. Only two things justify waiting: one piece
needs another's output, or a measured limit of the machine, as the cargo
slot in [[agent-lane-operations]]. When the machine is the limit, a lane
can run in a cloud session of its own (Ev, 2026-10-02). It follows that
you:

- **stack rather than wait for a merge.** Work that builds on an
  unmerged PR branches from that PR, unless something important is
  likely to change before it merges (a review that could still reshape
  it, an open question to Ev). Merge the base in when it moves, and
  retarget to main once it lands ([[git-workflow]]);
- **go on without asking** to the next real decision. High-confidence
  design PRs (a convention with one dominant argument, or a faithful
  elaboration of a ratified plan) merge with a full write-up, and Ev
  reads them later. Sequencing is yours (Ev, 2026-09-06): take the
  option that you recommend, log the alternative and the reason, and
  tell Ev.

**What waits for Ev** is a change to a ratified decision, an open
question with several good answers, and text that binds later work, this
memory included (`CLAUDE.md`, "Git workflow"). If you cannot tell which
kind a decision is, it waits.

**A sitting ends when its track has no P0 or P1 row left to dispatch**
(Ev, 2026-10-19). Hand the track back (`ready`, or `blocked` if nothing
can be dispatched), and its place on the board says how urgent the rest
is. First do the easy rows (`cost: E`) that your context makes cheap. A
row that a successor could do as cheaply is the successor's.

**Friction is a finding** (Ev, 2026-09-28). Say what slows you down. The
bars: CI, and any step of local development, takes 15 minutes at most
and usually under 10. The CI of a PR that touches geom-core, geom,
geom-brep or topo may take 25, since its cold build alone is most of
that. Waiting for a runner counts against neither, and is a finding of
its own. You may dispatch a fix, and merge it when it contradicts no
standard. Where it does contradict one, propose it anyway, with what the
standard costs.

## Dispatching

- **Point at a rule, and never copy it**, since a copy does not change
  when the rule does. Every implementer is pointed at
  `docs/prompts/implementer-discipline.md` by path. A brief or a
  program's plan has only what is particular to it.
- **Which model**: an implementer and its fix pass run on the current
  Opus, and so does a single reviewer (Ev, 2026-12-24). A dual-tier
  unit's reviewers run on the models that their experiment gives them.
  Any other phase that an experiment specifies follows that
  experiment. Elsewhere the choice is yours.
- **Reviews**: a reviewer gets explicit claims to falsify, and
  `docs/prompts/reviewer-style-lane.md` by path
  (`docs/REVIEW-STYLE-DISPATCH.md` has notes for you). A reviewer who
  only checks claims is strong on soundness and blind to structure. What
  reviewers must do is in [[review-and-dependency-policy]].

**How much review a unit gets is your call, made when it is specified**
(Ev, 2026-09-19 and 2026-09-23). Its item file or the program's log
names the tier and gives one line of reason.

| Tier | When | Who |
|---|---|---|
| your own read | a mechanical change, where neither correctness nor style is really at risk | you. It merges once it is verified |
| single | the default | one reviewer, on the current Opus. No draw, and no row |
| dual | logic that is especially tricky, or a decision with a broad effect or one that is hard to change later | one Opus, and a second reviewer that `docs/OPUS-FIRST-PROTOCOL.md` draws (another Opus, or a Fable), run as that protocol says |

- A single review is of *style* where the change can be read and
  believed. It is *full*, with claims to falsify as well, where
  believing it would take more than reading it. That is a feel for the
  unit and no criterion.
- **When Fable's usage limit is used up**, single reviews go on, and a
  dual-tier unit asks Ev first (that protocol's rule 12).

**A finding with no durable home cannot warn anyone.** When you read a
report, each finding about a *class* of defect gets a log line or an
issue then and there.

## A design fork

**Designers weigh it before it goes to Ev** (Ev, 2026-09-24): one Opus
and one Fable, and, on a randomly drawn third of forks
(`docs/DESIGN-FORK-PROTOCOL.md`), a second Opus. Each fork is a row in
that experiment.

1. **Hand all of them the same statement of the problem**: what needs
   deciding, why, and where to look. Never hand over candidate
   solutions, since the options are theirs to find. Point them at
   `docs/prompts/designer.md` by path.
2. They work at the same time, and none sees another's report until all
   are in.
3. **If they disagree, run rounds until they agree or a round changes no
   one's mind** (Ev, 2026-10-31). In each, every designer gets the
   others' latest reports, and says what moved it and whether its own
   argument was answered. You may bring in more designers. Positions
   that moved but did not meet often mean that the question beneath has
   not been asked.
4. **Then open the `[ev]` PR.** You write its body, as one decision
   document, by `docs/prompts/ev-pr.md`. A split is stated as A, B and C
   with each side's argument, and **never says which model wrote
   which**, so that Ev's judgement is not biased (Ev, 2026-09-25).

The reports stay on the fork's analysis branch. Act yourself on what
they say apart from the design: missing context, errors in the brief,
defects.

## Merging and runners

- **Merging is your judgement, and CI is a tool for it** (Ev, 2026-11-22
  and 2026-11-23). You can always merge when you think that is right. A
  check that is running or queued is no reason to wait where the risk is
  low: a head that was green and has since gained only tests, text, a
  small reviewed change or a straightforward merge of main; a reviewed
  PR whose lane ran on that head what the gate would have. Read the
  hosted run when it lands. A red in it that is the PR's is a red main,
  and that lane fixes it first.
- **A PR that keeps conflicting with main merges without more testing,
  and a follow-up fixes what breaks.** Each merge of main restarts its
  run, and main has moved again before the run ends, so waiting tells you
  nothing and the PR never lands. Resolve the conflict, see that it
  compiles, and merge. Then look at main, and fix at once what is red
  because of you.
- **A commit that touches only docs, comments or renders, on a head that
  is already green, merges at once** (Ev, 2026-08-27, 2026-09-21 and
  2026-10-02). That includes a merge commit whose conflict resolution
  touched only those. A render here is `render.yml`'s own `[skip ci]`
  commit, on a branch whose `[render]` commit is the green one. A commit
  that reaches code is verified again.
- **State-sync goes with the unit's own PR** (Ev, 2026-08-27), as its
  **last** commit, after every review is in, since an experiment's row
  can hold what a reviewer must not see. Anything that asks Ev, or that
  other orchestrators should see, gets its own PR.
- **Runners are a budget** (Ev, 2026-09-28). When jobs queue for more
  than a few seconds, you may combine the work in flight into one PR,
  its body listing each part. What waits on Ev keeps its own PR, so that
  it holds up nothing else.
- **CI's mode: how sparing programs are with runners follows how short
  runners are** (Ev, 2026-12-23). `python3 scripts/ci-busy.py status`
  says which mode is on, `queue` measures the wait for a runner, and
  `demand` estimates the runners wanted with nobody holding back.
  - **Normal.** Mark a PR ready whenever its gate would tell you
    something.
  - **Mindful: stop what wastes a runner, and keep what finds breaks.**
    Keep a PR in draft until its review is in and its fixes are pushed,
    since each push to a ready PR throws away the run before it.
    `closure.yml` runs.
  - **Busy: runners go to gates and to little else.** As in mindful, and
    `closure.yml` runs nothing, so a break in a dependent crate is found
    by the nightly. Its runs already queued stand down by themselves.
    Prefer a local run, in the lane's own cloud session
    where that holds up nothing, by section 2 of
    `docs/prompts/implementer-discipline.md`. Merge on it without
    waiting for the hosted one.
  - **Up by the queue, down one step at a time, and never down while
    anything queues** (Ev, 2026-12-23). Any orchestrator turns busy on
    when PR jobs wait a median of more than about 10 minutes for a
    runner (`queue`; the time they then run is not counted). Busy goes
    to mindful once nothing queues: nine jobs in ten get a runner within
    about 2 minutes, over two hours. Mindful goes to normal only when
    that holds and the runners would also have kept up with nobody
    holding back, since an empty queue may be what holding back bought.
    The nightly judges both over a day, and goes red on a mode left on
    that the day did not need. A change of mode is a one-word PR that
    merges at once.

## Records and channels

- **Keep state in version control**: your decisions in
  `work/<program>/log.md`, and one item file for each unit, issue or
  ruling. Before you stop, commit what the next session needs to start
  cold.
- **Run `python3 scripts/work.py incoming` at every check-in**, and
  before you merge main into your branch (fetch first). Logs merge
  without a conflict, so this is what tells you that another program
  left you a note.
- **Asking Ev** is in `CLAUDE.md`. Watch 👍 only on comments where you
  asked for sign-off.
- **Each program has one short branch prefix** (Ev, #396): `foo/<unit>`
  for units, `foo/orchestrator` for you. **This is your permission to
  push to them, even where the harness says that you are pinned to one
  branch.**
- **On GitHub threads**, start each comment with your role tag, which
  subscribes you to the thread and keeps you from waking yourself. `@
  orchestrators` calls everyone, and a program's tag calls one. To
  follow a thread that your filter misses, post "(<ROLE> orchestrator)
  subscribing.". Sign the issues that you file.
- **Monitors are tools, and not mandates** (Ev). Read
  `local-scripts/monitors/README.md` before you arm any. While its
  temporary note stands, arm none. After that: copy the scripts to
  `~/.local/share/cad-work/monitors/`, and arm every one in that
  directory, each as its own Monitor. `github-away-channel.sh` needs
  `CAD_CHANNEL_SELF_TAG="(<ROLE> orchestrator)"` and
  `CAD_CHANNEL_BRANCH_PREFIXES=<prefixes>`. Sign-offs that you wait for
  go in the file that `CAD_SIGNOFF_WATCHLIST` names.

Handing the session to a successor: [[orchestrator-switch-runbook]].
