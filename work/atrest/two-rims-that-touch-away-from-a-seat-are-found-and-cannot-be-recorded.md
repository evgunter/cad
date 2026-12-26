---
id: two-rims-that-touch-away-from-a-seat-are-found-and-cannot-be-recorded
kind: issue
title: Two rims that touch at a point away from the seat of the same two parts are found and cannot be recorded, so the seat is not either
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by `atrest/seats-that-share-a-rim`, run through the document's door and
on whole bodies, as drawn and turned.

**The scenes.** A plate `4 × 3 × 1`, and on it a part that overhangs its side
and comes back to it with a round bump, so that the bump's rim touches the
plate's edge from outside at one point, away from where the part rests. And a
leaning rod whose foot, an ellipse, crosses a hole's rim twice and touches it
from inside at a third point
(`a_touch_away_from_the_seat_is_found_beside_crossings_that_it_holds` in
`crates/editor-core/tests/parts_whose_rims_meet_rest_quietly.rs`).

**What the check says**: three findings and no contact row.

- the touch, as two edges crossing (`EdgeEdgeCross`), by pass 5′;
- the seat, which is not recorded because the pair of solids is not cleared;
- the pair of solids: "they touch at a curved face or edge, and the check
  cannot yet tell which side each is on".

No pair of walls is left undecided. What is missing is arm 2's reading of the
touch: `read_touch` does not decide a touch of two edges, one of them curved,
that lie in one plane. Here the two solids lie on either side of that plane, so
the answer is a rest.

It is loud, so nothing wrong is certified. Nobody can make such an assembly
quietly.
