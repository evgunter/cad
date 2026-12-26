---
id: check-6-passes-an-analytic-curved-face-whose-side-it-does-not-read
kind: issue
title: Check 6 passes a cylinder, cone, sphere or torus face whose side it does not read
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-26
pr: 11204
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

## The torus is read by a count, not face by face

A torus face's loops encode no side: the chart is closed both ways and has
no singular point, so the rest of the torus is as good a face. A small piece
off a donut with one torus face, turned, *is* the rest of the donut, to the
last digits of its volume. So there is nothing to refuse for a torus face
whose side is not read. What is left of this row is the cylinder, the cone and
the sphere, and the thin torus face of the last section.

What a turned pair of torus faces has wrong is an overlap, and check 6 and
the measurement count it (`geom_brep::props::quad::region_cover_by_area`,
`crates/geom-brep/README.md`, C12). Before, a torus (major 1.5, minor 0.5)
less the half space `x ≥ 0.5`, its two torus faces turned, passed
`topo::finish` at volume 10.3009, twice the torus's 7.4022 less the piece's
4.5035; so did a donut with a round rod's hole through its tube. No kernel
door is known to make one, and no STEP file that was tried does. A file can
state a band with no seam by the wrong bit, which overlaps nothing and passes at
a wrong volume (`the-at-rest-gate-certifies-embedding`).

Two regions of one torus that share no edge are not counted together:
`two-regions-of-one-surface-that-share-no-edge-are-not-counted-together`.

## What is left, by the survey

Over the fast sets of `topo`, `sweep`, `editor-core` and `step-import`
(2026-12-25, `2d4c40d2985`, ε 1e-9; 9678 distinct face states of sound
bodies), the faces besides the torus's whose side is not read:

| faces | why |
|---|---|
| 12 cylinder | the closed form refuses the ellipse, and the lane's mean width is in band (3e-9 to 8.4e-9 m) |
| 5 cone | the closed form does not read a hyperbola, and a cone has no lane |
| 2 sphere | one loop with a cusp, one whose turn at a pole is in band |

94 sphere faces whose seam region encodes no side, 468 whole spheres and 62
spindle sheets are read as encoding none. The 94 are not sorted yet into
lunes and caps.

## Moved to rows of their own

- `check-7s-negative-volume-at-the-walk-is-pinned-by-no-row`
- `a-torus-face-too-thin-to-have-a-side-has-its-bit-held-by-its-edges-alone`

## A sound torus face was refused too

PR 11058's reviewer built a donut with a notch by hand: its torus face is the
rest of the torus round the notch's four-sided rim. Check 6 refused it as
`CurvedSenseInverted`, in 120 of 120 random four-sided holes and 60 of 60
L-shaped ones, because a loop of arcs has a closed form and that took the loop
as the side of its disc. The volume's closed form took it so as well.

No torus face's loops are asked for a side now
(`geom_brep::props::boundary_material_sign_loops`), and the closed form reads
the face by its bit, as the lane does (`torus_face`). The notched donut is a
row of `a_torus_is_claimed_once.rs`. Tier 3 still refuses it, now by name and
as a limit (`a-torus-face-outside-its-loops-is-refused-until-the-at-rest-gate`),
since the same words describe a fillet with its bit wrong. The mesher does not
read such a face either
(`the-mesher-refuses-a-torus-face-that-is-the-rest-round-a-loop`).

Such a face then reaches the chart-region door, which refuses it by name
(`RestOfSurface`, PR 11121).

## What reads them now (2026-12-25)

Check 6 refuses a face whose side it does not read, and names it
(`ValidationError::CurvedSideUnread`, which was the spline faces'). The point
reader that spline faces have is general over a chart
(`crates/topo/src/spline_trim/side.rs`, `Chart`), and reads a cylinder, cone,
sphere or spindle face that neither the closed form nor the lane does
(`side/revolved.rs`). What passes with its bit unheld is what `NoSide`
(`crates/topo/src/validate.rs`) names: a whole sphere or sheet, a torus face,
and one loop that passes both poles once each.

Over the same fast sets (`b89f01374a`, ε 1e-9; 8261 distinct face states of
sound bodies) no face refuses as unread. The point reader agrees with the
closed form or the lane on all 5821 cylinder and cone faces that they read, and
reads the 18 that neither does. An earlier head refused one sound face, a
horn's lune: its two apexes are one place, and are told apart by the chart's
own `v` now (`at_poles`).

Loops that pass both poles close under either bit, since the lift takes the
turn at a pole by the face's bit and the two turns cancel. So the reader
counts their outlines (`one_outline`): a lune with a hole, or a band between
two circles that each pass one pole, is two regions under the wrong bit.

Left as it is:

- **One loop alone that passes both poles and is not shown to pass each once**
  (one of them twice, or a corner in a pole's band) refuses as unread where the
  seam region does not read it (`CurvedSideWhy::BothPoles`). A ball less a cap
  at each pole, the two joined by a meridian, is one, and its region reads it.
  A ball's lune less a petal of one pole is another, and none does, so that
  body refuses; it was built by hand, and no suite's body has such a face. The
  sectors of the face at a pole would tell the side, but a loop that touches
  itself there can have one sector in another.
- **A sphere with a hole and no pole on its loop** is refused by the closed
  form under both bits. No public door was found that builds one: a whole ball
  about two axes, united with and cut by four square pegs and a round pin (20
  bodies), always keeps both poles on the rest's loops, by a meridian. Bodies
  built by hand are refused loudly.
- **The faces of one spindle sheet, all turned**:
  `turned-lunes-of-one-spindle-sheet-are-not-counted-together`.

## Closed by PR 11204 (2026-12-26)

A cylinder, cone, sphere or spindle face whose side no reader reads is refused
by name, and the faces that pass with their bit unheld are the ones that
`NoSide` names. The section above says what is left as it is, and *Moved to
rows of their own* links the remainders.
