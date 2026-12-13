
## # Review: PR 9120

# Review: PR 9120 `embed/widths-as-signs` @ `3b6b60477e` vs main `c5f57c3545` (full: claims + style)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. No invalid body reads `Embedded`, no body main certifies refuses, in anything I ran. The fixes are a stale headline claim, three docs that still describe the lever, and rows whose must-refuse half does not pin what they say.

Probe branch `embed/widths-as-signs-review-a3f91c` @ `d7f86c361f` (pushed, no PR). Hosted `gate ok` = success on `3b6b60477e` (checked via check-runs; the two tour jobs were skipped there).

## Findings

**MINOR 1 — claim 4's headline is false on this base (DEMONSTRATED; doc/claim only).** PR body and unit row: `2v1`×`9v1` "Refused at edge `21v1` → Embedded", "the one valid pair that newly certifies". On real main `c5f57c3545` (built in a worktree, same probe) the pair is already `Embedded`, both orders, receipt identical to the head's (cand 3, discharged 13, certified 6). What moves is the body's receipt only: discharged 505 → 490, certified 57 → 52; verdict on both is `Refused(Uncertified{2v1, 12v1, Edge(20v1), Departure})`. So on the frozen base nothing newly certifies at all, and "refused only by `leaves_line`'s lever" describes `baf615aee`, not this base. Your brief carries the same premise.
- *My measure at the short arc's corner* (off the built body's curves): plane `2v1` (y=0) and cylinder `9v1` (r 0.1) are tangent along their shared line `21v1` (chord 2.0). `9v1`'s edges `8v3`/`15v1` leave it at a right angle toward +z and lift off the plane at second order, s²/(2·0.1): 1.234e-13 at 1.571e-7, 1.234e-7 at 1.571e-4, 1.234e-5 at 1.571e-3. `2v1`'s edges leave the line toward −z: `2v1` at `10v1` (0,0,−1); the short arc `20v1` at `14v1` (−0.037,0,−0.999), chord 5.236e-8 (5.2 Kε), meeting `21v1` at 1.608 rad. So the faces lie on opposite sides of the rim line at first order (in z), the lift is second order, and `20v1`'s far end is 5.2e-8 from `21v1`. The pair is valid there. The body's refusal is at `13v1`, where `19v1` and `20v1` meet 6.25e-4 rad off straight (not this unit's).

**MINOR 2 — claim 10 falsified: docs still describe the lever (BY-INSPECTION; doc).** `crates/topo/src/injective.rs` on the head:
- `:2540-2551` `PIECES`: "It is also the width two margins are levered at: `monotone_run` … `leaves_line` … so a longer edge or a different count moves what those two decide". No longer true.
- `:7949-7956` `SELF_INTERSECTION_COLUMN`: "times the chart's speed … metres … times the same speed, metres".
- `:10294-10302` `SELF_INTERSECTION_CORNER_DEPARTS`: "times the extent it is read over and the chart's speed … metres".
- `:326-328` `SELF_INTERSECTION_MONOTONE`: "metres", no word that only its sign is read.
The PR rewrote `SELF_INTERSECTION_CORNER`'s doc and left its three siblings.

**MINOR 3 — the spike rows' must-refuse half pins the still-levered `in_quadrant`, not the enclosure (DEMONSTRATED; test gap + claim).** Answer to claim 5's question: it is a property of this fixture and of which ray formula is taken, not of the enclosure.
- Scan (`review_probe_spike_scan`, angles 1e-20…1e-4 by half decades, cell 0.1·θ·rim, default ε): rim 1e-2: `Structural` up to 1e-7 rad, `Pair` from 3.2e-7, both signs. Rim 1: `Pair` from 3.2e-9 (spike), 1e-8.5… (slit). Rim 1e3: spike `Pair` from 3.2e-11, slit from 1e-7. The threshold is where `in_quadrant` (levered) decides acute and the ray becomes the edges' sum; below it the normals' sum cancels (1−cos θ).
- `WAS_MUTANT=quadrant:sign` (`in_quadrant` read by `enclosure_sign_as`, the filed issue's replacement): every spike 1e-20…1e-4 reads `Pair` at all three rims. Red at every ε: `a_spike_or_a_slit_is_cut_by_its_sides_sign_and_not_at_a_rounding`, `a_spike_is_structural_only_in_a_cell_holding_its_vertex`, `two_spikes_at_one_vertex_are_refused_without_a_split` (the pair reads `Certified{corner:false}`); at 1e-6 also the three acute rows.
- So "a lean at a rounding is no side" is not a geometric fact: (cos, sin) = (1, 1e-17) is exact and its sine is strictly positive. With signs, `ray_inside` refuses nothing a sound enclosure can sign.
- Claim 11: the filed `in_quadrant` issue says its band "moves cells between two sound readings rather than refusing". Measured otherwise: it is what makes these spikes refuse.

**MINOR 4 — a surviving mutant is killable; the PR's reason is wrong for `monotone` (DEMONSTRATED at a fixture; test gap).** `monotone:mid` survives all rows at all three ε. `review_probe_monotone_off_centre_at_the_pole` kills it: sphere cells holding the pole off centre — (0,1e-6)×(pole−3e-6, pole+1e-6), (0,1e-6)×(pole−2e-6, pole), (0,1)×(pole−0.3, pole+0.1), (0,1)×(pole−0.2, pole), (0,1e-12)×(pole−3e-12, pole+1e-12) — head `false` ×5, mutant `true` ×5 (a cell where every u is one point read one-to-one). The enclosure there holds zero by order one, not "at a rounding"; the PR's own pole cell is centred, where the midpoint is negative. I built no invalid body the mutant embeds (a sphere is valid), so not a MAJOR by your rule.
- `ray:mid`: differs from the head only in a refusal's name (`Structural` → `Local`) at 1e-7.5 and 1e-7 rad on rim 1e-2; never presents. Killable by a row on the name; none exists.
- `strip:mid`/`strip:zero`: tried a strip end whose second edge is turned 0, ±1e-300, ±1e-18, ±1e-12 over 0.5 (`review_probe_strip_end_at_a_straight_angle`): `Local` on head and both mutants (the frame's determinant refuses). None built.
- `vcorner` mid/zero/lever: not attempted beyond the matrix. Only `flip` pins that site (10 rows); nothing tells its sign from its lever.

**MINOR 5 — "refused by a distance" is shown only at ε/2 (DEMONSTRATED; claim/doc).** `narrow_faces_rows::half_a_band` is `0.5 * band.zero()` = ε/2, inside ε, not in the band. In the band (3ε, 0.7Kε) my dip and slanted strips are refused at the door by `Refused(Budget{Pairs: 65536})` (e.g. `3v1`×`5v1`), on the head and on real main alike. Nothing decides them; the budget runs out. Still a refusal, and unchanged by this unit.

**MINOR 6 — three re-stated rows now pass on both readings (DEMONSTRATED; test quality).** `an_acute_corner_on_a_shared_rim_reads_apart_down_to_the_band`, `an_acute_corners_ray_off_a_shared_vertex_is_read_off_its_edges`, `an_acute_sectors_pieces_are_bounded_by_the_cells_projections`: in-band legs went from `== Structural` to `Local | Structural`. At ε 1e-6 all three stay green under `ray:lever`. The docs say `Structural` at 1e-8 and `Local` at 1e-7; the assertions pin neither. They still assert not-presented, and the first still asserts not certified.

**NOTE 7.** My row filter gives 675 rows on the head, not the PR's 534; counts per cell differ slightly (e.g. `leaving` flip 29 vs 25) but the green cells are the same seven.
**NOTE 8.** At ε 1e-12 `ray:lever` is green (the spike row's doc discloses it).
**NOTE 9.** PR item 2 for `present_vertex_corner` names what the band held and not what stands now.
**NOTE 10.** The unit row cites the five-more note as 2026-11-24; the edit to that row cites 2026-11-23 (heading 11-23, ruling 11-24).
**NOTE 11.** Sweep row 13 (below): the head splits slightly more than main (994 → 998), no verdict move.

## Claims
1. **Held** (by reading each site). `leaving`: τ over `ts` = the run's narrowed columns (`graph_read`) / the cell's `v` range (`present_wall`). `leaves_curve`/`leaves_line`: rate over each whole piece; a piece holding the rate's zero always holds zero, so the walk's `Unread` still stands. `advance`: whole piece. Cap: linear in x, enclosed over [0, x.hi]. Strip end, `ray_inside`, `vcorner`: direction is the face's side. `monotone`: `rect_jet` encloses J over the whole rectangle, the eigenvalue formula is its interval extension, sym(J) positive definite pointwise on a convex set gives <F(q)−F(p), q−p> > 0.
2. **Held; found none.** Looked: `on_vertex` is on the same path before the sign at `leaving` (:11616), `leaves_curve` (:11765), `leaves_line` (:13644), and its doc states the concession (a wrong-side stretch lies within the vertex gap of the shared edge). The plane leans, `vcorner`, `monotone`, the column advance have no named concession and are exact on stored geometry. 216 narrow bodies ×2 scalars: no outcome differs between the head and main's levers.
3. **Held.** Bodies (prisms, height 1e-2, f64 and Interval; base, turned 0.3, mirrored, mirrored+turned): sliver triangles (L 1e-2, L 1, isosceles), slanted strips (slope 1e-3 and 1e-6 over the width), dip to base, spike into / out of a box, slit into a box. Widths 0.5ε, 3ε (36 each), 0.7Kε (18): none `Embedded`. Widths 1.2K, 1.9K, 3K, 30K ε (36 each): head = `WAS_MUTANT=all:lever` on all 144; head = real main on 72 (3ε, 1.2K, 1.9K, 3K; base + mirrored+turned). No valid body newly refuses. Not built: a lean at a rounding with a short edge past the band (needs an edge over 1e8 m).
4. **Partly falsified** (MINOR 1). Sweep rows, head vs real main, door logged: `snowman::a_ball_less_a_nested_ball_two_band_widths_in_is_embedded_at_the_gate` (1 ask), `band_planar_oblique_fillet::a_brick_through_a_steep_elliptic_end_is_embedded_in_every_pose` (32), `a_shallow_dome_holds_at_its_circle::…_at_f64` (30), `wedge_end_doors::a_box_over_the_cusp_line_answers_every_op` (24): identical verdicts and receipts. `a_torus_wall_corner_against_its_cutting_plane::the_fat_rings_narrow_bar_notch_is_embedded_in_every_pose` (10 asks, 2 receipts move, all `Embedded`), `pinned_corners_at_the_loft_door::a_circle_elbows_pinched_wall_never_reads_crossing_itself` (3 asks, 3 receipts move, all `Refused` at budget). Tour: first 48 bodies of `embed_walk` (7-minute cap), head vs `all:lever`: all `Embedded`, identical but `rocker/rocker` (disc 246 → 242, splits 160 → 156). Not against real main for the tour.
5. **Answered** (MINOR 3, 6). `an_end_…_by_its_corners_side` and `a_cap_lean_…_by_its_side` keep real must-refuse halves (flip and lever each red).
6. **Held.** All 675 rows green at 1e-9, 1e-6, 1e-12. The six sign rows and the conic row are unconditional fixture asserts at `Interval`; `narrow_faces_rows` runs both scalars. None skips silently.
7. **Reproduced**; see MINOR 4.
8. **Looked, none missed** in `injective.rs`: I listed every `positive(`/`interval_sign_as(`/`definite_as(`/`decide(`/`is_zero(` in non-test code. Every band-held `SELF_INTERSECTION_CORNER` read is on the PR's list (`:7392`, `:7602`, `:10508`, `:11104`, `:11449`, `:12729`, `:12890`, `:17718`); the `_SPAN` reads are distances. Not read: helpers outside the file (`Presented::place`, `clearance.rs` beyond the one call).
9. **Held.** Census passes at 364 on the head's sources. The four removed reads are `leaving`'s `ts.hi() − ts.lo()` and `advance`'s `t.hi() − t.lo()`; the diff adds no `.lo()`/`.hi()` in production.
10. **Falsified** (MINOR 2).
11. **Mostly held.** The `in_quadrant` line citation checks (7428 at `0abec2fdf5`; 7601 on the head). One sentence wrong (MINOR 3). Both issues P2/E; I would not dispute it.

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q7; Q6 lightly; Q8 not (the file is 57.5k lines).
- `injective.rs:1521` and `:1575, :2150, :12482, :13792, :17520, :18145, :19212` — the new helper is one spelling at the nine sites, but seven older sites still write `Margin::sign_of(…)` with `Band::enclosure_sign()` longhand. Eight spellings of one reading; the helper has no claim to be its home. **sure**
- `injective.rs:7308, :7315` — `positive` (band) and `leans_in` (sign) sit seven lines apart in `present_plane`, both reporting at `SELF_INTERSECTION_CORNER`. One funnel row now mixes two kinds of decision, and a reader must check which closure each lean uses. **likely**
- `injective.rs:11588-11595, :11724-11728, :13606-13616, :15175-15182` — the new doc paragraphs argue against the lever that is gone ("no length … is left in the reading", "would multiply that sign by a positive length and add nothing", "as before"). That is the change's history, not the code's present. **sure**
- `injective.rs:24852, :24882, :24934` — `1e-17` is written three times as "a rounding" with no shared name, and per MINOR 3 it is not the threshold of anything. **sure**
- `narrow_faces_rows.rs:1-7, :19` — "No body built here puts the narrow face on the leans' own path" is asserted by nothing; the row stays green if one does. `half_a_band` is half of ε. **sure**
- `injective.rs:12645-12650` — two comments merged into one run in `present_vertex_corner` ("…as the quadrant's axis. `B`'s direction for a lean…"); hard to parse. **likely**
- `injective.rs:7721, :10260` — comment lines of 106 and 129 columns left by the edit. **sure**
- `injective.rs:1510-1522` — `enclosure_sign_as` is documented as "a rate's sign" and also reads sides of lines and an eigenvalue. **unsure**
- `injective.rs:41736` row title says a cell "1e-12 across"; it is ±1e-12. **sure**
- Class: MINOR 2's stale docs are one instance of "a site's funnel-constant doc is not edited with the site". I would look at every `SELF_INTERSECTION_*` constant whose readers this program touches.

## Spec deviations
Reported by the author: `in_quadrant` and the strip middle left levered (both filed); eight rows re-stated. Not reported: the `2v1`×`9v1` claim not re-measured after the last merge (MINOR 1).

## Rubric
- Idiom and structure: 4 — one helper, arguments removed cleanly; older longhand spellings left beside it.
- Test quality: 3 — each lever is killed by a named row, but three rows pin a cancellation, three were loosened to pass both ways, and `monotone:mid` was killable.
- Doc and comment honesty: 3 — site docs are checkable; three funnel docs and `PIECES` still describe the lever, and the PR body's headline pair is stale.

## Executed vs read
Executed (default test profile unless said):
- Mutants, one build, `WAS_MUTANT=<site>:<kind>` on the probe branch. Sites `leaving|rise|column|line|monotone|vcorner|cap|strip|ray|all`. Kinds: `flip` (a decided sign reversed), `mid` (sign of ½(lo+hi) of a certified enclosure), `zero` (an enclosure with lo ≤ 0 ≤ hi read `Positive`), `lever` (main's product against the run's band; not implemented for `column`). 36 cells × ε 1e-9/1e-6/1e-12 over `cargo nextest run -p topo --profile ci -E 'test(/^injective::|^clearance::|^narrow_faces_rows::/)'`. Reds at default ε, flip/mid/zero/lever: leaving 29/3/9/1, rise 17/12/12/1, column 97/3/3/–, line 59/4/5/1, monotone 1/0/2/1, vcorner 10/0/0/0, cap 12/1/2/2, strip 8/0/0/1, ray 34/0/3/1. Same at 1e-6; at 1e-12 `ray:lever` 0.
- `quadrant:sign` over the same set at three ε.
- The probe rows named above; the narrow-face probes (`topo::review_narrow_probes`, `REVIEW_W`, `REVIEW_BASE_ONLY`).
- Real main `c5f57c3545` in a worktree: the fillet probe, 72 narrow bodies, eight sweep rows with `REVIEW_LOG=1`.
- `sweep` `band_turn_overrun_fillet_model::review_probe_fillet_corner` on head, `all:lever`, `line:lever`, main.
- The endpoint census on the head's sources. The tour walk (release), 48 of 84 bodies.
Validation of the lever switch: on the fillet body `all:lever` reproduces real main's receipts exactly.
Read only: `graph_read`, `present_wall`, `curve_onward`, `monotone_run`, `present_quadrant` beyond their call sites; the tour at 1e-12; the sweep populations whole.

Wall clock: about 2 h.
