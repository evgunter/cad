---
id: blend-contact-carriers-re-derive-the-directions-their-plan-held
kind: issue
title: "A blend's contact carriers and strip frames re-derive from placed points the directions the plan already held: a chamfer's support trim, a corner or seam arc's u_ref, a band's rim phase, the strip and chord frames"
status: open
opened: 2026-11-14
priority: P2
cost: M
---


Found by BOXFINISH's sweep for its unit `boxfinish/sweep-frames` (the sweep doors keep the frames they are handed; `work/boxfinish/the-extrude-mints-its-plane-normals-and-a-cylinders-u-ref-through-arithmetic-over-the-box.md`). A survey of the shape "a stored direction re-derived from points the construction placed", not measured over a box.

**Sites** (as of main `2c843a2e`):

- `crates/sweep/src/blend/surgery.rs` `attach_contact`, `ContactCarrier::Chord`: `Curve3::line(p0, (p1 - p0) / len)` is the stored carrier of a chamfer's support trim (`open/planar.rs` `blank_phase` picks `Chord` for `BlendKind::Chamfer`). The plan held the strip's trimline (`arms.rs` `chamfer_strip`, `geom::Line { origin: foot_a, dir: tau }`); a fillet in the same place passes `ContactCarrier::TrimLine`.
- `attach_contact`'s arc arm: `u_ref = flat(p0)`, `(p0 − center)` normalized, for `CornerArc` (the feet are `c + r·n_i`; the support normals `n_i` were held, `corner_ball`), `SeamArc` and `Section`; and with no plane, the axis is `(u × w).normalize()`.
- `surgery.rs` `rim_phase`: `radial = (fp − ca) / sa`, stored as the torus `u_ref`, `fp` a point of the scaled trim circle whose frame radial at `t0` was held; `rim_phase_annulus` the same off the host circle.
- Scaffolds a restate replaces, same shape: `junction.rs` `MixedTrim::spec` (`line_between` over a held line), `open/ruled.rs` `ruled_phase`, `open/planar.rs` `blank_phase` (`None => line_between`), `junction.rs` `strut_foot`, `open/planar.rs` `overrun_cut` (unconfirmed).

**Why it matters.** Over a parameter box the quotient carries the feet's width into a direction the plan held exactly, and tier 3 then reads that width as tilt or length (the class BOXFINISH measured on the extrude: a cap normal read `±0.2` of tilt it does not have).

**Repair shape.** Pass the held direction to the carrier (the trimline, the support normal, the frame radial) instead of re-deriving it from the feet, as `TrimLine` already does for fillets.

- 2026-11-15 — **Sites this row omitted** (the review of PR 6972, reviewer r1; read at `boxfinish/sweep-frames` after merging main at `dbb21b4a`, line numbers as of then). Each mints an edge by `EdgeCurveSpec::line_between` over two points the blend placed, so its direction is the points' difference over its length:
  - `crates/sweep/src/blend/surgery.rs:4915` (`line_between(pf, pv)`), `:4536` (`line_between(fp_i, fp_j)`), `:4596` (`line_between(p1, p2)`), the last two a `MefSite::Chords` split;
  - `crates/sweep/src/blend/junction.rs:720` (`line_between(merged.start, merged.end)`), a merged line restated from its two ends;
  - `crates/sweep/src/blend/open/end_face.rs:1262` and `open/planar.rs:1187`, `:1343`, `:1763`, each a `MefSite::Chords` chord.

  Most are scaffold chords that cut a face and are killed or restated before rest, as `junction.rs`'s `MixedTrim::spec` above; whether each survives to rest, and so whether its direction is read at rest, is the first thing to settle per site.

## Merged from `a-blend-arcs-seam-reference-is-read-off-its-vertex-less-its-centre` (2026-12-24, tracker clean-up)

*blend surgery reads radius- and setback-scale directions off body-scale points (the corner/seam arc, the strip frame, the chord frame)*

### What

The blend surgery re-reads a direction it already knew, as the
difference of two points of the body's size that lie a radius or a
setback apart. Each such read keeps only the digits that radius leaves.
At `Interval`, a point enclosure of width `w` becomes a direction of
width about `w / r`, ten times wider at `r = 0.1` on a unit body.

`onecopy/p0-sheared-fillet` (PR 6533) re-posed four sites of this
shape: the band cylinder's `u_ref` (`arms::SupportTrace::foot`), the
ruled arm's, the perpendicular cap circle's (`open::end_face`), and the
foot line's carrier. That last one is `attach_contact`'s
`ContactCarrier::TrimLine` arm, which now carries the stored trimline
instead of `line_between` its vertices. The foot line's read was red at
1e-12 at shear −0.8 (+0.8 peaked at 0.92e-12, green), with envelope 1.01–1.04e-12. These remain:

- **`surgery.rs` `attach_contact`, the `CornerArc` / `SeamArc` arm.**
  It sets `u = (p0 - center).normalize()` and
  `w = (p1 - center).normalize()`, where `p0` and `p1` are stored
  vertices at the radius from `center`. The direction has no other home
  at this site: only the vertices' positions reach it. A re-pose
  carries the foot direction from where the vertex is born (the corner
  ball's `±n_i`, the band's `u_ref`), as `TrimLine` now carries its
  line.
- **`surgery.rs` `strip_frame`.** It sets
  `m = (origin - mid).normalize()`, the trimline origin less the
  edge's midpoint, at setback scale. The arm knows `m`: it is the
  support's in-plane direction from the edge to the foot.
- **`surgery.rs`, the ring-clearance pass's chord frame**
  (`d = (t - o).normalize()`, `off = x - o`,
  `m = (off - d * off.dot(d)).normalize()`). `off` is a foot less its
  station, again at setback scale.
- **`open/end_face.rs` `EndCut::plan`'s `round`.** It reads
  `turn = (foot_a - center).cross(foot_b - center)` for a sign only.
  The shape is the same but harmless: the sign is a radius-scale
  quantity read far from zero.
- **`surgery.rs` `attach_contact`, the `Chord` arm, as the chamfer
  strip's support trimlines reach it.** `planar.rs:564` pushes the
  chamfer's trimlines as `Chord`, and `surgery.rs:5333-5336` re-reads
  τ as `(p1 - p0)/len`, though `chamfer_strip` stores each as
  `Line { foot, tau }`. Both faces are planes, whose envelope is
  affine, and every chamfer row in the PR 6533 delta review's ladder
  was well clear. It is the same copy, though, and the fix is the same:
  carry the stored line as `TrimLine` does.

None is red today at the rows this lane ran (the sheared ladder at
shears ±{0.1…0.8}, `ci` at the default ε and 1e-12). The arc arm is
the first suspect when a corner or seam arc next escalates its
envelope.
