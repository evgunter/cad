---
id: an-oversize-second-fillets-refusal-prints-its-predicate-and-not-the-size-that-fits
kind: issue
title: a second fillet that is too large is refused with a predicate name and a float margin, and not the size that would fit
status: open
opened: 2026-12-23
priority: P2
cost: M
refs: [editor-core-refusals-say-metres-and-carry-their-lever-as-prose]
---

## Finding

From an exploratory drive (`crates/viewer/examples/drive.rs`, 1280×800, main at `0561d22df`), and run a second time from a fresh start.

On a 60 × 40 × 30 mm box with 4 mm vertical corners, shelled to 2 mm,
the bottom rim rounded at 2 mm:

> the fillet op refused: the rolling-ball spine folds at radius 0.002 m
> (margin 3.0357660829594124e-18 m (fillet3_spine_regularity decided zero;
> band (1e-9, 1e-8)) at lever arm 0.002 m). Recourse: reduce the fillet
> radius below the spine's own curvature radius; no tolerance a run admits
> decides this curvature headroom

And on the sharp box shelled to 2 mm, its vertical outer edges rounded at
7 mm:

> the fillet op refused: a ring or edge lies in the part of a face the blend
> cuts away with the material it removes (margin -7.106781186547729e-5 m
> (fillet3_ring_clearance decided negative; band (1e-9, 1e-8))). Recourse:
> reduce the blend size, or move the feature clear of the part of the face
> the blend replaces; …

Both decisions know the size that would fit: under half the 4 mm corner in
the first, and just under 7 mm in the second (6 mm builds). Neither says it.
The person reads two float margins and two predicate ids, in metres in an mm
document, and finds the size by trying.

What it is worth copying: a first fillet that is too large says "50 mm
together, do not fit in the 40 mm", lights the face, and gives a `radius…`
button that puts the keyboard in the value. That is a clearance refusal told
through `geom_core::Story`; these two arms are not.

## Where it comes from

`BlendError`'s sentences in `crates/sweep/src/blend/mod.rs` (the spine's
near :2854; the ring's is the `RingClearance` arm). The margin's text is
`ClassifiedMargin`'s. The `fillet3_*` ids quoted above are gone: the name is
now derived, as `sweep::BlendDecision::FaceClearance`
(`a-chamfers-clearance-refusal-names-a-fillet3-predicate`, closed). It is
still a decision's name and a float margin, and not the size.

## Why P2

Rounding a box twice is ordinary and the message is unreadable, but "reduce
the fillet radius" is in it, and following that gets there.

## The rest of the class (2026-12-23)

`BlendError::story` answers for `FaceClearanceUncertified` alone. These
refusals name a smaller size too, state none, and are told by their
predicate, each through its recourse constant in
`crates/sweep/src/blend/mod.rs`:

| Recourse | Refusal |
|---|---|
| `FILLET3_RADIUS_RECOURSE` | the ball is wider than a support's curvature |
| `FILLET3_SPINE_RECOURSE` | the spine folds (above) |
| `FILLET3_KNIFE_RECOURSE` | the ball does not fit a knife's crescent |
| `FILLET3_BALL_ROOM_RECOURSE` | no ball touches both faces |
| `FILLET3_RING_RECOURSE` | a ring in the band's part of a face (above), a face the band meets |
| `FILLET3_INSIDE_RECOURSE` | a feature wholly inside the band's material |
| `FEET_CROSS_RECOURSE` | the band's feet cross where it ends |

The search that a clearance refusal states its size from (`answered`,
`crates/sweep/src/blend/build.rs`) reads the size asked where the refusal
gives it no place to start, so it could run for these as it is; what each
costs, and which of them it would answer, are not measured.
