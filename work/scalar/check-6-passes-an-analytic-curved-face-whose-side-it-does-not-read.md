---
id: check-6-passes-an-analytic-curved-face-whose-side-it-does-not-read
kind: issue
title: Check 6 passes a cylinder, cone, sphere or torus face whose side it does not read
status: open
opened: 2026-12-25
priority: P1
cost: M
---

Filed from PR 10970's review (2026-12-25). Check 6 has two postures on a
curved face's sense bit (`crates/topo/src/validate.rs`, the curved arm):

- on a spline face, a side that is not read refuses (`SplineSideUnread`),
  unless the loops encode none;
- on a cylinder, cone, sphere or torus face, only a definite disagreement
  refuses. A side that is not read passes and leaves no finding.
  `ValidationError::CurvedSenseInverted`'s docs list the cases.

The second was taken from check 7 when the arm was built. It has not been
asked since whether it still fits. A planar loop whose turn is not read
refuses as well (`LoopTurnUndecided`), so the analytic kinds are the last.

## What to find out

- Which of the listed cases encode no side, and so have nothing to refuse (a
  lune, a rim-only cap), and which are a side that the kernel does not read
  (a boundary that no closed form parses and the rotational lane escalates
  on, a torus face that no closed form parses).
- How many sound bodies hold a face of the second kind, counted over the
  suites as the spline face's were
  (`a-mean-width-or-thickness-is-not-a-distance-margin`). A refusal is only
  worth it if there are none, or once they are read.

`work/topo/check-7-trusts-a-ray-through-a-face-check-6-left-undecided-where-the-walk-does-not-settle.md`
is the same gap seen from check 7.

A reader of such faces: the census's conformal patches
(`crates/topo/src/census.rs`, `sweep_conformal_patches`) hold a
wall against a wall, on a body that tier 3 passed, and `chart_region` orders
each by its sense. Where a sense is wrong and unread, `chart_region` refuses
the pair (`ChartRegionError::SenseInverted`), past the loop's own movement by ε.

## A torus face passes wound against its sense, and the body finishes

Measured 2026-12-25 at `9b37f8498b0`, ε 1e-9. A torus (major 1.5, minor 0.5,
about `y`) less the half space `x ≥ 0.5`, cut by `topo::subtract`: two torus
faces with spiric edges and two caps. `Body::revert`, then each torus face's
sense turned back (`Body::flipped_face_sense_for_tests`), so those two faces'
loops lie against their senses and every other face is sound.

`topo::finish` takes it. No check has a finding, and it measures as a body:

| body | volume | area |
|---|---|---|
| the piece, as cut | 4.5035 | 19.699 |
| the same, its torus faces wound against their senses | 10.3009 | 42.874 |
| the whole torus | 7.4022 | 29.609 |

The second volume is twice the torus's less the piece's: each torus face is
read as the rest of the torus, so the two overlap. `point_in_solid` answers
`In` in the part that was cut away. Cut at `x ≥ 1.2`, with one cap, the same:
8.8189 where the piece is 5.9855. A cut turned 0.3 rad about `z` passes the gate as
well, not measured.

**No other check stands behind it.** Check 7 reads the volume positive, so its
refusal of a negative one says nothing.

**P1** for this body: the at-rest gate vouches for a solid that is not one. P0
if a door that a user can reach makes it.

**What could make one.** No kernel door is known to. An imported file could
carry one (a face's `same_sense` is held as written, and a bound's orientation
goes into its loop); that was read, not tried.

## Check 7's rule for a negative volume is pinned by no row found

Check 7 refuses a volume that is definitely negative even where the rays read
the body upright (`plus_v_errors`, `crates/topo/src/validate.rs`). It is there
for a face wound against its sense whose side check 6 does not read, which is
this row's case. With that refusal taken out, `topo`'s fast set is green (6657
rows at `dc72b7e179a`). `topo`'s slow rows and `sweep` were not run so.

Twelve bodies were tried for one that it alone refuses, each with its curved
faces wound against their senses: three cuts of a torus, two of a ball, an
oblique cut of a cylinder, and `sweep::test_support`'s dome, lentil, lantern,
spool, bowl and domed cavity. Check 6 refuses all but the torus's, whose
volume is positive.

## A sound torus face is refused too (2026-12-25)

PR 11058's reviewer built a donut with a notch by hand: its torus face is the
rest of the torus round the notch's four-sided rim. Check 6 refuses it as
`CurvedSenseInverted`, taking the loop as the side of its disc. The same in 120
of 120 random four-sided holes and 60 of 60 L-shaped ones. The spiric loops of
the section above have no closed form, so those faces pass unread; a loop of
arcs has one, and it reads a side that the loop does not state.

So the census's PR also takes the torus's non-winding loops off that reading.
`the-region-door-reads-the-rest-of-a-torus-as-its-hole` goes first, since such a
face then reaches that door.
