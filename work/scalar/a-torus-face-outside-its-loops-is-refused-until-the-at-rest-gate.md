---
id: a-torus-face-outside-its-loops-is-refused-until-the-at-rest-gate
kind: issue
title: A torus face that is all of its torus less discs is refused by name, until the at-rest gate shows that it stays clear of its body
status: parked
opened: 2026-12-25
priority: P1
cost: E
blocked_on: [the-at-rest-gate-certifies-embedding]
refs: [a-loop-of-arcs-on-a-torus-is-read-for-a-side, 11092]
---

The rule is C12's (`crates/geom-brep/README.md`): a torus's loops say no side, so
a face that is all of the torus less the discs its loops bound is as good as the
patch inside them, and its bit says which. Tier 3 refuses such a face of arcs all
the same, as `ValidationError::TorusFaceOutsideItsLoops`
(`crates/topo/src/one_region.rs`, `torus_rest_finding`).

**Why.** The bit is all that tells the two apart, and where it is wrong the face
runs through the solid, or through the air beside it. No check at rest sees where a
face of a solid runs between its edges, so a fillet with its bit wrong would
finish and answer the wrong volume.

## What the row waits for

`the-at-rest-gate-certifies-embedding`. Once it reads every finished body, take
the variant out, with its arm of `torus_rest_finding`; the notched
donut of `crates/sweep/tests/a_torus_is_claimed_once.rs` then finishes. The row
is done when it does, and when each body below is answered as this section says.

## What the gate has to answer

Nine turned profiles, each with its one torus face's bit turned (2026-12-25, ε
1e-9, with this refusal out). On a whole turn all nine are refused at tier 3 as
`CurvedSenseInverted`, by the seam that cuts each face open (six of them run so;
the two other fillets and the crowned rim on a disc by the rule, and refused as
`PinchCornerCrossed` before it). The same band with
no seam, which a STEP file may state, passes with its bit turned
(`the-at-rest-gate-certifies-embedding`, the table of seamless bands). On 1.5
rad:

| profile | tier 3 | volume, sound → turned | `clearance::embedded` |
|---|---|---|---|
| a round on a post | passes | 0.7377 → 0.1060 | refused (uncertified, second order) |
| a fillet of a post on a plate 3 wide | passes | 4.5135 → 5.4609 | refused (the same) |
| the same, 20 wide | passes | 151.138 → 152.086 | refused (the same) |
| the same, in a groove that clears it | passes | 12.2731 → 13.2206 | refused (the same) |
| a crowned rim over a step 20 wide | passes | 1500.234 → 1498.313 | crosses |
| a round groove in a rim | passes | 0.7341 → 8.6336 | embedded |
| a round on a thin disc | `NegativeVolume` | | |
| a crowned rim on a disc | `NegativeVolume` | | |
| a half-round bead on a post | `NegativeVolume` | | |

**The round crosses its own end caps, and the crowned rim its step.** Both have
to be refused.

**The fillets touch and do not cross**: the turned face runs through the air and
meets the body along the two rims it is tangent at. The gate certifies neither
way there yet, and a refusal by its name is an answer.

**The groove is a sound body**: the torus stands clear of the post, and the
turned face is a ring joined to it. So the gate's answer there is right, and a
wrong bit that makes another sound body is nothing to refuse.

## What else such a face meets

The notched donut writes to STEP, and the import refuses its own file: no bound
of the torus face is an outer one by the way it turns (PR 11230's review). So
once this refusal goes, the donut finishes and does not come back from a file.

Two pieces seated on each other along faces that are each all of one torus but a
patch have to refuse as `JoinedRestUnread` when an op joins them, since the
chart-region door answers `RestOfSurface` there
(`two_rests_round_one_loop_refuse_though_they_share_an_area`, PR 11161, holds the
door). No finished body reaches it while this refusal stands, so the op's row is
wanted beside the donut's when it goes.
