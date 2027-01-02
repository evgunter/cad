---
id: the-wheel-zooms-on-the-middle-of-the-view-not-under-the-pointer
kind: issue
title: the scroll wheel zooms on the middle of the view, so a small feature away from the middle slides out of view as you zoom on it
status: open
opened: 2027-01-01
priority: P2
cost: M
---


Found by the daily UX drive of 2027-01-01 (a drawer pull: a 4 mm radius bar swept along a U path, 15 mm legs and a 60 mm span joined by two 10 mm bends; a 6 mm radius boss 5 mm tall on one leg's end, mirrored across a datum at the handle's middle and united with the bar; a 1.6 mm radius hole 10 mm deep in each boss), driven at 1400 × 900 with `crates/viewer/examples/drive.rs` on main `c7662963ec` (its viewer code is unchanged since `1d75033cb6`, the build driven).

## Finding

To look at the mirrored boss, at the left edge of the view after
**Zoom to fit**, the wheel was turned with the pointer on it
(`scroll 200 612 250`). The view zoomed on its middle instead: the boss
slid off the left edge and the empty middle filled the view. Getting to
it took a pan and an orbit. The same happened earlier on the first boss.

The wheel is a dolly, "Multiplicative change of the viewing distance;
the target does not move" (`crates/viewer/src/camera.rs:404-409`), and
the viewer's README table says only "Scroll | zoom"
(`crates/viewer/README.md:23`). Most modelling tools zoom toward the
point under the pointer, which keeps what you point at where it is.

A fix could move the target toward the point under the pointer (the
nearest drawn surface on the pointer's ray, or the target's depth when
there is none) by the same factor as the distance.

Filed by the daily UX drive.
