---
id: a-tube-whose-graph-margin-straddles-zero-refuses-as-a-decided-zero
kind: issue
title: limb 3 reads a graph margin whose enclosure holds zero (a lower bound of 0, not proved) as a decided Zero verdict, so an unproved tube refuses TubeStraddles definitely instead of escalating
status: closed
opened: 2026-10-28
priority: P0
cost: M
pr: 8922
closed: 2026-12-10
refs: [ssi-limb-three-takes-the-widest-one-arc-rungs-band-verdict, a-two-chart-tube-cannot-prove-one-arc-along-a-chart-boundary]
---

Found by PR 5907's r2 review (its N7) and filed by SPLICE's
rim-exact-image lane. It predates that PR, which does not touch it.

## What

`ssi::certify::limb_three`, the `(false, _)` arm of the shortfall
match, sits after the ladder: no rung was taken, and the narrowest
rung's chain was not a graph. That arm hands the narrowest rung's margin
to `tube_transversality`. That margin is `zero_free_lower_bound` of
the graph margin's enclosure (`ssi::enclose`), and it is exactly `0.0`
whenever the enclosure holds zero. A lower bound of zero says only
"not proved". `tube_transversality` levers it and passes it to
`band_verdict`, which classifies `0.0` as a DECIDED `Zero`, the
refused arm. The lane then refuses `TubeStraddles { verdict:
Zero(Classified { margin: 0.0 }) }`, a definite verdict that the
crossing is a sliver.

An enclosure that holds zero cannot tell a genuine sliver from slack
in the enclosure. So this is an undecided reading reported as decided,
the fail-loud class. `PlaneNurbsRefusal::TubeStraddles`' own doc says
the margin is `0.0` on every straddling refusal and should be read as
"the bound the certificate could prove". The verdict arm still claims
a decision.

## Witness

demo-tour lily wall 8 at default ε, on PR 5907's head:
`Certification { error: PlaneNurbs(TubeStraddles { verdict:
Zero(Classified { margin: MarginDiag(Value(0.0, ..)), band: [1e-9, 1e-8)
}), boxes: 16 }) }`. That wall 8 was the leaf's sheath grafted on its blade; since 2026-10-29 the scene builds the leaf as one loft, and the sweep row `crates/sweep/tests/a_sheath_grafted_on_its_blade.rs` builds the same graft.

## What is open

Whether a zero lower bound should escalate (`Undecided`, its cause
the enclosure) rather than refuse, and which consumers read
`TubeStraddles` as a definite sliver. The analytic lane's
`AnalyticRung3Refusal::TubeStraddles` shares `tube_transversality`, so
the same reading reaches it.


## Lily wall 8 reaches it again at ε 1e-6 (2026-11-29, SPLICE `splice/leaf-wall-closed-lift`)

Once the leaf's spline walls read their trims past the pierce ring
(`work/splice/lily-wall-8s-leaf-wall-lifts-no-closed-trim-at-the-pierce-pass.md`),
lily wall 8's union (`demos/tour/src/lily.rs`, the lower stem's torus
tube ∪ the long leaf) gets past the pierce pass at 1e-6 and stops in the
join, after about 24 s (`ci-tour` profile):

> `Join(BooleanJoin(Euler(DescriptionUncertified { edge: Minted, error: PlaneNurbs(TubeStraddles { verdict: Zero(Classified { margin: MarginDiag(Value(0.0, None, ZeroWord(0))), band: Band { zero: 1e-6, escalate: 1e-5 } }), boxes: 28 }) })))`

A probe in `edge_nurbs::residual_nurbs_limbs` read the pair. The edge is
the minted torus × spline section, a NURBS carrier over `t ∈ [-1,
-0.668]`, from `(-0.0308, -0.0521, 0.1018)` to `(-0.0603, 0, 0.0579)`.
The second end is the point where an edge of the tube, in `y = 0`,
crosses the leaf's wall: the leaf wall's pierce ring stands there. Its wall is
one of the leaf's two NURBS walls (3 × 25 control points) and its partner
is the stem's torus (R = 5 m, r = 0.06 m). The scene's walls cross steeply
(a sine of 0.81 or more, sampled off the authored numbers,
`lily.rs`'s wall 8 comment), so a decided sliver is unlikely. Which of the
tube's readings holds zero was not traced. At 1e-9 the same union gets
past this edge and stops at the slit
(`splice/an-unread-rider-related-only-by-its-own-vertices-refuses`).

Re-banded P0 from P1. Lily wall 8 waits on this row at 1e-6, and the
curved joins' umbrella (`work/splice/curved-demo-joins-build.md`, P0)
waits on lily wall 8 (`work/README.md`, Priority: a blocker inherits the
band of what waits on it). — (SPLICE `splice/leaf-wall-closed-lift`)

## Closed (2026-12-10, PR 8922)

Limb 3 decides every transversality enclosure by one rule: its near end
past the band passes, the whole enclosure inside the zero band refuses
as a sliver (`TubeStraddles`), and anything else escalates
(`CertificateEscalated` on the tube, `ssi_tube_transversality_straddle`
or its ends' row, read by `SsiError::tube_enclosure_undecided`). A chart
straddle is divided by the denominator's whole enclosure. Lily wall 8 at
1e-6 now escalates on its tube, and waits on `the-chart-tube-never-narrows-a-window-below-its-pcurve-span`.
