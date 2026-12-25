---
id: an-obrounds-end-arc-clear-of-a-round-base-refuses-where-the-base-crosses-its-flats
kind: issue
title: A pin in a leaned slot refuses where it stands across the chord of the slot's end arc, though it touches nothing
status: closed
opened: 2026-12-25
closed: 2026-12-25
priority: P1
cost: M
---

Found by the review's probe on PR 10976's gate, 2026-12-25, as an obround post
under a round disc, and then run on the pose that people make: **a pin in a
slot.** A slab 1 high with an obround slot (half-length 1.5, end radius 0.5)
leaned by `(0.1, 0.05)`, and an upright pin standing in it, clear all round:

| pin | in the leaned slot | in the upright slot |
|---|---|---|
| radius 0.2 or 0.35, at 0 or 0.5 along the slot | builds | builds |
| radius 0.2 at 0.75 | **refuses** | builds |
| radius 0.35 at 0.75 or 0.9 | **refuses** | builds |
| radius 0.2 at 0.9, and either at the end arc's centre | builds | builds |

So it depends on where along the slot the pin stands. A pin in a slot is an
everyday part, and one that is moved along it stops combining for a stretch and
then combines again. The obround post on a disc of radius 1.05 refuses the same
way, with 0.07 between the disc's rim and the end arcs; that one is rare.

**What the refusal says** is `CurvedPairUnsupported` at the operand gate: the
elliptic face may meet the other's cylinder face, and the recourse is to reshape
the parts or to move the elliptic face clear of the other solid. The two are
clear already, so the recourse sends the user the wrong way.

**Why it did.** `crates/topo/src/census/elliptic_gap.rs` read each face by its
convex hull, and an end arc's hull holds its chord. A pin across the chord is
neither inside the arc's whole ellipse nor off the hull, at any height.

**What it reads now.** A face that is part of a turn lies on one side of its
chord, on a plane that runs along the rulings. So only the partner's part on that
side has to be inside the wall, and only the wall's part there has to be missed.
The flat sides are faces of their own, each with the pin a pair of its own: a pin
through a flat side is cut there, and one that meets the arc as well refuses.

*Not yet*: two walls that are both parts of a turn and hook into each other, each
through the other's gap. That is under 1 % of the clear pairs of such walls in
`elliptic_gap_fuzz`, and no part that people make is known to do it.

## Done when

The poses above build, a pin slides the whole length of a leaned slot without a
refusal, and a dense family of part-turn walls that a sampled oracle holds apart
is proved apart, as `elliptic_gap_fuzz` holds whole ones.
