---
id: a-swept-pipes-joint-cut-on-its-second-half-refuses-as-a-lifted-image
kind: issue
title: A pipe swept as a straight and a bend refuses any cut that crosses the second half of its joint: the child edge keeps its parent's row image, and the certificate places that image by the child's own middle, a whole turn away
status: closed
opened: 2026-12-26
closed: 2026-12-26
priority: P0
cost: E
---

Found by IMPORTGATE's lane of PR 10659, following its review's m4 (cuts across
a pipe's tangent joints). Read on main `47e40f0185` at ε 1e-9; the same cuts
refuse on `8d3016da3a` (2026-12-24), so it is not a regression of the days
between.

## Finding

`path_sweep` a disc of radius 0.25 m along a line of 1 m and a bend of ring
radius 1 m and 1 rad. The joint is two half circles, `y > 0` and `y < 0`, each
stored as a shared row. Subtract a box that crosses the joint:

| the box crosses | answer |
|---|---|
| the first half alone (`y > 0.175`) | builds |
| the second half alone (`y < −0.175`) | refuses |
| both, over `x > 0.14` or over `x < −0.075` | refuses |
| the pipe 0.53 m before the joint, or 0.31 and 0.62 rad past it | builds, on any side |
| the pipe whole, beside the joint | builds |

The refusal is `CrossingInsertion { DescriptionUncertified { Row { Image(MapResidual) } } }`
on the second half's edge. So does a 0.06 m drill at the joint. It hits **every
swept elbow tried**: tubes of 0.01 to 0.25 m, rings of 0.03 to 2 m, the straight
first or the bend first, at rest and turned 0.7 rad (32 bodies; on each, the four
of five cuts that cross the second half).

## Cause

The second half's images over `[0, π]` are `v = 2π − t` on the torus and
`u = π + t` on the cylinder. A split child keeps its parent's image verbatim
(`EdgeCurve::split_specs`, `CurveSelector::repinned`,
`crates/geom-brep/src/certify.rs` and `description.rs`), and is certified by
`PcurveCache::certify`, whose placement terms (`placement_terms`,
`crates/geom-brep/src/pcurve_cache.rs`) compare the stored image with the one
the mint places **over the child's own span** (`Placement::over`, by its
middle). Where the child's middle falls in another turn than its parent's, the
two are the same curve a period apart, and the child refuses as a lifted copy.

Certifying each stated image on the two pieces of a cut directly, at five
places along the edge (0.1, 0.4, 0.5, 0.7 and 0.9 of it):

- the first half: all twenty certify;
- the second half on the torus: the piece `[0, t]` refuses at `FidelityV` for a
  cut at 0.1, 0.4 and 0.5;
- the second half on the cylinder: the piece `[t, π]` refuses at `FidelityU` for
  a cut at 0.4, 0.5, 0.7 and 0.9.

So no cut of that edge certifies on both walls. In the Boolean the refusal is
named `MapResidual` since the days above, where it was the fidelity term; that
is not traced.

A lifted copy is refused so that a face's loop stays in one sheet, and an edge's
description states no sheet. So either the split restates each image in the
child's own turn, or a described row is not read for its sheet. Not weighed here.

## Which joints refuse

Each body cut by, and intersected with, a half-space through the joint, a notch,
a corner, a drill along `y` that runs out of the wall (`x` 0.15 to 0.27 on a
radius of 0.25), and a plane at the joint: ten readings. **Row** counts this
row's refusal, *own* on the body as built and *back* on its own STEP file read
again.

