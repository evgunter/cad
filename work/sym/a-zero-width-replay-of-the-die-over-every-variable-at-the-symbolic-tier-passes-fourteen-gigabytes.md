---
id: a-zero-width-replay-of-the-die-over-every-variable-at-the-symbolic-tier-passes-fourteen-gigabytes
kind: issue
title: A replay of the corpus die on a zero-width box over every continuous variable, at the drive's symbolic tier, passes 14 GB and is killed
status: closed
opened: 2026-12-06
closed: 2026-12-24
priority: P2
cost: M
---


Found by BOXFINISH's parted-gate lane (2026-12-06), measuring the lane
parity of the corpus's witnesses (`editor_core::test_support::lanes_at_the_nominal`,
`crates/editor-core/tests/the_lanes_record_alike_at_the_nominal_interval.rs`),
on main `81dc0f23b` merged with that branch, default ε, CI's opt-1
profile, locally.

**What happens.** `corpus::die`, with every continuous free variable
given a band (`DocEdit::SetVarDistribution`, `Distribution::Band` of
±1e-3 of its value) so the drive's box holds each as an axis, replayed
on the zero-width box at the nominal at the drive's default lane
(`Sym<Interval>`, `SymbolicDials::default()`, `drive::replay` under
`sym::with_session_memo_retry`): the process's resident memory passed
14 GB inside 130 s and the kernel killed it. Measured beside it, the
same document:

| replay | peak used (whole box) | time |
|---|---|---|
| every variable an axis, `Interval` (symbolic tier off) | 1.2 GB | 3 s |
| the first variable an axis, `Sym<Interval>` | 2.0 GB | 21 s |
| every variable an axis, `Sym<Interval>` | over 14 GB, killed | — |

The replay is `editor_core::test_support::lanes_at_the_nominal` over
`corpus::die` with every continuous variable banded; run as the
parity test's population was first measured (`cargo nextest run -p
editor-core -E 'test(/the_lanes_record_alike/)'` with every variable an
axis, on `boxfinish/parted-gate` before its rows became one per
document), peak 14,562 MB used on a 15 GB box when the kernel killed
it. The memory is spent at the symbolic tier (`geom-core`'s `sym`, the
ground of this slate): the same replay with the tier off peaks at
1.2 GB.

So a drive of the die over all of its variables at the default dials
cannot replay one leaf on this box. The term and degree budgets
(`DEFAULT_SYM_MAX_TERMS`, `DEFAULT_SYM_MAX_DEGREE`) bound one normal
form; what grows past them here is not measured (the session's tables,
the drive memo, or the forms' count). First step: replay it under a
memory cap and read which table grows. (BOXFINISH parted-gate lane)

## Closed (2026-12-24, tracker clean-up): merged into `a-sym-session-bounds-what-it-holds-by-cache-and-ceiling-not-reach`

One change would do both; what this row asks for is carried under its own heading in `a-sym-session-bounds-what-it-holds-by-cache-and-ceiling-not-reach`.
