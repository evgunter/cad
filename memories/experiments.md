---
name: experiments
description: The process experiments Ev runs on how work is done — which are live, where each one's normative log is, and the rules any experiment binds agents to
metadata:
  type: feedback
---

**An experiment is a standing process measurement Ev asked for** —
measured, not vibed. Each has two files in `docs/`, and no copy of
either lives here, in a plan, or in a program log:

- **`docs/<NAME>-PROTOCOL.md` — the protocol in force NOW**, edited in
  place with no history of its own (git keeps it). This is the one to
  read before dispatching.
- **`docs/<NAME>-LOG.md` — the rows**, each naming the protocol it was
  recorded under by COMMIT HASH — the last commit on main that touched
  the protocol file (Ev, 2026-09-23). The log is a named exemption in
  `scripts/work.py`'s `LOG_EXEMPT` and `work/README.md`.

Both leave `docs/` when the experiment concludes.

**Live:**

- **Design-fork review** — `docs/DESIGN-FORK-PROTOCOL.md` (**read it
  before dispatching the designers**) and `docs/DESIGN-FORK-LOG.md`.
  What the Opus and Fable designers (and, on a drawn third of forks,
  a second Opus) recommended, and what Ev then decided; every
  design fork put to Ev is a row.
- **Second reviewer** — `docs/SECOND-REVIEWER-PROTOCOL.md` (**read it
  before dispatching a dual-tier unit's reviewers**) and
  `docs/SECOND-REVIEWER-LOG.md`. What a second reviewer buys beside a
  Fable reviewer, Opus or a second Fable: a dual-tier unit's first
  reviewer is Fable and a draw picks the second (a concurrent pair at
  H or L; at M or S the second runs only if the first raises a
  MAJOR), and the unit is a row. It succeeds the model comparison
  (Opus vs Fable as implementers and as reviewers), concluded
  2026-12-04; the models that settled are in [[orchestration-model]].
- **Reviewer comparison** — `docs/REVIEWER-COMPARE-PROTOCOL.md`
  (**read it before dispatching a single review**) and
  `docs/REVIEWER-COMPARE-LOG.md`. Opus 5.6 vs Fable 5.2 as reviewers,
  on quality, time and token cost: every single review draws its
  reviewer's model, and the unit is a row. It asks the model
  comparison's reviewer question again of a new Opus; no earlier
  experiment's rows are pooled with its own.

**Paused** (read only if Ev resumes it): **dual Opus review
concordance** — `docs/DUAL-REVIEW-PROTOCOL.md` and
`docs/DUAL-REVIEW-LOG.md`, paused 2026-11-10 in favour of the model
comparison; its instrument runs the second-reviewer experiment's
concurrent pairs.

**What binds under any experiment:**

- **Which unit gets which treatment is not the experiment's to
  decide.** The review tiers in [[orchestration-model]] choose it; the
  experiment records what happened.
- **Readouts are not summarised anywhere agents read** (standing rule,
  Ev): a directional result creates expectancy effects on triage,
  adjudication and dispatch. They live on a branch under `analysis/`,
  and an orchestrator with a dispatch in flight should not read them.
- **A row rides the unit's own PR as its LAST commit**, after every
  review is delivered, and a missing field blocks the row. (A
  design-fork row rides its `[ev]` PR instead, in the two commits its
  protocol names.)
- **A change to one side's method is recorded, naming the side**, and
  a comparison whose sides ran under different methods is recorded
  but not counted.
- **Every row names each agent's exact model version** ("Opus 5.5",
  "Fable 5.2"), as the harness reports it, always — never the family
  name alone, never inferred. A release is an era boundary that every
  analysis must split on, and gets a dated note in each live log.
- **Starting, changing or ending an experiment is Ev's call**; the log
  records it as a dated entry, and this memory's lists change with it.
