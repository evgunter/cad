---
id: a-loft-match-refusal-speaks-the-apis-words-to-a-person-at-the-viewer
kind: issue
title: A loft's match refusal says in_order, struts and wall 3 of loop 1, which a person at the viewer never wrote
status: open
opened: 2026-12-25
priority: P3
cost: M
---

Found by driving the Loft tool's match row (the branch
`loftmatch/match-row`), whose choices read "In order" and "Match points".

- The refusal of `in_order` names the two matches by their API spelling:
  "the match `in_order` joins … Recourse: match them with `wrap` … or with
  `struts`"
  (`crates/sweep/src/strut.rs`, `MatchError::write_naming`). It is the
  first sentence a person lofting a rectangle to a circle reads. The
  sentence is the kernel's and is told once, so the viewer does not write
  its own. What would answer it is a way for the reader's surface to name
  the two choices, as `name` already does for the sections and points.
- `SkinError::StrutsShareASlab` and `SkinError::CornerRimDegree`
  (`crates/sweep/src/skin.rs`) number "wall 3 of loop 1" and "section 2".
  `NodeErrorKind::Skin` passes them through unnamed, though the two struts
  of the wall and the profile of the section are known there. The first
  asks for one of those two struts to move and does not say which two.
- "piece 0 of loop 0 step 0" of a rectangle or a circle is a corner that
  its author has no number for. The row says "start of piece 2 of step 0"
  after it, and lights the point on hover, which is what makes it
  usable.
