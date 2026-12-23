---
id: a-divider-sections-sweep-reads-a-lever-as-a-window
kind: issue
title: A divider section's sweep reads a lever's length as a parameter window
status: open
opened: 2026-12-10
priority: P2
cost: E
refs: [a-levers-length-used-outside-a-margin-has-no-gate]
---

`topo::boolean::sectors::section_span` reads `Lever::length` back as geometry, where a lever read back as a length is a margin's business (`geom_core::Lever`'s doc): `let sweep = (arm.length() / speed).min(π/2)`, a parameter window `(t, t ± sweep)` on the section carrier, sized by the divider's arm over the carrier's speed. Found by the sweep of the `ray-crossings-read-the-selections-lever-as-the-rays-window` unit (`.length()` on levers across `crates/topo/src` and `crates/geom-brep/src`).

The window the section is read over is a region's business: the function already holds `window` (a `Reach::Ball` of `crate::cover::face_ball_about`), whose `range_along` from the departure point along the tangent bounds the run any point of the face can stand at. Which bound is sound turns on the verdict the span feeds: a sweep that stops short of the section's next meeting misreads the stretch the departure claims.

**Wanted:** the sweep is read from the face's ball, and the lever stays for the margins.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).
