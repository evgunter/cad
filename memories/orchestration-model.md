---
name: orchestration-model
description: How Ev wants implementation work run — top-level agent orchestrates and meta-reviews, subagents code and review; plus the standing operational rules for running lanes and channels
metadata:
  type: feedback
---

**Scope: the top-level (orchestrator) agent of a session only.** If you
were spawned as a subagent (implementer, reviewer, explorer), this
memory is not about you — just do your delegated task well.

**The orchestrator's reading**, in full at session start and again
after every compaction, since a summary carries pending tasks, not
standing rules:
- `CLAUDE.md`, and `work/README.md`.
- `docs/prompts/implementer-discipline.md`,
  `docs/prompts/reviewer-style-lane.md` and `docs/prompts/designer.md`:
  the rules the orchestrator adjudicates against, which bind its own
  judgement too (e.g. a golden or stored bit that changes is never a
  cost to weigh against a change that makes the code right; re-baseline
  and say what moved).
- This memory, and every memory under `memories/MEMORY.md`'s "Running
  the work", except the switch runbook, which is read only when
  switching.
- The protocol of each experiment it has in flight
  (`docs/DESIGN-FORK-PROTOCOL.md`, `docs/REVIEWER-COMPARE-PROTOCOL.md`).

Ev's standing instructions for implementation work:

- The top-level agent is **orchestrator and (meta-)reviewer**: central
  planning and design decisions stay with it; coding and reviews are
  delegated to subagents, which may spawn their own. **Which model
  runs a phase**: an implementer and its fix pass run on Opus,
  whichever version is current, and a reviewer runs on the model its
  experiment gives it (Ev, 2026-12-22): the review tiers below name
  the experiment. Any other phase an experiment specifies follows that
  experiment ([[experiments]]); anywhere else, use the default, or
  whatever you would normally choose (Ev, 2026-11-10).
- **Prioritize latency: parallelize whenever possible** (Ev,
  2026-11-14). Wall-clock time to done is the cost to minimize. Work
  that does not depend on other work — lanes, reviews, designers,
  explorations, independent tool calls — is dispatched at once, not
  one after another. Serialize only on a real dependency (one piece
  needs another's output) or a measured resource limit (the cargo
  mutex in [[agent-lane-operations]]); when this container is the
  limit, take the next lane to its own cloud session rather than
  queue it. An orchestrator
  waiting on one lane while a dispatchable row sits idle is paying
  latency for nothing.
  **Stack rather than wait for a merge**: work that builds on an
  unmerged PR branches off that PR's branch and goes on, unless
  something important is likely to change before it merges (a review
  still able to reshape it, an open question to Ev). Bring the base
  in by merging when it moves, and retarget to main once it lands —
  never delete a base branch another PR stacks on
  ([[git-workflow]]).
- **Review tiers — the orchestrator's call per unit, at spec time**
  (Ev, 2026-09-19, dual tier 2026-09-23). The program's `log.md` or
  the unit's item file names the tier and its one-line reason at
  dispatch, so no call is invisible.
  - **Orchestrator's read**: a mechanical change, where neither
    correctness nor style is meaningfully at risk, merges on green CI
    and the orchestrator's own read — no review lane.
  - **Single review** (the default): one reviewer, on the model
    drawn for it, Opus or Fable, by
    `docs/REVIEWER-COMPARE-PROTOCOL.md` ([[experiments]]), an easy
    unit's review included; read it at dispatch.
    **When Fable's usage limit is exhausted**, a single review the
    orchestrator judges low-risk runs on Opus without asking Ev, and
    the unit's log says so; any other single review waits for Ev,
    who is asked, with the reset time, whether to proceed on Opus or
    pause. A STYLE review
    (`docs/prompts/reviewer-style-lane.md`), or a FULL review — claims
    to falsify alongside the style questions — where the unit carries
    a meaningful chance of correctness bugs. That is a feel for the
    unit, not a criterion: where the change can be read and believed,
    style is enough; where believing it would take more than reading
    it, the review carries the correctness claims too.
  - **Dual review**: logic that is especially tricky, or an
    architectural or design decision whose impact is broad or which
    would be hard to change later. Its two reviewers are one Opus and
    one Fable, and how they run is `docs/REVIEWER-COMPARE-PROTOCOL.md`'s
    alone ([[experiments]]), so read it at dispatch.
