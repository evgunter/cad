
**Verdict: APPROVE-WITH-FIXES.** I found no unsound reading and no crossing pair certified. The fixes are one false claim about what is still searched to the budget, untested guards, and text that does not match the head. All of it is on head `5c4a54b59a`.

## Findings

`turned.rs` is `crates/topo/src/injective/turned.rs`; `injective.rs` is `crates/topo/src/injective.rs`.

1. **MINOR, sure, demonstrated. Some pairs once refused for good are now split at every depth tried.** `turned.rs:219`
   - Case: two planes at 1 rad share a 0.119 m line. In each, the other edge is an arc of about 0.11 m leaving 0.0024 rad (0.14°) from the line, with the face round the outside.
   - With *stuck* never taken back, the pair refuses at once in cells of half-width 1e-3 to 1e-7. On this head it splits in all five. Two chart poses gave the same result.
   - `turn` gives this corner an axis because its edges part by far more than ε. The turned chart then answers `Local` at each size.
   - At 0.02 rad the turned axis reads both faces from 1e-5 down, so taking *stuck* back is right there.
   - This costs search and certifies nothing wrong. In random corners on a shared edge that were stored-stuck, 47 became read, 11 stayed stuck and 2 became `Local` at every size.
   - The tracker row `work/embed/a-curve-tangent-to-an-axiss-columns-…md` now says only a curved face's corner is left. This is a plane one: record it there.

2. **MINOR, sure, demonstrated. Five guards have no row that notices them.** I broke each alone. All 707 rows I ran stayed green (`presentation_rows` less the cylinder, torus and one slow points row, plus `turned::rows` and the two-arc horns):
   - `posed: true` (`turned.rs:165`);
   - every vertex but the corner's dropped from the turned rectangle's `Local` (`:269`);
   - `toward` dropped (`:271`);
   - `corner` dropped on the way back (`:319`);
   - `any` for `all` in the *stuck* rule (`:219`).
   
   The second matters most: it is half of the prototype gap the body says to check first. Its row covers edges only. My corner oracle did not notice the first two either. They may be redundant with other checks. Add a row, or say which check stands behind each.

3. **MINOR, sure, demonstrated. The body's axis lines are not true of this head.**
   - "Turned by 90° or by 5°: nothing, and nothing should": 5° reddens `a_hairpin_is_one_point_to_a_column_across_its_spike` at all three ε. The corner is refused there, not misread.
   - "45°: five rows": I got 15 red with +45°.
   - The body does say these lines come from an earlier head. The hairpin also contradicts "a graph over any axis a few degrees off".

4. **NOTE, sure, by inspection. `present`'s doc contradicts its code.** `turned.rs:178` says the cell holds one vertex where two walls end. The function is also called with several vertices, and its *stuck* half handles them.

5. **NOTE, sure, by inspection. A sweep doc is stale.** `crates/sweep/tests/a_plane_across_a_spline_wall_is_read_along_their_edge.rs:168` says a corner of two spline edges "is not presented". This PR reads such corners.

6. **NOTE, likely, by inspection. One consumer mixes the charts.** `Presented::shared_normal` (`injective.rs:6588`) feeds `Zero::Curve`'s middle, in turned coordinates, to the stored surface's `jet`, while the side arm above maps through `self.chart`. It is harmless today because a plane's normal is constant. Map it, or say why not.

7. **NOTE, likely, by inspection. A mixed cell answers `Local`.** Where the stored chart is stuck at two vertices and only one is still stuck when turned, the whole cell becomes `Local`. That is safe, and a split parts them. The doc states the rule per vertex, so say this.

## The ten claims

1. **What does not carry:** holds, by inspection of every field. I found no third gap.
2. **Way back:** holds, but for finding 6. Flipping the side, inverting the map and shrinking the rectangle each redden 11 or 12 rows.
3. **Coverage:** holds. Using the cell's own edges in reach goes red as the body says.
4. **Rounding:** holds. The PR's rows pass at 1e-9, 1e-6 and 1.37e-12. My corners used scales 1e-3 to 1e3, origins to 1e3 and tilted frames.
5. **Axis decides nothing:** holds for soundness. Turns of 5°, 45°, 90° and 180° gave refusals or right readings.
6. **No crossing pair certified:** none found.
   - *Corners held to their points:* 353 turned readings (lines, arcs and splines, convex and reflex, some with a wall across the notch), none wrong. This oracle goes red when the side is flipped or the rectangle shrunk. An earlier version raised false alarms; those were its own fault, and the same seeds are clean after the fix.
   - *Pairs:* 1,356 crossing pairs, 345 with a turned reading, none certified. This is weak evidence: the oracle stayed silent under all five mutants I tried on it.
7. **Who is asked:** holds. `plane_part_corners` also reaches the turned reading, which the body does not mention. `is_of` re-checks each kept image.
8. **Horn and *stuck*:** the horn rule only withholds. Its length is speed at the vertex times span, so a spline with a tiny end derivative may be denied an axis (by inspection). See findings 1 and 7.
9. **Neighbours:** visits are asked first, and `posed: false` is right. The rows for #11539's two corners pass.
10. **Rows:** eight of the table's mutants went red as named, within the rows I ran. See findings 2 and 3 for the rest.

The body's sweep row passes at 1e-9 and 1.37e-12, and #10466's row at 1e-9. A baseline of 750 topo rows is green at 1e-9.

## Ratings

- **Idiom and structure: 4.** A small module that reuses the existing readers. `unread_in_chart` names every field, so the compiler asks about new ones.
- **Test quality: 4.** Readings are held to independently drawn points and most guards are pinned, less the five in finding 2.
- **Honesty of docs and comments: 3.** The body is candid about what was not rerun, but findings 1, 3, 4 and 5 are statements that are not true of this head.

## Style

All by inspection, except as noted. The first two matter most.

- **Two lists of one rule** (`turned.rs`, `unread_in_chart`; `injective.rs:10415`, `posed_boundary`), likely. Both say what a boundary may not keep in another chart. Class: parallel copies that must agree. A shared "unread" constructor would keep a new field from being decided twice.
- **A doc that restates history or tests**, likely. `turn`'s doc explains itself through a row name and what "would" happen. Class: rationale by test citation. State the rule, and leave the row to cite it.
- **Duplicated test helper** (`injective.rs:43721`), sure. `on_floor_by_its_chart` repeats `on_floor`'s `Piece` set-up to change one call. Take the reader as an argument.
- **Length**, unsure. The module doc, `present`'s doc and the body each tell the "only where to look" argument in full. Once is enough.
- **Tracker title**, likely. The narrowed issue's title asserts a stuck curved-face corner, while its text says no fixture is known.

## Not checked

- Topo's full fast set, and any workspace or slow suite.
- The sweep rows at 1e-6, and the six gate tests the body says are not cleared.
- The body's "main refuses" column, its timings, and its 883-reading count.
- The table's "chart asked first" and "each cell derives its own images" mutants.
- A merge with #11539.
- Clippy, fmt, the doc gate and `work.py lint`.

