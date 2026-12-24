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