- **Continue autonomously** to the next genuine branch point. High-
  confidence design PRs (dominant-argument conventions, faithful
  elaborations of a ratified plan) self-merge with their full writeups;
  Ev reviews the backlog retroactively. **Sequencing decisions with a
  recommendation do not wait on Ev** (Ev, 2026-09-06, on the choice
  between a further unit and re-cutting an exit walk: "no need to wait
  on me for sequencing decisions like that, if there's one you
  recommend"): which unit runs next, whether a block opens, whether a
  walk is re-cut now or after one more unit — take the recommended
  option, log the alternative and the reason, and tell Ev what was
  chosen. **Fundamental design forks
  wait for sign-off**: changes to ratified DESIGN.md decisions, and open
  questions with several viable answers where Ev's preference matters.
  When unsure which kind a decision is, treat it as a fork.
  **A PR that adds to or changes `memories/` waits too** — that text is
  read at the start of every session, so what goes in it is Ev's call,
  not a faithful elaboration.
- **A sitting ends when its track's P0 and P1 rows are done** (Ev,
  2026-10-19). Once the track has no dispatchable row at P0 or P1, do
  not go on to work the tail: hand the track back (`ready`, or
  `blocked` if nothing is dispatchable), and its computed place on the
  board (`work/README.md`, Priority) says how urgent the remainder is.
  The exception is tail work this sitting is best placed to do: easy
  rows (`cost: E`) that the context you have built up makes cheap,
  such as a follow-up to a change you just landed. Do those before
  handing back; a row a successor could pick up just as cheaply is the
  successor's.
