---
id: an-undecided-cells-station-taken-as-on-the-face-has-no-row-that-reads-it
kind: issue
title: the part reading's cell arm never takes an undecided cell's station as a point of the face, and no row reads it: the mutant survives because placement decides the planar bodies first
status: closed
priority: P2
cost: E
opened: 2026-12-07
closed: 2026-12-23
pr: 10176
---

**Closed 2026-12-23.** Two rows of
`crates/topo/src/clearance/part_distance/spline_rows.rs` read it, parts on or
beside a spline's carrier past the face's trim:
`a_part_on_the_carrier_past_an_inner_trim_clears` and
`a_part_beside_a_folded_spline_is_read_against_every_sheet`. The mutant, the
station taken without the face's point door, turns both red.

**Re-measured 2026-12-14 on `embed/near-run` after its fix pass** (gate profile, ε 1e-9): the mutant that takes an undecided cell's station in the cell arm as on the face (the station's distance kept toward the high end) still survives the unit's rows and the sweep's crossing rows. Its premise below is corrected: no row reaches the cell arm with such a station because a part is first read past the band from the whole carrier (its floor), and a planar part is then placed (by its feet, `by_feet`). The reviewer's variant red on `a_face_wholly_within_the_band_of_its_neighbour_is_refused_by_wholeness` took an undecided station as a witness in the wholeness search, which now places each station by the face's point door, so that variant has no site. The row stays open for the cell-arm row it owes.


**2026-12-15, fix pass 2:** the cell arm now reads an undecided cell's station where the face's point door places it `In` (a point certainly on the face, so its distance bounds the reading from above as an inside cell's does); a cap's cells at its chart's pole, which the region never decides, are read so. The mutant this row names, the station taken as on the face *without* the door, still has no row that reads it.

Found by `embed/near-run` (PR 8408), in its mutant run (2026-12-07).

`crates/topo/src/clearance/part_distance.rs`, `distance_to_face`'s cell
arm: a cell its region decides `Inside` adds a point certainly on the
face to the reading's high end; an `Undecided` cell adds nothing. The
mutant that takes an undecided cell's station as on the face survives
every row: the run of a part's feet (`by_feet`) decides each planar body
before the cell arm runs, so no row reaches the arm with an undecided
station off the face and within the band of a part.

**Which way it errs.** A station taken as on the face where it is not
gives the high end a point off the face; read within the band, it
refuses a part that is clear. The mutant refuses more, never clears
wrongly.

**Owed.** A row where the cell arm runs (a carrier `by_feet` does not
read: a spline) with a part over the face's surface
continued past its trim, within the band of it there and more than the
band from the face itself: clear as read, refused under the mutant.
