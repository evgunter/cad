---
id: a-steep-edge-over-a-smooth-rim-leaves-its-pair-window-open-at-every-distance
kind: issue
title: A steep edge that crosses the end of a wall it touches leaves its pair window open over a box, however far the end is
status: open
priority: P2
cost: M
opened: 2026-12-27
---


**Over a box, an edge that touches a wall and then crosses the wall's end leaves
`PairWindowRead::OffSpan` and `PairWindowRead::Recedes` open
(`crates/geom-brep/src/curve_pair/pose/window.rs`), and the box does not close.** Members leave nothing
open. The reading is of the edge against the end's rim, in the boolean's pass over the face's boundary. The
window about their crossing is tried, is not proved to hold that crossing alone, and what it left undecided
stays on the log beside the answer.

**Driven 2026-12-26**, plain `Interval`, ε = 1e-9, at `curved_face_arm` and then `settled_on_locus`
(`crates/topo/src/boolean/reduce.rs`), on the walls of `steep_rim_beside_a_walls_end` with no vertex on the
end's rim: slopes of 30 and 100 m a radian, the ruling turned by ±1e-11, ±5e-11 and ±2.5e-10. None of the 72
boxes closed, with the end from 2 to 1e5 slides of the crossing off. From 16 slides on, `PairWindowRead::Off`
and `Width`, and at some boxes `geom::CarrierRead::Piece`, are open too in the narrower ones. With a vertex on
the rim where the edge passes, the crossing is the vertex's and no window is asked: those boxes close.

It was so before the landing was asked of the whole stretch too: on the branch of PR 11671, 105 such boxes of
other widths and slopes were all open, most on the same readings.

**The two curves alone show it**: an ellipse edge against the circle leaves `Recedes` and `OffSpan` open in
`geom_brep::curve_pair::meet` itself, at zero width too, where `f64` leaves nothing. The review of PR 11788
measured that, alike with and without the PR.

**Not the cause of** `an-ends-run-is-left-open-over-a-box-whose-members-all-close`, which is the run from an
end along the other curve. `work/sect/a-windows-condition-at-a-touch-asks-for-a-proof-that-is-not-found.md` is
about the same window's `Recedes` at a touch, and what it costs.

**Not known**: whether it is so at `Sym<Interval>`, the scalar at which a leaf is certified, and whether a
document meets it.

**First step**: the ellipse and the circle at zero width in `meet`, at `Interval` and at `Sym<Interval>`.

**Closes when** such a box, its members with nothing open and the end well clear of the touch, closes, or is
shown to be left open by a member too.
