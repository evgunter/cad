---
id: the-bracket-seals-rest-on-inputs-their-callers-state
kind: issue
title: The bracket seals rest on inputs their callers state
status: open
opened: 2026-12-04
priority: P2
---

Found by PR 8161's reviews. P2, design.

`half_angle::Bisected` and `line_patch::Advance` are sealed: only the search makes one, and the storing door trusts what it holds. What the search made it FROM is still stated by each caller:

- `Bisected`'s `speed_hi` (`crates/geom-brep/src/half_angle.rs:746`, set at line 1000) comes from a `pub` field of a frame (`speed_hi`, line 243) that each of four callers of the subdivision states. A caller that states a speed below the carrier's top speed gets a reach shorter than the carrier's length over the bracket, and nothing reads the two together.
- The residual the bracket's sign change is proved on is a closure each caller states; the door re-proves the sign change on the residual IT is handed (`NurbsLane::admit_stored`, `conic_stored_root_bracket`), and that the two are one function is by construction at each call site.
- `ReadPast` (`half_angle.rs:773`) hands roots and brackets as two vectors paired by index.

What it asks (a designer's weighing, not a patch): the frame's speed derived from the carrier where the frame is built, so no caller states it; the residual and its bracket carried together, so the door cannot be handed another's; `ReadPast`'s roots as one vector of root-with-bracket.
