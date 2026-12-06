---
id: the-clearance-door-runs-tier-3s-battery-on-every-ask-of-a-body-its-finish-already-validated
kind: issue
title: the clearance door runs tier 3's local battery on every ask of a body already validated at its finish, since a finished body does not hand the door the verdict's facts
status: open
opened: 2026-12-01
priority: P2
cost: M
design: true
refs: [a-spanning-faces-run-is-raised-by-the-question-and-not-kept-by-tier-3, a-finish-carries-the-embedding-facts-of-unchanged-face-pairs]
---


## What happens

The document's clearance door reads each leaf's body bare and runs
tier 3's local battery over it before it asks the embedding question
(`topo::ClearanceLaneOf::battery`, `ClearanceLane::battery_of` in
`crates/topo/src/clearance.rs`, which calls `topo::validate::geometric`;
reached from `editor_core::clearance::clearance_on`). The question
takes tier 3's facts from a verdict (`topo::Geometric`, unit
`work/embed/the-embedding-question-reads-tier-3s-class-and-the-pairs-extent-from-the-verdict.md`),
and the door holds no verdict for the body: the body was validated when
it was finished, and the facts that finish kept do not reach the door.
So every ask pays the battery again, once per body per ask.

## Measured

`editor-core::all m10_5_clearance_interval::a_sound_prism_certifies_its_boundary_injective`,
a prism replayed at `Sym<Interval>`, run alone:

| profile | tip `66370b338c` (no battery at the door) | `embed/verdict-read` `a60dc87b17` |
|---|---|---|
| the gate's (opt-level 1; the merge lane's table, fastest of three) | 0.142 s | 0.246 s |
| cargo's dev profile (opt-level 0; this lane, fastest of three) | 0.66 s | 1.13 to 1.33 s |

Callgrind on the dev build of `0db11761` (the production code of
`a60dc87b17`), inclusive instruction counts over the row: 55.1% under
`topo::validate::geometric::<Sym<Interval>>`, of which 53.3% is
`tier3_local_checks_marked`; the face runs tier 3 keeps
(`WedgeReach::runs_from_edge`) are 7.8% of the row, so the cost is the
battery's checks at the symbolic scalar (78% of the row's instructions
are under `geom_core::sym::intern`), not one reading in it. The
suite's embedding rows that ask through `topo::geometric` read 2 to 5
times the tip in the gate's profile, all under 0.25 s (the merge
lane's table: `lens_walls_hold…` 0.035 to 0.194 s, `a_lens_walled_cap…`
0.032 to 0.169, `a_gap_over_a_metre…` 0.052 to 0.180,
`a_wall_pair_closer…` 0.033 to 0.104).

No bar is crossed: no row is at 1 s in the gate's profile. It is a
cost every ask of the door carries.

## The question for design

Whether a finished body hands the door its verdict's facts, so that an
ask of a body already validated runs no battery: the facts kept at the
finish carried to where the document holds the body (at `f64` and
`Probe` both arms of the document's `Held` are finished bodies that
carry them already, and the door still reads the body bare), or kept
once per body beside the document's node. It bears on
`a-finish-carries-the-embedding-facts-of-unchanged-face-pairs`, which
carries answers between finished bodies and not the facts to the door.

- 2026-12-06 — **From EMBED (unit `tier-3-keeps-no-run-for-the-embedding-question`): the face runs tier 3 kept (`WedgeReach::runs_from_edge`, `keep_fan_runs`) are deleted**, so their 7.8% of the measured row is gone from the battery. The finding stands: the door still runs tier 3's local battery on every ask, and the rest of the row's cost was the battery's checks at the symbolic scalar, not that reading. (EMBED lane `embed/tier3-keeps-no-run`)
