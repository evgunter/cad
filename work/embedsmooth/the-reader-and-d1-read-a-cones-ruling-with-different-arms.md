---
id: the-reader-and-d1-read-a-cones-ruling-with-different-arms
kind: issue
title: The contact reader and D1 read a cone's ruling with different arms, and disagree near the apex
status: closed
opened: 2026-12-20
priority: P1
cost: M
design: true
closed: 2026-12-23
pr: 9695
---

**What happens.** Along a line carrier on a cone (a ruling), the whole-edge
contact reader (PR 9514) gives the cone the arm `f64::MAX`, at
`crates/geom-brep/src/curvature_arm.rs:92-99`. Its reason: a cone's normal
does not turn along a ruling. D1's station fold still uses the cone's
parallel radius, at `crates/geom-brep/src/dihedral.rs:1395`
(`curvature_lever_arm`), and that radius falls to zero at the apex. Near
the apex the two then decide opposite classes for the same edge. This
breaks C7's "the tangency band is the same angle at a point and over a
stretch" (`crates/geom-brep/README.md`).

**Probe** (review delta2 of PR 9514, at
`/root/.local/share/cad-work/r9514/review-delta2.md`, MAJOR D1). The cone
has α = 0.5 with its apex at the origin. A plane through the apex is
turned by θ about the ruling. Reach is exactly 1, the span is
(1e-4, 1e-3), and the witness band is zero 1e-9, escalate 1e-8.

At θ = 1e-7 and at θ = 3.3e-7:
- D1 reads Smooth at every station.
- `pair_contact_class` reads `Err(Contrary)` with tangency and
  `Ok(Some(Positive))` without.
- `must_carry_over_edge` reads `InBand(Span)`.

The outcome today is conservative: the edge is refused, or left unmarked.

**The question.** Which arm is right for a ruling? One option puts the
ruling's flat arm into D1 as well. The other keeps the parallel radius in
the reader, which brings back the cone-apex escalations that the flat arm
removed. Two Opus designers weigh it (`docs/prompts/designer.md`), and Ev
rules if the answer changes D1's ratified reading.

**Fork outcome (2026-12-20).** Both designers (reports at
`/root/.local/share/cad-work/cone-fork/report-A.md` and `report-B.md`)
agree: D1's arm is right and the reader's flat ruling arm is wrong. A
ruling's zero turn is a fact *along* the edge and belongs to the turn
bound, while the band's arm is read *across* the edge
(`[tolerance.epsilon]`, 1/κ_rel). The cone-apex refusals that the flat
arm removed came from bounding one arm over the whole edge, which is 0 on
an edge that reaches the apex. They did not come from the parallel
radius. The fix is code only:
1. Retire the flat ruling arm. `arms_along` becomes the bound of
   `curvature_lever_arm` over a stretch.
2. Read the arm per piece of the cover, so the reader decides D1's margin
   `sin θ(t)·r(t)`. On a cone's ruling, `r(t) = |t − t_apex|·|v⊥|` is
   multiplied into the piece's sine form.
3. An apex end is read one order down by C7's existing end rule.

D1's text is unchanged. C7's "where the sine reaches the band" is to say
"the dihedral's margin (its sine at its arm)". Designer B's prototype is
at `/root/.local/share/cad-work/cone-fork/report-B-prototype.diff`.

Out of scope here:
- The end rule's concession is filed as
  `a-closing-creases-end-read-concedes-an-in-band-stretch-longer-than-eps`.
- A decided `Contrary` relayed as `Span` (`edge_wedge.rs:878`,
  `boolean/mod.rs:4937-4945`) is folded into this row's implementation.

**Built (lane `embedsmooth/cone-arm`).** The flat ruling arm is retired:
`arms_along` is `curvature_lever_arm` bounded over a stretch. The cover
decides each piece at the arms over its own stretch (`AlongFaces`), and
a cone along a ruling carries its parallel radius as an exact factor of
the piece's margin (`Ruling`), read one order down only at the apex.
A decided `Contrary` reaches `MixedStations::Contrary` at check 4,
must-carry and the boolean (`MixedSeam`, a kernel fault), not `Span`.
Probes P1–P5 are four rows in `edge_wedge::cone_ruling_rows` (P1 and P2 share one).
