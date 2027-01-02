---
id: a-frame-turned-by-zero-leaves-an-edge-pairs-distance-open
kind: issue
title: A solid drawn on the world's frame turned by zero leaves an edge pair's distance undecided, where one drawn on the world's frame does not
status: closed
opened: 2026-12-29
closed: 2026-12-29
priority: P2
cost: M
---

Met while writing the document of
`a-reference-in-band-stays-open-at-a-point-though-the-next-one-answers`,
2026-12-29, on main at `8f40a367d4` with that row's cure.

The document is `bell_on_a_stepped_rod` in `editor-core`'s
`a_half_ball_on_a_rod_certifies_interval.rs`, on the branch
`attempts/a-reference-in-band` (PR 12218, stopped): a rod less three part turns, and a
bell on it, driven over the bell's top in one leaf. Its solids that start at the
turn 0 are drawn on the world's frame, and it certifies at ±1e-9 and ±1e-6. Drawn
on that frame spun about its y axis by a turn of zero (`PoseDef::Spin`, `by` 0),
it is refused at both widths. Over ±1e-6 what is open is one name, three times,
at the last union:

`geom_brep::EdgePairPose::StandsApart`, enclosed in `[-2.0e-9, 9.9e-10]`.

The box moves nothing near it as far as is known, since the plain document is
clean at the same width. Not traced: which two edges, and whether the enclosure is
wide from the turn's own sine and cosine or from what is multiplied by them. The
document built the same way at another turn was not tried apart: one of its solids
is drawn on a frame turned by 2.3 − 2π in both.

**At the least ε the plain document has it too** (1.37e-12, the rod's step scaled
with the square root of ε): `StandsApart` is open three times in
`[-1.3e-8, 2.0e-8]`, the same over ±1e-9 and ±1e-6, so the box's width is not
what makes it. The stepped rod's row asks less there for this reason.

**To see it**: in `swept`, spin the frame whatever `from` is, and run
`a_bell_on_a_stepped_rod_certifies_in_one_leaf`.

## Closed (2026-12-29): the ends' meeting answers

The pair is a short step edge and the rim under it. An edge's line is read off its
two vertices (`straight_edge::course`), so its direction is as wide as their
rounding over its length. `line_conic` reads the whole rim's extent along it, a
radius off, which leaves the router's margins open. No smaller box helps.

The cure, for a line and a conic: a meeting that the ends found is a no, so the
question is not asked beside one; the spans' own bounds answer the same question;
and `EndToEnd` is not asked. The turned document then leaves nothing open of an
edge pair, at any ε and either width. With the rule of PR 12218 beside it, which
was stopped, it certified at ε 1e-9 at both widths; at 1.37e-12 nothing was open
over ±1e-9, and over ±1e-6 `profile::Gate::LineSpan` alone, enclosed in ±2.2e-12.
Without that rule a cone's reading keeps it open
(`a-reference-in-band-stays-open-at-a-point-though-the-next-one-answers`).

Only `Laid::lie` and `Laid::stand` read whether two lie end to end, both of two
lines. A box whose ends meet at some members alone has no found meeting, and asks.
What is left at the least ε is
`a-line-spans-gate-is-open-over-a-box-at-the-least-eps`.
