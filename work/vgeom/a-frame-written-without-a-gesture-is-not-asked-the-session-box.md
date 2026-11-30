---
id: a-frame-written-without-a-gesture-is-not-asked-the-session-box
kind: issue
title: viewer: a display frame an Add part or a saved layout writes is not asked the session box
status: open
opened: 2026-11-30
priority: P3
cost: E
---

Found building `vgeom/free-profile-frame` (the row `a-profile-has-no-free-move`, with Ev's PR 7793 ruling folded in: IDENTITY DI5, "Nothing is free-moved outside the session box").

The free-move gesture asks the session box of the picture under every previewed frame (`display::DisplayState::preview_free_move`, `display::box_check`; refused `DisplayFault::PastSessionBox`). Two other doors write a display frame and ask nothing:

- `DisplayState::place_space`, the frame the "Add part…" gesture writes clear of what is drawn (`pickindex::clear_of_drawn`). A part inserted beside a picture that already reaches near the box edge is placed past it.
- `DisplayState::restore`, a saved layout's frames (`crate::layout`). A layout written by hand, or saved before the ruling, can hold a frame that carries its picture past the box, and is restored as it stands.

Neither is a gesture, so DI5's sentence ("a gesture that would carry a picture past it is refused") does not name them; its reason ("so a moved picture stays where the run's rounding argument holds") does. Done when both ask `display::box_check` (restore needs the evaluation, so it would be asked at the open's landing, the way a gesture's prune is) and say what they drop, or a ruling says the box binds gestures only.

