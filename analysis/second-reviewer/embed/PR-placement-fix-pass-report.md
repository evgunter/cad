PLACEMENT FIX PASS 4ed2a9380a

Branch embed/rest-trim-bound, pushed (2b81a56124..4ed2a9380a). main merged twice: first at fbf9b73753, then again once 9715 landed (949a53ddf7, carrying 090a6962ca). Merge-only, no PR opened.

ITEM BY ITEM
1. Pins. All the brief's mutants are now red on a committed row except `onedge` (table below).
 - New cell_region rows:
   - `a_set_whose_piece_comes_within_the_stops_error_anywhere_is_undecided`: R1's 18 shapes, pinned exactly.
   - `a_set_about_a_piece_that_leaves_the_carrier_is_undecided`: R1's and R2's arcs.
 - New part_distance rows, read through the engine's real door (`RegionMemo`, a new helper `on_body`):
   - `the_projection_clears_only_what_its_premises_hold`. Each part reads InBand: a 3ε in-plane segment; an arc dipping to half a band over the cube top with its chord's foot off the face (line gate); a segment tangent to a cylinder sheet trimmed to z∈[0.25,1], whose plane projection falls below the face (plane gate); the cube moved by (0,2,0) with a segment crossing the moved trim (both motion gates).
   - `a_part_square_to_the_plane_and_a_point_are_cleared_by_their_projection`: the hull branch.
   - `the_projection_is_not_read_where_the_trim_distance_is_inside_the_band`.
 - The band premise now lives inside `by_projection`, which takes `trim_low` and checks `past_the_band` itself. The caller checks the band only for `by_placement`.
   - It cannot give a wrong verdict end to end: where the trim distance is inside the band, the boundary run returns InBand before the projection is asked. So it is pinned at the function (`by_projection` returns None), as the brief allows.
 - `onedge`: the OnEdge/OnVertex arm is now one shared `witness` function, used by both readings. Its doc says why Undecided is the sound answer: the station lies in the set step 1 cleared past every stop's error, so a door answer on the trim contradicts step 1 and names no side. The mutant is dropped and survives, as expected.
 - The high-for-low mutant is pinned by the shapes row. I did not add a fuzz slice.

2. `Near`'s contract. Option (a), the check. `near_region_lifted` checks from above that the piece lies within `within` of the carrier, and answers Undecided where that is not shown.
 - The check is `piece_off_carrier`: a straight piece beside a plane is read at its two ends (the distance is affine along it); any other piece by its cover's ball (`Curve3::cover_over(..).ball()`).
 - `by_projection` passes `within` = that bound for its projected segment, i.e. the projection's rounding.
 - `Near`'s doc states the premise and where it is checked. Both reviewers' arcs read Undecided and are committed rows.
 - Knock-on: the margin row's "2ε over" piece is read at 3ε. At ε=1e-6 the height `1+2ε−1` rounds a hair over 2ε, so 2ε no longer passes the premise.

3. Stand-down. Only at Interval, and only for slots with s·ε < `PROJECTION_WIDTH_LIMIT` = 1e-15. The constant's doc states the law: the normal's width ≈ 2.6e-16/s, the margin goes as ε.
 - Sweep with the stand-down lifted (rests not clear out of 144, Interval):

| ε \ s | 1e-3 | 1e-4 | 1e-5 | 1e-6 |
|---|---|---|---|---|
| 1e-9 | 0 | 0 | 0 | — |
| 1e-10 | 0 | 0 | 0 | 2 |
| 1e-11 | 0 | 0 | 2 | 4 |
| 1e-12 | 0 | 2 | 4 | 4 |
| 3e-13 | 0 | 4 | 4 | 4 |

   f64 is 0 everywhere. Red at s·ε ≤ 1e-16, green from 3e-16.
 - The row at its final head, every run passing:
   - ε=1e-12: f64 1.64 s, all slots. Interval 0.48 s; s=1e-4..1e-6 stood down, so only s=1e-3 is read.
   - ε=1e-11: f64 1.53 s. Interval 0.95 s; 1e-5 and 1e-6 stood down.
   - ε=1e-10: f64 1.61 s. Interval 1.55 s; 1e-6 stood down.
   - ε=1e-6: f64 0.38 s, Interval 0.45 s.
 - The P3 row's "Measured" now states the law, with R1's trace (normal 2.6e-12 at s=1e-4, 2.6e-13 at 1e-3), R2's trace, and the table. Its stale line citations are now cited by name, and the two box-local patch paths are gone.

4. Red where.
 - The neck row's projection claim is gone. It now names only "a placement read on the wrong side of a face", which the mutant `pflip` (by_placement's In/Out answer flipped) turns red.
 - Every new or edited row's text was read off the final mutant run. The margin row lost its no-error clause: since its 2ε rows read at 3ε, `noerr` reds only the shapes row.

