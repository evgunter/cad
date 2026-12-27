---
id: a-split-spline-edges-image-stands-a-turn-from-its-pieces
kind: issue
title: A Boolean that cuts a spline running round a cylinder refuses it as an image that misses, where the image is a whole turn off
status: closed
opened: 2026-12-27
closed: 2026-12-27
priority: P1
cost: M
branch: lathe/split-image-turn
refs: [a-swept-pipes-joint-cut-on-its-second-half-refuses-as-a-lifted-image]
---

Found by a review of the elliptic walls (branch `lathe/review-a`, M1), and
reproduced on main `2679730657` with round cylinders alone.

## Finding

A pin of radius 0.5 whose one seam is a spline that runs round it, or that
strays from the seam and returns, met with a level plate and with the plate
taken from it. Of 180 random pins (six kinds of seam, the seam's place, the
height and the plate's drawn), 360 ops at 1e-9: 182 built and 178 refused, all
with `CrossingInsertion { DescriptionUncertified { StatedImageMissed } }`,
"definitely exceeds the tolerance band". No volume was wrong.

## Cause

`EdgeCurve::split_specs` (`crates/geom-brep/src/certify.rs`) hands each piece
its parent's chart image. A projected image is certified as a row is
(`placement_terms`, `crates/geom-brep/src/pcurve_cache.rs`), against the image
that the mint places over the piece's own span, by its middle
(`Placement::over`). Where the piece's middle lies in another turn than the
parent's, the two are one curve a turn apart, and the piece refuses as a lifted
copy. `EdgeCurveSpec::placed` already gave a shared row its piece's turn
(`work/importgate/a-swept-pipes-joint-cut-on-its-second-half-refuses-as-a-lifted-image.md`),
and passed a chart image by, holding that every copy of one names the same
curve. That is so of a closed form, whose certificate is its residual in space,
and of a net on a closed spline chart, which its certificate places. It is not
so of a projected image.

## Closed

`EdgeCurveSpec::placed` places a projected chart image too
(`Pcurve::names_a_turn`), by the derivation that the piece's rows and its
certificate use. The certificate is unchanged, and still refuses an image that
misses and a lifted copy. The same 360 ops: 360 built, none refused, none
wrong.

An edge on a periodic cubic has its image drawn on the clamped view of its own
interval, so `placed` derives on that view, for a shared row as well. On the
stored loop the derivation has no lane and is a panic.

**The doors:**

| door | |
|---|---|
| `Body::split_edge`, and through it the Boolean's crossings | places both pieces |
| a Boolean's join, a moved face's re-anchored neighbours | places what they state; no projected image reaches either today, since the join takes images of an iso family alone, and a spline seam's face refuses the move first (`VertexDisagreement`) |
| the shell's rim (`re_anchored`, `shell.rs`) | not changed: a spline seam refuses the shell first (`TogetherAxialEdge`) |
| the mirror | placed them already, by the same test |

Rows: `crates/geom-brep/src/pcurve_cache/respanned_image_rows.rs` (cylinder,
cone, sphere and torus, at `f64` and `Interval`, and the turns at a dual) and
`crates/sweep/tests/a_spline_seam_on_a_round_wall_is_cut.rs`.
