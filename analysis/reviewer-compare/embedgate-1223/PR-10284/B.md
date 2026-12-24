# Review report, PR 10284

Head b89e6d14d4, base `embedgate/gate` 38c3f9fc5d.

**Verdict: APPROVE-WITH-FIXES.** I found no wrong certificate. The fixes are documentation, one refusal kind and one tracker row.

## Method
- I built my own horn: either way round, up or down, either end of each edge, both face senses, on other sheets of the seam, closed by a ruling, with reaches up to 0.0001 short of a turn. Face membership came from direct geometry.
- 13 mutants sat behind one switch, plus one switch turning the whole reading off.
- Default ε unless stated.

## Claims
1. **Region: holds.** About 9,000 poses gave 4,933 reads (1,997 from the parallel, 1,399 from the curve, 1,537 at the vertex). No sampled face point fell outside the presented rectangle; I did not test the curve reading's graph side. With the tie's side ignored, the same probe reported 371 wrong reads, so it can fail. A curve bent the other way: by inspection only.
2. **Tie: holds for no tie, wrong side and another edge.** Two gaps are under NOTE.
3. **Concessions: hold.**
   - At the vertex, dips up to 0.99 ε are read and 1.01 to 100 ε refused, at three curvatures and three arms.
   - Beside an edge, the slope at the arm is read at 0.98 ε and refused at 1.01 ε. With the sagitta past 10 ε that is a dip of at most about ε/40.
   - A 0.9 ε vertex gap plus a 0.9 ε dip are both conceded (1.8 ε in all). The README holds the two separately, so this is allowed.
4. **Copies: hold,** in the rows and in the near-turn poses.
5. **Only refusals become passes: holds for certificates, with one exception in refusal kind (MINOR 1).** Reading on against off, 23,439 asks: 3,550 gained, 61 lost. None of the 61 has a slope tier 3 could have tied. No region changed where both read. By inspection, no plane or lens input reaches the new branches.
6. **Pairs: hold.** Two seeds: 2,194 overlapping horn pairs on one cylinder, none certified, and no good pair shown crossing. Horn against a plane sector: 1,510 meeting poses, none certified. None was shown to cross either; they split or refuse.
7. **Rows:** 11 of 13 mutants go red. Survivors are under MINOR 3.
8. **Body:** true where I checked it, except as below.

**Real bodies.** The ridge test passes at 1e-9, 1e-6 and 1e-12. With the reading off it fails at 1e-9 (`Departure`, `shared: Edge`). Both drum rows pass with it on and off, as the body says.

## Findings

**MAJOR:** none.

**MINOR 1. A typed refusal becomes an undecided one.** `injective.rs:17195-17211`. Sure, demonstrated.
- `leaves_line` can answer `Structural` (decided reflex). The new `or_else` then tries the tie, and if `lens_leaves` fails, its `Local` replaces the `Structural`.
- With a tie and a slope over the parallel of 2 to 9 ε at the arm, the base answers `Structural` in every cell and the head `Local`.
- By inspection, the walk then splits such a cell to its budget instead of refusing at once.
- `horn_graph`'s caller takes the opposite policy: it asks only where `leaving` is undecided, and says why (`:20504`). The two readers of one horn should agree, or the difference be explained.

**MINOR 2. Docs still say the old scope.** Sure, inspection.
- `:232`, the module's list of concessions: the depth is conceded "at a horn of two curves". `HornRay::opens` now concedes it for a parallel and a curve. The PR updated the audit table and not this list, which the table cites.
- "A plane's horn" where a cylinder's is now read too: `:15358`, `:19119`, `:20292`, `:20504`, `:20943`.

**MINOR 3. Two guards no parallel-horn row holds.** Sure, demonstrated.
- `:17204`: with the tie's ends unnamed (`[None, None]`), all three rows stay green.
- `horn_graph`'s `column == Axis::U`: dropping it leaves them green.
- The quadrant's copy scan also survives, which the body discloses.
- The either-edge row tests 0.1 ε and then 30 ε, so it does not pin the ε threshold beside an edge. The vertex row does (0.98 and 1.01).

