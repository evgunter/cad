

**Verdict: APPROVE-WITH-FIXES.** I found no crossing pair certified and no verdict changed except to "certified". The fixes are one over-broad sentence, unpinned guards and text.

Method: scratch fixtures and run-time mutants at `6e1ab90188`. "Arm off" means `tied_rims` returning false. I did not build the merge base itself.

## Falsification results

1. **The region holds the face: not broken.**
   - The ruling's side is decided strictly, or the reading fails.
   - A closed tied edge, a second visit to the vertex, or a third edge at the vertex gives `None`.
   - A second ruling inside the cell was left unread (run).
   - The rest is by inspection: an arc coming back is refused by `apart`, and other edges in reach by `beside_of`/`graph_beside`.

2. **The run past the vertex only asks more: holds.**
   - Fuzz: 1,500 random pairs of cylinders with rims tangent in one plane, over random leans, radii (0.1 to 10) and sides, on cells of 1e-1, 1e-2 and 1e-3. The oracle intersected the walls along rulings, independently of the kernel.
   - 2,490 cells were certified, all by this arm alone. 579 cells truly crossed, and none was certified.
   - Counts were identical at ε = 1e-9, 1e-6 and 1e-12.
   - Both corners were read from their rims, on opposite sides and on one side of the plane.

3. **What licenses the parting: nothing new that I could make pass.**
   - A tie on the ruling, and a tie stored the other way about with the wrong sign, both refuse. Stored the other way with the right sign, it certifies.
   - `leaving` can put the other edge on the face's side at second order, conceding a depth within ε that `tied_parted` never sees. I aimed at that with a flat rim dipping 0.3, 0.6 and 0.9 ε past the ellipse, plus an equal depth between the rims. The oracle had the walls crossing by up to 0.72 ε.
   - Every such pair was refused before `tied_rims`, because the corner's own presentation fails first. The zero-dip control was not certified either, so this is weak evidence.
   - The vertex's own error is still uncounted. `tied_parted` says so ("Not yet"), and this PR sends more pairs there.

4. **No other separator gets it: holds.** `As::Past` is built only in `tied_rim`, and the changed guards are inert for every other `As` (inspection). See finding 2.

5. **Order and cost: holds.** With the arm on and off, every uncertified fuzz outcome was identical, and none certified before was lost. It makes the freed bodies cheaper: 2.8 s to ask, against about 116 s to refuse for a comparable pose.

6. **Bodies.**
   - Nine of my own boss-beside-hole bodies are `Embedded` at ε = 1e-9, 1e-6 and 1.37e-12. They vary radii, lean axis, lean 0 to 0.7, one to four arcs, and three are turned. With the arm off, the three that finished all refuse.
   - For `A ∪ B`, the PR's geometric claim is right. `A`'s wall is never above `B`'s cut and `B`'s never below, and they meet at the crossing alone. The PR's oracle agreed at all 11 tilts I ran.
   - I built no body whose walls cross near the vertex. That case rests on the fuzz.

7. **The re-pin is right.** With the arm off, `B ∖ A` still reads `TangentContact`/`AgainstTheParting` at all five tilts that finished, so this PR doesn't cause it. The row still rejects `Crosses`, because it demands an exact refusal. The whole row passes at 1e-9 (712 s).

8. **Mutants.** All four of the PR's kinds go red, as do two of mine: accepting a non-`Alone` run, and taking `Refuse` as a parting. Survivors are in finding 2.

## Findings

**1. MINOR, sure, demonstrated.** `crates/sweep/tests/sheets_part_on_slanted_rims.rs:251`: "`A ∪ B` [is `Embedded`] where `A` is cut flat" is not true in general.
- Tilts (0, 0.05) refuse: `Uncertified { a: 1v5, b: 8v7, Vertex, Departure, spent: 40 }`, after 39 s at 1e-9. The PR's own oracle calls that body valid.
- (0, 0.3), (0, 0.7), (0, 1.0), (0, −0.5) and (0, −1.2) are embedded.
- Say "at the three flat tilts asked", and record the shallow tilt in the tracker row's "What it does not reach". I did not trace the cause.

