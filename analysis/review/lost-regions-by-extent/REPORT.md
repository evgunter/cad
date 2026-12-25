# Review of PR 10872 at `d5433d713`: APPROVE-WITH-FIXES

The full report went to the BORDERS orchestrator by message. These are its
findings.

## MINOR
1. A flat top cut by keels end to end names by tool order, in silence (main's
   too): `shapes/keels.txt`, `end-to-end-other-slope`. Only the parting that
   completes the division gets a discard row.
2. `region_meeting` calls collinear lines that touch *apart*, decided.
3. Planted faults that survive the `emit_union_borders` rows and the `names`
   unit rows. The numbers are `faults.patch`'s, `FAULT=<n>`:
   - 17, an edge keeps only the first region beside it;
   - 9, `turned` is ignored in `lost_regions`;
   - 4, 5, 7, an open answer never refuses, always refuses, or is dropped;
   - 10, `lift` asks a line for *Area*; 14, a closed edge or stretch reads as
     not beside. No body was found that shows either;
   - 11, line regions are left out. `over-cut` in `shapes/line.txt` catches it.
4. `RegionMeeting::at_least(Apart)` is always `Ok(true)`, decided or not.
5. The late-piece gap also occurs inside one step: `shapes/pair.txt`.

## Style
1. `borders.rs`: `plane_walls` and `walls` are two readers of one rule, and
   `Discard` carries fields for each (`along`; `seams`, `whole`, `touches`,
   `meets`, `bounds`). `seams` starts as `along`'s first half. (sure)
2. `ops.rs`: `lost` is kept in step with `naming.discards` by position
   (`name_parted`, `lines_lost`, `lost_regions`). `record` asserts only the
   length, so a swapped pair would be silent. (sure)
3. `discard.rs`: `LostStretch` holds keys of two bodies, `edge` the clone's and
   `ends` the result's. Only the doc says so. (sure)
4. Open rows still name the retired door: `topo::overlap` in
   `work/atrest/at-rest-components-read-a-re-charted-face-by-its-moved-key.md`,
   `work/onecopy/a-face-holds-a-point-has-no-public-door.md` and
   `work/refs/overlap-on-two-cone-faces-meeting-at-the-apex-is-unwitnessed.md`;
   `overlap_as` in
   `work/onedoor/defects-found-weighing-what-a-fold-may-carry.md`. (sure)
5. `overlap.rs`, `piece_meets`: "what meets it meets its ends or its edge, which
   the pass over `y`'s boundary reads" is false for collinear lines. (sure)
6. `overlap.rs`, `OverlapRefusal`, `OverlapRead` and the text "the overlap door"
   are named for one of the door's four answers. (likely)
7. `CarrierRegion::new(body, cell, turned)` takes a flag that means nothing for a
   line. (likely)
8. `overlap.rs`'s module doc: "On why the witnesses are enough: Where two
   regions…" reads as a joined-up edit. (sure)
9. `emit_union_borders.rs` has several ways to state a fixture (`check`,
   `right_in_every_order`, `assert_right`), each with its own idea of what a
   right table must hold. (likely)
