---
id: an-edges-chart-arm-is-bounded-over-whole-knot-spans-so-a-wide-or-polar-span-gives-none
kind: issue
title: An edge's chart arm is bounded over whole knot spans, so a span that turns far or holds a pole gives no arm, and a plain crease is left unread
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Filed by BOXFINISH's lane on `an-undecided-contact-piece-is-logged-as-a-decided-touch-so-an-unread-crease-passes-in-silence`,
which measured it. It is one cause of the unread creases in
`an-unread-edge-is-left-unmarked-not-refused-at-rest`.

## What

The contact reader levers a crossing over the spline face's arm along the
edge (`curvature_arm::chart_arm_over`), and reads it from
`ChartArmCells::spans`: on an integral chart, one cell per knot span
(`patch_bound::cells_across_creases`; a rational chart's spans are already
cut `RATIONAL_CERT_SPLITS` ways). A cell whose normal is not bounded from
zero has no bounded curvature, and the arm is refused
`ChartArmRefusal::Unbounded`. The crossing is then unread however large the
faces' sine is.

## Measured

Sweep's tests at a39d052dbd, slow set included, `f64` and `Interval`. The
exclusions are the fuzz tests, `a_fillets_spine_token_reads_alike`, and the
lane rows of `cut_cylinder` and `die_composed_tour`. A piece counts where it
is decided no touch and its crossing is left unread. The sine is read at five
points of the piece, not over the whole edge.

| Group | Tests | Pieces | Least sine | Arm |
|---|---|---|---|---|
| Collapsed side or pinned corner | 13 | 166 | 0.2, undefined at the pole | `Unbounded` |
| Swaying, twisted and carvetail lofts, `r1_e2e_gauge_is_silent_on_an_honest_body_through_the_public_door` | 5 | 142 | 0.03 | `Unbounded`, and 1e-8 m on 16 pieces of the twisted loft |

In both groups the sine keeps one sign at all five points, so each piece is a
crossing. No arm was refused for a crease (`CreaseWithinReach`).

**The cause, checked by cutting the cells.** The same arm was read again for
all 308 pieces with each knot span cut 2, 4, 8, 16 and 32 ways
(`patch_bound::cells_refined`). Every chart is integral.

- **202 pieces get an arm** at some cut up to 32: every piece of the five
  lofts, and 60 of the collapsed-side ones.
- **106 get none at any cut**, all of them on collapsed sides. That the
  refusing cell is the one that holds the pole is inferred.
- **44 pieces of the twisted loft** get an arm only at 32 cuts, of 5e-6 to
  7e-5 m. Whether the wall bends that sharply or the bound is still loose is
  not known.

With the reader itself run on the cut cells, 308 unread pieces become 176 at
4 cuts and 158 at 16. The swaying loft and the `r1` body have none left at 4.
The 24 tests of the run pass either way.

## The likely shape

Two cures, one for each half:

1. Cut an integral chart's cells where a span's bound is refused, and only
   there, so that a chart whose spans are already bounded costs no more.
2. At a pole no cut helps, since the cell at the pole always holds it. The
   reader needs an arm that shrinks with the distance to the pole, or a
   reading of the edge's end there.

The arm is also read once per edge, at the middle, with the edge's half length
as slack. An edge that ends at a pole therefore takes the pole's cell for its
whole length. Reading the arm per piece of the edge would keep the refusal to
the piece at the pole.

`splice/the-chart-curvature-bound-over-reads-a-flat-chart-at-uneven-speed` is
the same bound read loose on a flat chart.

## Measured again after PR 9707 (2026-12-24): most of it is cured

PR 9707 cuts a span cell that bounds no curvature into quarters, and reads a
cell whose net lies in one plane as flat. "What" and "Measured" above describe
the reader before it. The same 24 `sweep` tests were run again at
`6ae19ab4db`, which holds PRs 9707 and 10275, counting each piece an edge's
reading is left undecided on. This count takes in pieces whose touch is
undecided, which the first did not.

| Group | Before | Now |
|---|---|---|
| Swaying and carvetail lofts, the `r1` body | 62 | 0 |
| Twisted loft | 80 | 56, on 1 test: 36 at `f64`, 20 at `Interval` |
| Collapsed side or pinned corner | 166 | 71, on 11 tests: 61 on the crossing, 10 on the touch |

All 24 tests pass. 28 of the 71 are on lunes and a pinned sub-arc, which the
first count did not have. Likely cause, not traced: PR 9707 reads arc rows,
which went to the turn bound before.

**What is left of the likely shape:** its second half, the pole, and the
twisted loft, which got an arm of 5e-6 to 7e-5 m only at 32 cuts. Why the 56
stay unread now was not traced.

## Answered in part (2026-12-24)

**More of the first cure is built**, and part of the second:

- A span cell at the points read is cut into quarters where its own bound
  lets the normal turn a whole turn across it, and not only where it bounds
  no curvature (`ChartArmCells::arm_within`). A normal's floor is read along
  its hull's point nearest zero as well as its mean direction, so far fewer
  cuts are needed.
- **Is the twisted loft's bend that sharp, or the bound loose?** Both, for
  the skinned scene's walls. Its least radius of curvature on the top rim,
  sampled, is 1.2 to 1.6 mm. The arm there now reads 0.4 to 0.8 mm at four
  cuts, against the 5e-6 to 7e-5 m read here at 32.
- **A pole on a wall ruled along its collapsed side** is read with the
  vanishing factor divided out (`PatchCell::divided`), so it bounds a
  curvature however near.

**What is left:**

- the poles that are apexes, whose curvature has no bound
  (`the-contact-reader-has-no-arm-at-a-pinned-corner-that-is-an-apex`), and
  the corners stored an ulp off
  (`a-pinned-arcs-control-points-part-by-an-ulp-beside-its-corner`);
- the arm is still read once per edge, so an edge that ends at such a pole
  takes the pole's cell for its whole length.

The pieces above were not counted again with this.
