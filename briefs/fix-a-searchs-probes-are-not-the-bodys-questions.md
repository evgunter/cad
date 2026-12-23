# Fix pass: PR 10148, how far a crossing is read along its edge

The review's report is `briefs/report-pr-10148.md`, its row is on `scalar/review-trim-window` (`16058ad77c`). Verdict: approve with fixes. No wrong side of the trim and no wrong certificate in 4,668 and 1,080 box readings. This is what I make of the findings.

## 1. The two red rows (findings 1 and 2)

- `every_door_name_carries_a_listed_prefix` (slow set, `curve_face/rows.rs`, about `:555` and `:612`): strike `decided_past`, twice.
- `each_of_two_crossings_is_read_against_the_edge_beside_it` at ε 1e-6: its own position check scales with the band.

Beyond the two: run every slow row that reads names or counts out of source (censuses, ratchets, rosters) in `geom-brep`, `topo` and `geom-core`. The fast sets and the gates do not hold them.

## 2. What `until` drops, held by a row again (finding 3)

Take the reviewer's row. Then go through *every* Mutant line of `face_reading_rows.rs` that names a rule downstream of the part, not only the five that the report lists: run it, and correct the prose or the row. A Mutant line that nobody ran comes out.

## 3. One walk out from a crossing, from the band (finding 4 and two of the style points)

`part_about` halves from the span's end, so its points depend on how long the edge is, and so does what is asked on the part: the same crossing leaves a question undecided where the line runs 0.3 m on, and none where it runs 0.37. A far end that has nothing to do with a crossing should not move its record.

`stretch.rs`'s `reach_toward` already steps from the band and doubles, then closes to a step. Try it here: the same `off`, inside `detached`, its second end the part's end. I expect three things of it, and none is checked:

- the part no longer depends on the edge's far end;
- the box's part and the witness's differ by less than a doubling, so fewer leaves part;
- `PART_HALVINGS` and the `Vec` go, and one walk is left.

Measure it as you did: your 360 poses, and the reviewer's 1,080 (a line at a small sine with a tilt, a trim edge 11 to 35 zero bands off), before and after. Keep it if no crossing is newly refused at `f64`, a point or any box, and the undecided and parted counts do not grow. If it does worse anywhere, keep what you have and tell me where.

Whichever stands:
- F60 and `part_about`'s doc say what the length still reaches: no answer rests on it, and a logged margin can hold it (`curve_pair_pose_parallel`, half the overlap) and a member can be pruned by it (`bool_touch_edge_clear`).
- What is left of the 47 and the 3 gets a tracker row on SCALAR, with a pose for each.
- "No answer rests on where an end lands" is argued once, at `part_about`. The `expect` reason, F60 and the body point there.

## 4. The rest

- **Finding 6**: a row that goes red when the contact probes of `stretch` leave the record.
- **Finding 7**: `composite/walk.rs`, `closed` (`BRACKET_BAND`, `WIDENINGS`, about `:864`) goes on the two-searches row.
- **Finding 5**: the body's two statements. State the 446 of 4,668, and the 42 crossings over a box that main answers and this refuses, with the undecided questions that main left on each.
- **Claim 10**: the twins row's closing note says that `curve_pair_pose_parallel` is on scale by the poses that the row asks. If the band-stepped walk changes that, say so.
- **Style**: the ragged wrap and the paragraph on reading the span whole in `on_the_trim`'s doc; the blank line in F60's list, and its rows.
- The row for `spline_composite_stored_root_bracket`, as agreed.
- Finding 8 is main's. Its seed is on the GREEN row that PR 10086 files.

## Runs

Merge main first; PR 10086 is about to land and changes `geom-brep`'s certificates. Then the list for the merge at the three ε, the four checks outside a touched crate, the four tilted-cut rows, the twins row with its feature, and the tour once more if section 3 changes the walk. Fill in the body's Verification.

If section 3 changes the walk, the same reviewer reads that change, with its sweep. If it does not, I read the fixes myself. Send me the head, and what ran on it.