| body | row, own | row, back | other refusals |
|---|---|---|---|
| elbow, swept | 6 | 6 | none |
| elbow, a bar and an arc united | 0 | 8 | 2, `EdgeInFace { CarrierUnread }` |
| two equal bends united | 0 | 0 | none |
| two unequal bends united | 0 | 4 | 2, the same |
| bend on a flare, united | 0 | 8 | 6, `TangentDriftUnargued { Torus }` |
| bend on a taper, united | 0 | 0 | 6, `GermSectionOpenConic` (the box cuts the cone in a hyperbola) |
| boss, its foot filleted; the same united from a flare; its tip filleted | 0 | 0 | 1 each, the drill's common, the same |
| capsule, revolved; and united from a bar and a ball | 0 | 0 | 1 each, the same |
| ball-nosed bore, by two cuts; and by one united tool | 0 | 0 | none |
| cone rounded by a ball | 0 | 0 | 2, `GermSectionOpenConic` (the half-space cuts the cone in a hyperbola) |
| slot, drawn; milled by three cuts; link of a block and two bars | 0 | 0 | none |

A pair (`OnPair`) or a tangency states no image, so a joint left by a union
splits. An import states its joints as shared rows, which is why the united
elbow answers and its re-import refuses.

The `EdgeInFace { CarrierUnread }` refusals are
`an-unread-rider-related-only-by-its-own-vertices-refuses`'s kind; whether they
are its case is not read.

The bend on a flare as united is TANG's: its joint is a tangency along a
meridian of the bend's torus, off that torus's axis, whose drift had no argument
when the table was made
(`work/tang/the-off-coaxial-torus-and-cone-drift-bound-has-no-soundness-argument.md`,
closed: `TangentDriftUnargued` is gone, and those six cuts now build but for the
drill's, `work/tang/a-section-curve-that-ends-on-a-tangent-joint-reads-unread-against-the-wall-across-it.md`).
Read again from STEP the joint is a shared row, so it refuses by this row
instead.

## The cure's place

The face's own rows already follow the rule: a child's row is the placement over
its own sub-interval, derived as the mint derives it (C4; `split_cache`,
`crates/topo/src/pcurves/site.rs`). The edge's description does not.

**Done when** the elbow above answers the five cuts, on either half and at three
ε, with the volumes of the two sides summing to the whole, and its re-import
answers them alike.

## Closed

The split places the row where the child's interval is known: each image is
derived again over the child's own span, by the derivation that the certificate
compares it with (`EdgeCurveSpec::placed`, `crates/geom-brep/src/certify.rs`).
The certificate is unchanged and still refuses a lifted copy.

**A second cause stood behind it.** A Boolean describes the edges on its seams
again. Where a joint's own row was among them, a smooth reading replaced it with
a tangency, which a meridian joint of a torus cannot certify
(`TangentDriftUnargued`, TANG's row above). A box that stops a little short of
the joint's vertex met it. A shared row of the edge's own two walls now stands
(`describe_edges`, `crates/topo/src/boolean/ops.rs`).

**The doors that state an edge's row over another interval:**

| door | |
|---|---|
| `Body::split_edge`, and through it the Boolean's crossings, sectioning and the blends' splits | places both children |
| a Boolean's join of two pieces into one edge (`joined_spec`) | places the kept piece's row over the whole |
| a moved face's re-anchored neighbours (`plan_reanchors`, `replace_face.rs`) | places it over the new ends |
| the shell's rim (`re_anchored`, `shell.rs`) | no shared row reaches it: every edge there is a seam, with both faces on one chart |
| the offsets' and the draft's moved boundaries (`Redescription::TakesCurve`) | not changed: no shared row with a moved end was found to reach it |
| a rigid move, a mirror, a graft, a Boolean's combine | the interval does not move |
| an import | states each row over the edge's own span |

**What answers**, in `crates/step-import/tests/a_pipe_is_cut_across_its_joint.rs`:
eight sizes of elbow, the bend first and last, at rest and turned, each cut by
and met with eight tools, natively and read back, the volumes against integrals
over the section. The suite holds a part of that table and the whole was run
once. All 256 pairs of an elbow and a tool answer at 1e-9 and at the least ε. At
1e-6, 255 do; the other is a drill through a pipe of 12.3 mm, whose section with
the torus is undecided there. Tools a sixth of the tube radius long are undecided
at 1e-6 on small pipes, and equally on a pipe united from a bar and a bend, whose
joint is no row: over so short a stretch the bend leaves the bar by less than the
band.
