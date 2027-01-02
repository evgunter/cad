---
id: a-window-is-halved-to-its-floor-where-the-faces-boundary-reaches-its-middles-ball
kind: issue
title: A window whose middle is on the face beside its boundary is halved to the floor for one answer
status: open
opened: 2027-01-02
priority: P3
cost: M
---

`boolean::carrier_touch::off_face` ends its walk at a piece whose middle may be a
meeting inside the face (`Walk::meets_on_the_face`, PR 11933). It asks that only
of a piece whose ball is clear of the face's boundary
(`face_reading::BallHolds::ItsCentre`). Three windows are still halved to the
tangency floor for the answer that they had at the first piece:

- **The middle is inside the face, and the boundary reaches its ball.** At `f64`,
  of about 27,400 windows a tolerance that the face may hold, drawn many at the
  boundary, 6,293 (1e-6), 7,844 (1e-9) and 10,057 (1.37e-12) take more than one
  piece and never come to the stop. What part of them this is was not counted.
- **The middle is outside the face**, over a wide box: counted in
  `work/boxwidth/a-window-over-a-wide-box-is-halved-to-its-floor-and-every-piece-read-against-the-face.md`.
- **The middle is not placed**: none seen.

No body is known to cost seconds by the first or the third.

Ending the walk at the first without the clear ball changed no answer in 120,000
windows at `f64`. It was not tried over a box. The stretch reading may find such a
cluster off the face, where the boundary parts the middle from its meeting, so
it needs an argument of its own.

**The same shape in another walk, with another cure:** `topo::pieced_arc`'s
`PiecedArc::pieces_contact` halves a piece while its point `b.on` is neither
shown at `q` nor shown off it, and over a box wider than the piece no half reads
closer. It cannot take this stop: a later piece may still answer `On`. What
could end it is a piece shorter than the box makes its point wide.

**Closes when** the first and the last cost what a narrow box does, each with a
row that counts pieces, or an argument says why they cannot.