**2. MINOR, sure, demonstrated.** Several new guards are pinned by no row in `tied_rim_rows`. These survive all five rows:
- dropping `on_its_tie` in `tied_rims`;
- dropping `closed`, or `is_curved`, in `tied_rim`;
- dropping the exactly-two-edges test there;
- dropping `th.stops` at `injective.rs:15665`;
- giving every `OnShared::Alone` reading the `past` zero, whatever its `As`. This also survived 757 `presentation_rows` tests (I skipped two slow ones).

The last is the isolation the docs stress most. It looks unreachable today, since a corner of a curve and a line at a lone vertex is read from the line, so it is probably defence. If these are defence, say so, as the file does elsewhere. Otherwise add a row.

**3. NOTE, likely, inspection.** `tied_rims` runs only when both faces' own presentations are `Ok`. A corner its ruling cannot present is never asked from its rim, even where the rim would read it. The docs of `tied_rims` and step 5 of the separator list read as if every such corner were asked.

**4. NOTE, sure (fixture), unsure (body).** With two ties at one vertex between the same two faces, `tie_between` takes the first stored. A rulings' tie stored first left the pair unread. It is conservative and inherited, but the new arm meets corners that have a second edge to tie.

## Ratings

- **Idiom and structure: 4.** It reuses `present_curved_as`, `tied_parted` and `tie_alone`, with no new threshold. `present_curved_as` gains another mode checked at three separate places.
- **Test quality: 4.** Real must-refuse rows, certifying twins and independent body oracles. Marked down for finding 2.
- **Honesty of docs and comments: 4.** Limits, the re-pin and overlap with other PRs are disclosed. Marked down for finding 1.

## Style

**Exercised: Q1 to Q8.**

- **(matters most)** `injective.rs:15599`, `:15664`, Q1, sure. The body says PR 10402 carries its own `As::Past`, to be merged by hand later. No tracker row in this diff schedules that.
- `injective.rs:15664`, Q7, likely. `As` is an enum, but `notch`, `one_run` and `read_on` are unpacked from it and tested in distant spots. Each new mode adds another such set.
- `injective.rs:5022` against `tied_apart`, Q1, sure. The opening (`tie_alone`, the vertex's point, both `on_its_tie`, `tied_parted`) is written twice. They differ only in whose presentations are read and whether `Refuse` is kept.
- `injective.rs:5068`, Q2, likely. The doc of `tied_rim` is about as long as its code, and its key premise is a pointer to `present_corner`. The reader must check that `OnShared::Alone` is covered there; that page's own paragraph on `Alone` covers two arcs and a plane's line, not this case.
- `two_curved_rims_tangent_at_a_vertex_alone.rs:8`, sure. One header line runs far past the wrap. The header also names only `tied_apart`, though the new poses go through `tied_rims`.
- `tied_rim_rows.rs`, `the_region_read_from_a_rim_holds_the_walls_part_of_the_cell`, Q3, sure. The `side.low()` assertion sits inside the point loops but depends on no point, so it is one check repeated.
- `sheets_part_on_slanted_rims.rs`, `walls_either_side_of_bs_cut`, Q7, unsure. It tells the rods apart by `radius < 1.5`, which ties a general-looking helper to this fixture.

## Not checked

- `topo` or `sweep` suites as a whole, clippy, docs, gates and the lint.
- The crossing-rims row at 1e-6 and 1e-12, so its 1e-6 re-pin is unconfirmed.
- The arm-off run beyond (0.5, 0.2), so (0.3, 0) and (−0.5, 0) are not shown to be freed by this PR.
- Corners on cones, spheres, planes or splines, and a chart's seam, by running.
- PR 10402 and PR 12028 merged with this one.