**MINOR 4. The uncovered case has no open row.** Sure, inspection. A cylinder's horn of two curves beside a shared one is "left unread" only in a closed row. The PR also removed the tracker link from `horn_beside`'s doc (`:16763`), so whoever meets the gap finds nothing open.

**NOTE 1. The tie's end is half checked from the curve.** `:19695` passes `[None, Some(th.end)]`. A tie naming the parallel's other end is read from the curve and refused by the other two readings. Demonstrated on a fixture. Probably unreachable, since an open parallel has one end at the vertex. Likely.

**NOTE 2. Two ties that disagree: the first wins.** `LensVertex::tied` (`:19414`) uses `find_map`. Right tie first, all three readings read; wrong first, none does. Neither the tie's ray nor a second tie is looked at. Demonstrated on a fixture. Older than this PR, and I know of no body with two such ties. Unsure it matters.

**NOTE 3. `present_horn`'s two callers differ on the slide.** `present_curves_corner` checks `slides_within` on both legs. `present_vertex_corner` does not, so a stored vertex 1,000 ε along the ray is still read. Demonstrated on a fixture. The older ruling-and-curve corner does the same, and tier 3's end pins should exclude it. Likely harmless.

**NOTE 4. `opens` refuses a horn leaning into its face** once `r²/2b` passes ε, though nothing dips. `order_two.rs` says such a slope "does not need" the concession. Safe direction. Demonstrated on fixtures; unsure a tied body reaches it.

**NOTE 5. "`topo`'s fast set" in the body is the library's alone.** Its 4,789 is `--lib` under the `ci` profile, less the cubic prism. The integration binary is not mentioned as unrun. I ran it, with the two cubic prisms and the straight prism left out by name: 9 reds, all in the landing census. Sure.

**Other reds.** Library: 6, all in the census. Four are outside the fast set, because my first run used the default profile; the other two match the body's count. I compared by census and message, not by a base run.

## Ratings
- **Idiom and structure: 4.** Reuses `lens_leaves`, `horn_ray` and `present_horn`; `parallels_are_lines` gives the scope one home. Marked down for the two fallback policies.
- **Test quality: 4.** Each reading has controls, and 11 of 13 mutants go red. The ε edge is pinned at the vertex only.
- **Honesty of docs and comments: 4.** The body discloses the unguarded scan and the unfreed drum. Marked down for the stale scope lines and "fast set".

## Style
- **Q1, sure. Matters most.** One rule, "read a horn from tier 3's tie", now has four call sites with four policies: `present_plane_corner` asks the tie first; `present_line_corner` after any refusal; `horn_graph` only where undecided; `present_vertex_corner` before the side is read. Each also names the tie's ends differently (`[Some, None]`, `[Some, Some]`, `[None, Some]`). MINOR 1 and NOTE 1 both come from this. I would look at `present_plane_corner`'s two horns next.
- **Q2, likely.** `horn_graph` takes a parallel's face side from the curve's, and its doc argues why that is safe. The parallel's own traversal gives it directly, as `placed_line` does.
- **Q4, sure.** MINOR 2 is the class: prose that names a scope by surface kind. I would grep "plane's horn" and "two curves" again after the fix.
- **Q5, unsure.** `parallels_are_lines` is documented as a chart fact, but works as the switch for this feature.
- **Q6, sure.** MINOR 4.
- **Q7, likely.** The closed row's id still says "of two arcs", which its own text says is wrong.
- **Q3 and Q8** exercised, with nothing beyond the above.

## Not checked
- `sweep` beyond the ridge test and the two drum rows; `clearance`'s walk except through those bodies.
- My random probes at 1e-6 and 1e-12. The PR's three rows and the 50 tests matching `horn` pass there.
- Projected (non-harmonic) chart curves as the horn's curve.
- Clippy, `run-gates.sh`, and the body's figures for PR 10028's head.
- The tilted-cut row's table of places, beyond the poses its two tests hold.

