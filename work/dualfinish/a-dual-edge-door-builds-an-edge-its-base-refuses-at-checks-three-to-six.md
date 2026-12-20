---
id: a-dual-edge-door-builds-an-edge-its-base-refuses-at-checks-three-to-six
kind: issue
title: A dual's edge door runs the mint's checks alone, so it builds an edge its base refuses at checks 3 to 6, and no finish repeats them
status: closed
opened: 2026-12-13
priority: P1
cost: M
refs: [a-chart-rows-certificate-and-an-edges-locus-are-held-bare-at-a-dual, a-sensitivity-request-is-one-gated-build-and-the-record-goes]
closed: 2026-12-19
---


## The finding

The review of PR 9108 ruled, from DUAL-DESIGN DL3, that a finding the base scalar's build makes at a door, which its finish does not repeat, is made at that door in a dual build too, on the door's value channel. Otherwise the door refuses at a dual. PR 9108 makes the chart-row doors do so (`geom_brep::PcurveCache::through_the_door`). The edge door is the same shape and does not:

- `topo/src/policy_lane.rs` `minting_attach` (the dual's `AtRestPolicy::attach_edge`) runs `EdgeCurve::mint` alone: checks 1 and 2 and the canonical description. `minting_reattach` likewise.
- The base's door (`certifying_attach` → `EdgeCurve::certify_carrying` → `run_checks`) also runs checks 3 to 6: endpoint pinning, the sample schedule, the stated image, the locus limbs.
- So where the base refuses at checks 3 to 6, a dual builds the edge. No finish repeats those checks: `topo::copy_out::copied_out`, which would earn them at the base, has test callers only (the review's reading).

Found by the second pass of PR 9108's sweep, which was shaped at the gap of its first: per-scalar policy doors that certify without `Real::certified`. Not measured: whether the dual corpus meets such an edge.

## Asks

Either the dual's edge door runs checks 3 to 6 on its value channel and drops the certificate (the row doors' mechanism), or a finish repeats them at the base. The edge door's split as a bound was ratified (PR 5689, "the edge door split as a BOUND"), so the choice is a design question.

## Ruling (2026-12-13, orchestrator): DL3 decides it; parked on the switch

Not a design question after all. DL3 says it in words: "An edge that
fails certification is refused at its node's finish, where a
base-scalar build refuses it at the door that attached it." The chart
rows needed their door to check at a dual because no finish repeats
those checks. An edge's certification is earned at the base by the
copy-out, which runs `run_checks` 3 to 6. What is missing is the
finish that copies out, and that is the switch
(`a-replay-finish-admits-a-body-the-builds-own-finish-refuses`, item 5
of its cut). Meanwhile a dual build is bound to the base build's record
(`dual-doors-only-through-the-record.sh`), which refused the edge there.

So this row waits on the switch. Its review is asked to falsify that a
document whose base refuses an edge at checks 3 to 6 refuses at the
dual's finish (a note is on the switch's row). If the switch lands and
that holds, this row closes with it.

- 2026-12-20 — moved from BOXFINISH to DUALFINISH by the track split (BOXFINISH log, 2026-12-20).

## Closed (2026-12-19)

Nothing is left of it after the switch. A dual's edge door still runs
the mint's checks alone, and the dual's finish copies the body out,
where the base's own edge door earns every edge again (checks 1 to 6),
and refuses a copy it does not earn as the base validator's finding for
that edge (`CopyOutError::finding`: `ValidationError::EdgeCertification`).
Shown at `Dual64` and at `Dual<Interval>` on a rim split with its new
vertex 1e-3 off the carrier, which the base's door refuses at endpoint
pinning and a dual's door mints
(`topo` `over_base::rows::an_edge_the_base_refuses_at_checks_three_to_six_refuses_at_a_duals_finish`).
