STRATA FIX PASS 6ec1163e24

Branch `embed/rest-head-strata`, pushed. It merges 4ed2a9380a, be5461b879, 8cae1b3702 and origin/main (22 Dec, after 9713 merged). Merge-only, no PR opened. After the first merges and before any change, the unit's rows were 38/38 and the head cuts matched the body. All 13 items landed; none is left open.

THREE THINGS TO KNOW
- **Item 9's premise is false, so I recorded the opposite.** No reach was lost on the lens wall. I built the lens census on the placement's head: the ellipse edge's head stops at parameter 2.0755e-8 before AND after, in all four f64 poses. Times the radius 0.53, that is the 1.1e-8 chord. "2.1e-8 → 1.1e-8" compared a parameter with a chord. Not re-measured at Interval.
- **The placement's premise check is changed.** `piece_off_carrier` read a curved piece by its cover's ball (about half the piece's length), so a long ruling could not be placed near a cylinder wall's rim. It is replaced by the mean-value bound, `piece_farthest_from_carrier`. The placement's rows stay green.
- **I edited PR 9718's body** by REST, since item 3 asks for its causal story to be corrected. I also updated its names, numbers, mutants and checks. The title still says "(stacked on 9713)"; I left that to you.

ITEMS (rows: E = `a_piece_is_read_against_an_edge_only…`, F = `a_piece_is_within_the_level_of_a_face…`, H = `an_edges_heads_end…`, T = the taper heads, P = the slotted pyramid, N = the necks, O = the planar oracle)
1. Foot term: arcs near and across an edge's end, in E and F.
2. Circle height: tangents above, below and crossing the arc's plane, in E. E also covers arcs either side of `PAST_A_HALF_TURN` and a piece through the axis.
3. Hull: P asserts every head stops at `Floor` and at most 12,000 cuts. The square piece and the `Point` were already pinned by the placement.
   - Mechanism, traced: under the old rule a piece whose chord's low end is about 1e-24 against 1.4e-15 fails as a line, while its halves read zero, become hulls and pass. The head creeps one half at a time. With no hull the halves fail too, so there is no stall.
   - The factor is a choice. Cuts at s=1e-3: 1.01 and 1.1 give 10348, 2 gives 10352, 10 gives 10472, 100 gives 11708, 1e6 gives 51412 with 8 `Cuts`. All three texts are corrected.
4. Spans with end brackets 1e-3 wide, on a line and an arc, in E.
5. Rulings on a seamless drum's wall, in F.
6. I corrected the item's text, not the code: a foot past the bracket is a point of the stored edge whatever its vertex's error. The argument is in the work row and at `inside_span`.
7. The double is gone. H reads the described cube's top through the real region door.
8. The 45° taper is pinned. The taper bound is the leave plus 8 roundings of height over the slope (was 1%), stop `Floor`, at most 400 cuts (measured 314 at most at ε 1e-9, 353 at 1e-12). The stand-down text now says "ε under 1e-9", matching its condition.
9. See above.
10. README row rewritten to the placement as it stands; the strata are not in it, since that row is about `cell_region`. Timings below.
11. `Stretch::mean` is the one home, its step rounded outward; `forms_along` serves both directions. The sweep found no other mean-value reader with that spelling. It cannot match a step computed elsewhere and passed in.
12. `farthest_from_vertex` / `_edge` / `_carrier` bound from above; `within_by_surface` answers the bool; `flat` is read from the surface.
13. All done. `head_cuts_of(f)` is a scoped counter, `piece_within` is private, and `exact_segment` is the one test helper (it replaced six spellings). The conic row names the circle arm. The `the_taper_charted` hooks stay, now used by a pinned row.

MUTANTS (both reviewers' and the author's; 38 rows each)
- no placement (A1, R1-1): F, P×2, O
- `Undecided` as `Inside` (M5, R1-10): F, T turned×2, P×2, O
- span dropped (A2): E, F, N pinch×2, O. Line span only (R1-2) and straight foot check (M10): E, F, O
- near sides (M2, R1-6): E
- foot step (R1-9) and both steps (M4): E, F. Offset step (M4b, R1-8): E
- both ends on a circle (A3, R1-3), sector (M3, R1-7), no height (M7): E
- vertex by the middle (M1, R1-5): F, N×4, O, the cube's oracle
- flat piece by its middle (M9): H, T×4, O
- reach 0 (M8): F
- no hull (M6b, R1-13): `a_part_square_to_the_plane_and_a_point…`
- old rule (M6a, R1-12): P×2
- middle arm first (A4, R1-4): survives, cost only
- NOT re-run: factor one, always the hull (R1-11). At a factor of 1.01 every head finishes.
They ran on this pass's code before the last main merge and the timing commit.

NUMBERS
- f64 cuts: cube 3168, pyramid 10352 / 10322 (were 10348 / 10314), neck 3180 (was 3152) and 3176, tongue 5698 (was 5700). Taper 313 / 314 / 313, measured before my refactor; the pinned rows now hold at most 400.
- EMBEDCORNER, 48 bodies: 4048 rests, all `Clear`, every head at `Floor`. I chose the z spans (0,1), (0,0.5), (−0.5,1.5), as the body does not name its three. Read before the last main merge, as was the lens.

TIMES (gate settings, alone, 3 runs)
- `walls_parting`: f64 0.456/0.528/0.442, Interval 0.498/0.499/0.494 s.
- `every_carrier_floor…`: 0.258/0.277/0.220 s, so it moves to the slow set.
- **Pyramid: f64 5.26/5.38/4.30, Interval 5.03/4.56/4.81 s**, against 1.16 and 1.37 on the placement; the strata's cost, already slow set. Necks' pinch up to 0.41 s. nextest comments updated.
- E, F and H at most 0.022 s; T at most 0.18 s.

CHECKS on 6ec1163e24, local
- Clean: fmt, clippy `-D warnings` (all features and targets), run-gates, rustdoc for topo with the gate's lints, work.py lint, slow-set names for topo. Clippy on the plain lib was clean before the last main merge and not repeated.
- topo ci (lib and tests/all) 5647/5647; sweep ci 3060/3060.
- New and edited rows, slow ones included, at ε 1e-9, 1e-6 and 1e-12: 38/38 each.
- Hosted CI not waited for. main has moved on by 21 commits since my merge.
