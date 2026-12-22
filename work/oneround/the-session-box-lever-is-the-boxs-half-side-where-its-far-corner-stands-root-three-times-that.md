---
id: the-session-box-lever-is-the-boxs-half-side-where-its-far-corner-stands-root-three-times-that
kind: issue
title: Lever::session_box() is the box's half-side E where the box's far corner stands √3·E from its centre, so the universal arm is shorter than the region it governs
status: open
opened: 2026-12-01
priority: P2
cost: M
---


## The finding

Raised by `oneround/sizes-from-geometry` (PR 7628) as its Z8(c), from its delta
read's note that the tree has two session-box doors differing by √3.

`geom_core::Lever::session_box()` (`predicate.rs`) is `SESSION_BOX_EXTENT`, E =
1e3 m: "the conservative universal arm where no geometry is in hand". The box is
the cube of half-side E about the origin, so its far corner stands √3·E from the
centre, and from a point `d` out it stands `√3·E + d`
(`geom_core::tolerance::session_box_reach_from`, which PR 7628 added and rounds
outward). `crates/geom-core/README.md`, "Float rounding": "A lever is never
shorter than the region its verdict governs". A Zero levered at E over the whole
box is read at an arm shorter than the box by √3.

## Where it is read

21 uses in 9 files on main at `3d9e7decae` (`git grep 'Lever::session_box'`):
editor-core's `mate/value.rs` (5; among them the gesture read-back, which has
its own row on ONEHOME) and `mate/turn.rs` (2), geom-core's
`linalg/rigid_motion.rs` (4), topo's `session_box.rs`, sweep's `skin.rs`, and
tests and an example.

## The fix, and what it moves

The arm of "the whole box, no geometry in hand" is the box's far distance from
the site the datum is read at: √3·E at the centre, `session_box_reach_from(d)`
from a point. One door, read from above. A longer lever makes a Zero harder to
read, so a unit that converts the 21 uses counts every outcome that moves at
three ε, and a class of valid bodies that newly refuses goes to Ev before it
lands (PR 7140).

With PR 7948's text (a tilt times a lever alone proves no definite sign) a
reader that takes a definite sign at this arm is a second question for the same
unit: list which of the 21 do.

## Found again, by `formwords/unobservable-over-the-box` (PR 8017, 2026-12-02)

Filed a second time as `lever-session-box-is-the-boxs-half-width-not-a-bound-on-a-distance-in-it`, closed as this row's duplicate on 2026-12-04; what it adds:

- Two arbitrary points in the box stand up to `2√3·E` apart, so where a verdict's extent is two in-box points the door understates by up to `2√3`, not `√3`.
- The box lever is spelled four ways, each by hand: `Lever::session_box()` (`E`); `session_box_reach_from(d)` (`√3·E + d` from above, read by `mate::value::selection_reach`); `Arm::over_the_session_box(times)` (`times` × the diameter, `editor-core/src/mate/coset.rs`, which reads the diameter as `session_box_reach_from` about the box's own far corner); and the test row `a_selected_charts_pole_band_is_levered_at_the_session_boxs_reach` in `mate/value.rs`, which spells its arm `session_box_reach_from(offset) + offset` by hand and not through the door the code it tests reads. One door, or one module holding each reading with the verdicts it serves, leaves one place to change.
- Its site list (non-test code, by grep): `editor-core/src/mate/value.rs` (`read_back`'s chart), `mate/turn.rs` (two), `geom-core/src/linalg/rigid_motion.rs`, `sweep/src/skin.rs`, `pncad/examples/sweep_start_frame_and_roll.rs` (four).

## A site added by `formwords/slide-verdicts-at-the-placement` (PR 8226, 2026-12-04)

- `editor-core/src/mate/value.rs`, `slide_lever`: a placement's slide verdicts other than the stand-off — its written slides' span, one verdict since `msolve/one-slides-span-decision` (`span` through `Chart::span`, and `independent` for an unmated bundle, `MATE_SLIDES_INDEPENDENT`; `mate_chart_slides_span` is gone) — are levered at `Lever::session_box()`, `E`, read from below because each claims a definite sign. The unit converting the 21 uses takes these with them, and answers there whether a definite sign at this arm is sound (PR 7948's question above): the freedom these verdicts govern ranges wherever the copy may stand in the box.
