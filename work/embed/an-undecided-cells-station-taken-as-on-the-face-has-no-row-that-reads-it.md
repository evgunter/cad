---
id: an-undecided-cells-station-taken-as-on-the-face-has-no-row-that-reads-it
kind: issue
title: the part reading's cell arm never takes an undecided cell's station as a point of the face, and no row reads it: the mutant survives because placement decides the planar bodies first
status: open
opened: 2026-12-07
---


Found by `embed/near-run` (PR 8408), in its mutant run (2026-12-07).

`crates/topo/src/clearance/part_distance.rs`, `distance_to_face`'s cell
arm: a cell its region decides `Inside` adds a point certainly on the
face to the reading's high end; an `Undecided` cell adds nothing. The
mutant that takes an undecided cell's station as on the face survives
every row: placement (`by_placement`) now decides each planar body
before the cell arm runs, so no row reaches the arm with an undecided
station off the face and within the band of a part.

**Which way it errs.** A station taken as on the face where it is not
gives the high end a point off the face; read within the band, it
refuses a part that is clear. The mutant refuses more, never clears
wrongly.

**Owed.** A row where the cell arm runs (a carrier placement does not
admit: a cone face, or a spline) with a part over the face's surface
continued past its trim, within the band of it there and more than the
band from the face itself: clear as read, refused under the mutant.
