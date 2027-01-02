---
id: main-red-a-graze-of-a-far-centred-conic-is-read-wrong-by-a-plane-at-every-seed
kind: issue
title: Main red: a graze of a far-centred conic is read wrong against a plane, at every seed tried
status: closed
opened: 2026-12-26
priority: P1
cost: M
closed: 2026-12-26
pr: 11694
branch: boxfinish/a-second-cuts-ties-are-ties
---

`curve_face::pose_rows::a_graze_of_a_far_centred_conic_is_read_wrong_nowhere`
(`crates/geom-brep/src/curve_face/pose_rows.rs:781`), a slow-set fuzz row, is red on
main at `d9dbe505650`, ε 1e-9. It counts the poses of an ellipse grazing a plane that
`curve_face::pose` answers definitely and an exact oracle says otherwise. It wants none.

At `CAD_FUZZ_SEED=0x24321e1ac93f8431`, of 2,000 poses each:

| `far` | held at its centre: wrong / past the escalation / definite | on its arc |
|---|---|---|
| 1e4 | 25 / 0 / 1031 | 8 / 0 / 973 |
| 1e5 | 120 / 0 / 1147 | 89 / 3 / 1128 |
| 1e6 | 182 / 105 / 1829 | 114 / 52 / 1828 |

Seeds 0x1, 0x2 and 0x3 read alike on PR 11234's head with that main merged in, and
PR 11234 changes none of it: at the first seed its six counts are main's.

**PR 11260 turned it.** At its merge's first parent (`8c4785e1ffb^1`) the row passes
at all four seeds; at the merge (`8c4785e1ffb`) it is red at all four, with the counts
above at the first. By reading, the arc's heights come from its cover about the span's
start since then (`span_over` in `curve_face/pose.rs`), and came from
`Conic::extent_along` before. That change was not taken out alone. No body was looked
for that comes out wrong by it.

The row read none wrong when PR 7553 merged
(`work/germ/the-plane-arms-harmonic-amplitude-rounds-at-a-far-centred-conics-reach.md`,
closed), and the counts at 1e4 and 1e5 are of the size that row gives for the belly
before that PR.

## Read 2026-12-26 (nothing run)

Why would reading from the span's start be wrong here? `span_over`
(`crates/geom-brep/src/curve_face/pose.rs`) returns `height + low` and `height + high`: the start's
offset from the plane, and the cover's range from that start. Its doc rests this on "The start is
near the run". The row's span is the whole turn, `(0, TAU)` (`far_centre_conic_grazes`), and the
graze is at a random angle (`far_graze_rows::graze`), so the start is mostly of the order `far` from
it. Both terms are then of that order and cancel to a gap of the band's.
The cover does not save it: for a conic held at its centre `Cover::support_from`
(`crates/geom/src/cover.rs`) says its rounding goes with the stored point's distance from the point
read from, here the semi-axis. At 1e6 one rounding is about 1e-10, far over the row's band (ε 1e-12,
`far_graze_rows::band`; the text above says 1e-9).
At `f64` the result feeds `arc_off_the_plane`, whose definite answer is `Apart`, so the wrong ones
are likely all `Apart` where the conic meets the plane. The row prints no split by answer.
Next step: print that split, then try the cull only where the start's distance from the run's
nearest point is small, or not at all on a long arc, leaving those to the arm.
`Conic::extent_along` was not compared digit for digit.

## Closed (2026-12-26)

Every wrong answer was `Apart`, by `arc_off_the_plane`, as the reading above has it. At seed
0x24321e1ac93f8431 the worst pose at 1e6 has its nearest point 1.85e-10 past the plane, and there the
start's height is -2.1e4 and the cover's range from it is of that size: their sum is rounded by more
than the graze.

The run's heights are now the conic's own, and the crest or trough that it holds is the belly
`R − |d₀|` read to its own digits (`conic_extremes`), which is what the arm reads. So the bound, which
is asked first, and the arm say one thing of a graze. No poses are left out by size. The counts of
`Isolated`, `Apart` and undecided at that seed are those with the bound taken out, in each of the six
cells: no definite answer is lost to the cure.