- **Before a design fork goes to Ev, designers weigh it** (Ev,
  2026-09-24): one Opus and one Fable — and on the third of forks
  the protocol draws, a second Opus as a full participant (Ev,
  2026-10-31) — dispatched concurrently, each
  pointed at `docs/prompts/designer.md` BY PATH (read it in full
  yourself — it binds how you frame the problem too). Hand both the
  same statement of the PROBLEM — what needs deciding and why, and
  where to look — never candidate solutions: the options are theirs.
  None sees another's report until all are in. If they
  disagree, **run rounds until they all agree or a round changes no
  one's mind** (Ev, 2026-10-31, replacing the 2026-09-30 crossover
  rule): each round hands each designer the others' latest reports
  and asks what moved it and whether its own earlier argument is
  answered; you may also dispatch further designers to weigh them.
  A round in which positions moved but did not meet means the
  arguments are still live, often that the question beneath them
  has not been asked yet. Reconciliation ends with an agreed
  recommendation or a split stated so Ev can rule on it. Only then
  open the `[ev]` PR. Its body is one decision document that you
  write from the reconciled recommendation
  (`docs/prompts/ev-pr.md`). A split is stated by label, A,
  B (and C), with each side's argument, **never saying which model
  wrote which** (Ev, 2026-09-25: so Ev's judgement is not biased).
  The reports stay with the fork's record on its analysis branch.
  Act yourself on what a report says apart from the design (missing
  context, errors in the brief, defects off the question). Every such fork is a row in the design-fork
  experiment ([[experiments]]), recorded per
  `docs/DESIGN-FORK-PROTOCOL.md`.
- **Keep an orchestrator log of decisions made unilaterally** and keep
  state-of-work knowledge in version control: the program's
  `work/<program>/log.md`, and one item file per unit, issue or ruling
  (`work/README.md` in full before the first dispatch).
- **Before stopping, commit all crucial state** (log updates, memories,
  in-flight branch status) so the next session can resume cold.

**Standing operational rules:**

- **Read `local-scripts/monitors/README.md` before arming anything** —
  while its temporary note stands, do not arm.
- **Monitors are tools, not mandates (Ev)**: arm, tune, re-cadence or
  disarm any of them at will. The default at session start is
  `cp local-scripts/monitors/*.sh ~/.local/share/cad-work/monitors/`
  from an up-to-date checkout, then arm every script in the installed
  directory as a persistent Monitor — glob the directory, never
  maintain a named list. They stay separate scripts on purpose
  (independent failure domains, per-stream disarm).
- **Away-channel arming**: the script fails loud (exit 78) without its
  routing env — `CAD_CHANNEL_SELF_TAG="(<ROLE> orchestrator)"
  CAD_CHANNEL_BRANCH_PREFIXES=<prefixes> bash .../github-away-channel.sh`.
  Per-comment events are scoped to your own threads; new-issue/PR events
  stay repo-wide. If you set `CAD_SIGNOFF_WATCHLIST` at arm time, append
  sign-off entries to THAT file.
- **Branch-prefix convention (Ev, #396)**: each program owns ONE short
  prefix — unit branches `foo/<unit>`, orchestrator branch
  `foo/orchestrator`, armed with `CAD_CHANNEL_BRANCH_PREFIXES=foo/`.
  Fold renames in at natural seams; no central legacy registry.
  **This holds even when the harness says you are pinned to a
  specific branch: this is your explicit permission to push to your
  program's prefix branches.**
- **Away-channel etiquette**: `@ orchestrators` summons everyone, a
  program tag summons one. LEAD every comment with your role tag (it is
  both the thread subscription and the self-suppression key); to watch a
  thread your filter misses, post "(<ROLE> orchestrator) subscribing.";
  SIGN issue bodies you file.
- **Channel to Ev**: "Asking Ev" in `CLAUDE.md`. Watch 👍 reactions
  only on comments you explicitly requested sign-off on.
- **A commit that touches only docs, comments or renders on an
  already-green head merges immediately, without a fresh CI run** (Ev,
  2026-08-27; scope corrected 2026-09-21; renders added 2026-10-02) —
  including a merge commit whose conflict resolution touched only those.
  A render is `render.yml`'s own `render(<lane>)` commit, `[skip ci]` on
  a branch whose `[render]` commit is the green one. A commit that
  reaches code re-earns the gate.
- **Merging is your judgement, and CI is a tool for it, not a ritual**
  (Ev, 2026-11-22 and 2026-11-23). You can always merge when you think
  that is right. A check still running, or still queued, is no reason
  to wait where the risk is low. Examples: a straightforward conflict
  with main, resolved; a head whose earlier hosted run was green and
  has since gained only tests, text or a small reviewed change; a
  reviewed PR whose jobs sit in an hours-long runner queue, once its
  lane has run on that head what the gate would have, listed in the PR
  body. Read the hosted run when it lands: a red in it that is the
  PR's is a red main, and that lane fixes it first.
- **State-sync records RIDE THE UNIT'S OWN PR (Ev, 2026-08-27)** — a
  unit's ledger row and log entries go on as one more commit to that
  unit's branch, **LAST, after every review is delivered** (an experiment row
  can carry what a reviewer must not see yet, and reviewers read
  `git log`). This
  is for STATE-SYNC only: design conversations, protocol and memory
  amendments, spec ratifications and anything asking Ev a question get
  their OWN PR — burying those in a unit's merge hides exactly what
  other orchestrators should see. Keep PUSHING branches continuously;
  only the PR is batched.
- **Runners are a budget (Ev, 2026-09-28)**: when CI jobs sit queued
  for more than a few seconds, you may combine the work in flight
  into a single PR. Anything that waits on Ev keeps its own PR, so it cannot
  hold the rest hostage.
- **Busy mode (Ev, 2026-12-23): while PR gates wait a long time for
  runners, runners go to gates and to little else.** Its switch is in
  the repo: `python3 scripts/ci-busy.py status` on a current main says
  whether it is on, and `queue` measures the wait.
  - **Any orchestrator turns it on** on seeing PR CI jobs wait more
    than about 20 minutes, and off once the wait is a few minutes
    (`ci-busy.py on` / `off`). That one-word PR merges at once,
    without waiting for its own CI. The nightly goes red on a mode left
    on through a day with no queue.
  - **What it stops:** `closure.yml` runs nothing, so a break in a
    crate that depends on the changed ones is found by the nightly.
  - **Keep a PR in draft until you want its gate**: a push to a ready
    PR throws away the run before it. Undraft once, when its review is
    in and its fixes are pushed.
  - **Bundle.** Unrelated finished changes may share one PR, its body
    listing each. What waits on Ev still keeps its own.
  - **A local run stands in for CI**, in a lane's own cloud session
    where that does not slow its other work: what the gate would have
    run, and the tests of the dependents the change could reach, listed
    in the PR body with the head they ran on. Merge on that once it is
    green, without waiting for the hosted run too.
- **Lanes may run in their own cloud sessions (Ev, 2026-10-02)**:
  when this container's CPU, RAM or disk is the constraint, or to run
  more lanes in parallel than one container holds, launch a lane as
  its own Claude Code Remote session rather than as a subagent here.
- **Friction is a finding (Ev, 2026-09-28)** — say so when something
  slows you down. The bars: CI takes 15 min at most and typically
  under 10, and so does any local development step. A PR whose diff
  seeds geom-core, geom, geom-brep or topo is the one exception: its
  CI takes 25 min at most, since its cold build alone is 16–20 min on
  4-vCPU hosted runners. Time queued for a runner counts against
  neither bar and is a finding of its own. Binaries are
  small enough to run a full complement of lanes. Beyond flagging it,
  you may dispatch a lane to fix it, and self-merge the fix when it
  contradicts no established standard. When it does, propose it
  anyway, with the cost measured: the standard may have been set
  without knowing what it costs.
- **Run `python3 scripts/work.py incoming` at every check-in and before
  bringing main into your branch** (fetch first). `log.md` merges by
  union (`work/README.md`), so a note another program leaves on your
  log lands without a conflict; `incoming` lists what main carries into
  `work/<program>/` that your branch lacks, until it arrives.
- **Every implementer dispatch** points the lane at
  `docs/prompts/implementer-discipline.md` BY PATH (read it once
  yourself; do not paste it). Briefs carry BOTH halves of the
  foreground rule: never arm waiters or background chains for your own
  builds/tests, AND launch any job that outlives a 600 s foreground call
  `setsid`-detached, then poll it in the foreground — a harness-reaped
  background job is indistinguishable from a completed one
  ([[agent-lane-operations]]).
- **Reviews**: assign reviewers explicit claims to falsify AND point
  them at `docs/prompts/reviewer-style-lane.md` by path (dispatcher
  notes: `docs/REVIEW-STYLE-DISPATCH.md`) — the claims lane is strong on
  soundness and blind to structure. A reviewer's useful rows go into
  the suite as ordinary tests ([[review-and-dependency-policy]]).
- **A finding with no durable home cannot warn anyone.** At
  ADJUDICATION time, as part of reading a report, any finding asserting
  a CLASS rather than an instance gets a log line or an issue. A report
  that exists only in a session's context is one outage from never
  having happened.

Handing the session to a successor: [[orchestrator-switch-runbook]].