5. M4, P1, P2. The author recorded them nowhere: not in the PR body, rows, commits, work rows or the log. I define them as diffs on 4ed2a9380a:
 - M4 = `noreach`: in `near_region_lifted`, `let reach = Interval::from_bounds(0.0, 0.0)`.
 - P1 = `noproj`: `by_projection` returns `None` first.
 - P2 = `inside`: `CellRegion::Inside => Some(Read::Clear)` in `by_projection`'s match.
 All three are red (table).

6. Timings, gate env, opt 1, each row alone, 3 runs: pyramid f64 1.11/1.13/1.16 s, Interval 1.37/1.37/1.36 s; neck f64 0.37/0.36/0.36 s, Interval 0.43/0.43/0.42 s. `.config/nextest.toml`'s comment now reads 1.37/1.16/0.43/0.37 (the slowest of three). All four stay in the slow set.

7. `by_projection`'s doc now says the bound is `trim_low` less the stop's certified error. It says why that is sound against the band: the error is the edge's own residual off the carrier, so the face's extent is known no finer than it, as `by_placement` reads its own trim.

8. One home for each:
 - `foot_station` (three sites);
 - `witness` (the shared placement tail);
 - `one_disc_radius` (the quarter-reach rule; part_distance's `carrier_reach` is gone). It reads the certified bracket where `carrier_reach` read the structure bracket.
 - `stop_clear` takes the reach, so no `Ball` is built for its radius; its doc is corrected. The band comparison now lives in `clear_at_band`, which `Ball::clear_as` and `stop_clear` both call. The recourse roster lists it beside them, as `Call` and `FORWARDS` entries.

9. Small text: the four `Near → Undecided` stubs say why at the arm; the module doc names the second reading; `NEAR_CUTS` says what spends it and why 64. Measured: every stop that clears on every row does so at 0 cuts, so the 64 are for a loose first low end. The closed row says the 4 rests are Undecided(Cuts) at s=1e-5 too. Its Built section says "a new means under the sentence".

10. Cost, before = projection off (P1), fastest of 3:
 - Part asks, the `time_the_asks_…` harness:
   - `vertex_alone` (pyramid s=1e-5): 1428 asks, 2.293 → 0.018 s.
   - The Interval tongue needle: 440 asks, 1.238 → 1.298 s (+5%).
 - Wholeness: topo's lib ci makes Whole asks in one row only, which has a stub door. So I timed what `a_point_clear_of` makes: 400 points read through the real door beside a holed block's top face, 0.024 → 0.032 s (about +20 µs a point). 400 segments there: 40 s → 0.085 s. Verdicts identical.
 - Not material, so no row filed.

11. No gate requires a line per `cell_region_*` predicate. The file's own tables carry one per name, so I added `cell_region_near_gap`'s line.

Argued-down items: not done. The sliver row has the one sentence on by_placement after by_projection, and one on `Near`'s premise.

MUTANTS (probe build, PLACEMENT_MUT=<name>, on 4ed2a9380a; rows = margin_rows, part_distance::rows, rest_rows, 32 rows):
- nostep1 (R1 M_SKIP1): a_set_about_a_piece_is_placed_past…, a_set_whose_piece_comes_within…
- nooff: a_set_whose_piece…
- high: a_set_whose_piece…
- noreach (M4): a_set_about…, a_set_whose…
- noerr: a_set_whose…
- onedge: survives (arm made explicit, mutant dropped)
- nopremise (new, item 2): a_set_about_a_piece_that_leaves_the_carrier…
- noproj (P1): a_part_square…, a_straight_part_beside…, both pyramid rows
- nogate (R1 M_NOGATE, the check inside by_projection): the_projection_is_not_read_where…
- noplane, noline, posed: the_projection_clears_only_what_its_premises_hold
- nohull: a_part_square…
- inside (P2), undec: a_straight_part_beside…
- pflip (by_placement In/Out flipped, for the neck text): a_straight_part…, the_projection_clears_only…, both neck rows ×2 scalars
- nostand: the stand-down lifted, see the item 3 table.

CHECKS on 4ed2a9380a, local, gate env, opt 1:
- clean: fmt; clippy -D warnings for topo (all targets and features, and lib); scripts/run-gates.sh; the rustdoc pass for topo (doc-gate flags); work.py lint.
- topo lib + tests/all, ci profile: 5562/5562 at the default ε, at 1e-6 and at 1e-12.
- sweep ci: 3061/3061.
- `recourse_roster::every_decided_name_has_its_door_and_every_site_is_read`: green once the roster lists `clear_at_band`.
- The edited files' rows (cell_region, part_distance, rest_rows, slow ones included): 30/30 at the default ε, 1e-6 and 1e-12.
- New rows alone: 5–17 ms each, under the 0.25 s bar.
- Hosted CI not run; the PR is not undrafted by me.
Not pushed: the probe worktree (env switches, traces, a cost probe). Its patch is local to this box only.
