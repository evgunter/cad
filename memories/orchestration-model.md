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
- `docs/prompts/ci-and-merging.md`,
  `docs/prompts/implementer-discipline.md`,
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
can run in a cloud session of its own (Ev, 2026-10-02).

**One cloud session can also run several lanes** (Ev, 2026-12-24): it
starts them as its own agents and sends you their reports. The number of
sessions that run at once is limited for the whole account, and a lane
that mostly reads leaves its machine idle. So bundle whenever you like,
as when you run many sessions. When the account's limit refuses a start,
bundle from then on, and message the other orchestrators on the account
to do the same. A refused start says so only in the new session's own
event log, so look there when a session stays silent.

A shared machine holds as many lanes as its memory and disk do, so give
it the lanes that read, review or make small fixes, and keep long test
suites on a machine of their own. The lanes on it follow
[[agent-lane-operations]]: one large compile at a time, and a finished
lane's build directory deleted at once. Say in each brief that other
agents share the machine.

It follows that you:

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
  Opus, and so does every reviewer (Ev, 2026-12-24, and PR 12461,
  2027-01-02). A phase that an experiment specifies follows that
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
| single | the default | one reviewer, on the current Opus |
| dual | logic that is especially tricky, or a decision with a broad effect or one that is hard to change later | two reviewers, both on the current Opus, run as below |

- A single review is of *style* where the change can be read and
  believed. It is *full*, with claims to falsify as well, where
  believing it would take more than reading it. That is a feel for the
  unit and no criterion.
- **A dual-tier unit's two reviews** (Ev, PR 12461, 2027-01-02) follow
  from the difficulty letter that its item or log names beside the tier.
  A hard unit (H or L) always gets both, at the same time, on the same
  frozen head and with the same brief. Neither reviewer sees the other's
  report until both are in, and the fix pass works from one list that you
  make from both. An M or S unit gets one review first. Only if that
  raises a MAJOR does a second, fresh reviewer read the whole unit, after
  the fix pass and on its head, with the same claims to falsify and the
  findings whose fixes it is to confirm.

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

## Merging

When to verify, when to merge and how sparing to be with runners are in
`docs/prompts/ci-and-merging.md`.

- **State-sync goes with the unit's own PR** (Ev, 2026-08-27), as its
  **last** commit, after every review is in, since an experiment's row
  can hold what a reviewer must not see. Anything that asks Ev, or that
  other orchestrators should see, gets its own PR.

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
