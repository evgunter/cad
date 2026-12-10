---
id: section-span-and-departure-read-a-lever-as-a-sweep-and-a-vector
kind: issue
title: A divider section's sweep and a link departure read a lever's length as geometry
status: open
opened: 2026-12-10
priority: P2
cost: E
refs: [sector-bounds-pack-a-direction-and-its-lever-into-one-vector, a-levers-length-used-outside-a-margin-has-no-gate]
---

Two sites read `Lever::length` back as geometry, where a lever read back as a length is a margin's business (`geom_core::Lever`'s doc). Found by the sweep of the `ray-crossings-read-the-selections-lever-as-the-rays-window` unit (`.length()` on levers across `crates/topo/src` and `crates/geom-brep/src`), and named by no open item:

- `topo::boolean::sectors::section_span`: `let sweep = (arm.length() / speed).min(π/2)`, a parameter window `(t, t ± sweep)` on the section carrier, sized by the divider's arm over the carrier's speed. The window the section is read over is a region's business: the function already holds `window` (a `Reach::Ball` of `crate::cover::face_ball_about`), whose `range_along` from the departure point along the tangent bounds the run any point of the face can stand at. Which bound is sound turns on the verdict the span feeds: a sweep that stops short of the section's next meeting misreads the stretch the departure claims.
- `topo::census::departure`: `departure.dir().get() * departure.support().lever().length()`, a vector handed to the link's tangent fan, the shape `sector-bounds-pack-a-direction-and-its-lever-into-one-vector` names for `BoundSupport::point` and `Bound::ray` but does not list here.

**Wanted:** each reads its size from the geometry the lever was read from (the face's ball, the support's chord or arc), and the lever stays for the margins.
