# Review of PR 9028 (`embedwalk/lune-pole`) at frozen head `f374d3f6e5` — r1

**Verdict: APPROVE-WITH-FIXES.**

One real hole in the reader, demonstrated but not reachable from the walk; the rest of claim 3 survived every attempt I could build. Three of the reader's clearing arms are pinned by no row.

## Findings

### MINOR-1 — a zero-height cell just off a pole is read vacant with no proof (DEMONSTRATED, sure)
`crates/topo/src/injective.rs:3875-3878`.
- **The hole:** `if z <= a { return Some(slivers) }` carries the comment "The cell has no band: its every point is in a sliver". That is false when `v.0 == v.1` lies strictly between `south` and `north`: then `a == z`, both sliver guards fail, and the reader returns `Some([])` with no row checked and the station never asked.
- **The guard admits it:** line 3828 accepts `v.0 <= v.1`, and the reach gate at 3834 lets through any cell within `2·chart_slack ≈ 2.2e-14` of a pole.
- **Measured:** on the PR's own lune fixture, the cell `u = (1.0, 1.1)` (inside the lune), `v = (x, x)`, returns `Some([])` for every `x` from 4 ulps above `−FRAC_PI_2` (`−1.5707963267948961`) up to about 100 ulps, and likewise below the north pole. That is 200 probe rows, the same at default ε, 1e-6 and 1e-12 (runs 48928061723, 48928076705, 48928093439).
- **Consequence:** `cell_hulls` turns `Some([])` into `Part::Vacant` (`clearance.rs:5576`), so `parted_on_faces` returned `true` for such a line cell against the lune's own cell `(0.9, 1.2) × (pole, −1.5)` that contains it (`review_9028_cx_degenerate_parted`, red in the same three runs).
- **Reachability (BY-INSPECTION):** `cut` (`clearance.rs:6354`) only cuts strictly inside a cell, and depth 40 leaves cell heights near 3e-12. So the walk never makes such a cell; only a zero-height window could.
- It still falsifies claim 3 as worded, and the doc's "no ε is conceded" proof, for an input the guard deliberately admits.
- The same early return is fine for non-degenerate cells: 260 one-ulp-thin cells in the same zone all read `None` or the cell itself.

### MINOR-2 — three clearing arms of the column reading are pinned by no row (DEMONSTRATED, sure)
My mutants on the frozen head, PR rows (i), (ii), (iii) all still green:
- **Joint boxes dropped** (`ends && row` → `row`, `injective.rs:3912`): run 48928124428. Nothing of mine caught it either.
- **Non-iso piece boxes forced clear** (`injective.rs:3898-3908`): run 48928133416. No fixture in the rows has a non-iso row, so `Pcurve::chart_box` over `PIECES` is executed by no test, positive or negative.
- **Latitude-line arm forced clear** (`Axis::V => clear(free, line)`, `injective.rs:3895`): run 48928114880. PR rows green; my cap-corner row went red (cell `(1.0, 1.1) × (pole, 0.6)` across the rim at `v = 0.5236` read as the south sliver).
- **Control:** restricting `apart` to turn 0 turns PR row (ii) red at its seam assert (run 48928142940), so turn copies are pinned.

So the PR's "each mutant must turn (ii) red" holds for its three mutants, but the tongue, joint and rim parts of the proof rest on inspection alone.

### NOTE-1 — the cited pin and census runs are not on the frozen head (sure)
- Pins 48913417286, 48913601720, 48913614809 ran on `e1b91b8f77`; the head has a later main merge (`aabb8f9546`) and two more commits.
- Census run 48907968216 ran on `96a21e0b91`, before the reader was reworked.
- My re-runs on the frozen head are green for both (below), and I counted 20 endpoint reads in `sphere_pole_slivers` at head, so the claims hold. The body should cite head runs.

### NOTE-2 — the extent reading inherits the "face is its outer loop's bounded side" premise (BY-INSPECTION, likely)
`injective.rs:3871`. For a face that is the unbounded side of a non-wrapping loop it would name slivers for cells the face fills. `sheets`' `Missed` already rests on the same premise, so this is not new exposure, but it is a second consumer. In the PR's fixture the sense-flipped `other` face lifts to extent `(−4.383, 0.3)`, the correct sheet, so the fixture is not such a case.

### NOTE-3 — `Part::Vacant` from `Some([])` and the two-sliver fallthrough are untested (BY-INSPECTION, sure)
`clearance.rs:5576-5578`. `Some([])` arises legitimately only for a cell starting within about 2e-14 above `south`. A cell reaching both poles returns two slivers and is silently read whole by the `_` arm.

### NOTE-4 — thin pole cells are refused by the column reading (measured, sure)
Cells `(pole, pole + 1e-9)` off the face mostly read `None` under a widened extent, presumably because the station sits within the band of the pole vertex and the door does not say `Out`. Conservative; it may be part of why deep pole pairs still split.

### Claims that survived
- **Claim 1/3, soundness beyond MINOR-1:** 252 cells inside their face (lune and its complement) under widened extents read `None`, across south, north, thin and both-pole cells and across seam copies (`u` up to 12.8 and down to −6.2). 90 of 120 off-face cells read `Some` in the same run, by the column reading (the widened extent covers them), so the attempt was not vacuous (run 48929409343, 0 unsound).
- **Cap-corner face with a latitude rim:** inside cells `None`, cell across the rim `None`, cell under the rim read as its sliver (run 48928061723).
- **Containment closure:** `matches!(.., Some(FaceContainment::Out))` (`clearance.rs:2758-2764`), so an undecided station cannot read as off. `station_region` evaluates the 3D point, so whole turns and the twin sheet cannot fool it.
- **Memo keying:** `(side_b, window index, cell bits)`, one `LocalMemo` per `Bound`, the `capped` test before lookup; same key as `parts`.
- **`turn_ladder`:** never empty, and `None` on infinite input, so the `free` axis cannot clear vacuously.
- **Boundary coverage:** `boundary_of` puts every loop's edges, rings included, in `Boundary::edges`; a loop without a lift has `image: None`, which is not clear.
- **Sliver extents:** `south` measured at `−1.5707963267948963`; the sliver is 2-3 ulps tall and includes the real pole.
- **Claim 5:** census green on the frozen head, 20 reads counted.

### Spec deviations
None against the row. Disclosed and recorded on the row (acceptable under Q6): cells beside a pole not read, and cone, spindle and spline singular points not covered. Lifting the lathe pin is recorded on its own issue file.

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 not done: `injective.rs` is 56k lines and `clearance.rs` 12k; I read the reader, its helpers, `sheets`, `face_extent`, `boundary_of`, `cell_hulls`, `RegionMemo` and `cell_region::station_region`.

- **S1 (Q4/Q5, sure).** `clearance.rs:68-69` and `:99-104` still say a verdict is loose in two places, "the window … and a plane face's part of a cell". The sphere pole reading is a third narrowing and the header was not updated. `parted_about_loci`'s doc (`:5698-5703`) still says "each plane face's cell". `docs/predicate-dimension-audit.md:1271` describes `parted_on_faces` as plane-only. Doc rot, not code drift.
- **S2 (Q5, sure).** `clearance.rs:5491` and `:5547` describe the sphere part as a cell "its extent misses". The witness case, and the reason the column reading exists, is a cell the extent covers. The docs name only the weaker of the two readings.
- **S3 (Q1, likely).** The column reading is a chart-space twin of `cell_region`'s `Outside` (cell clear of every boundary stop plus station `Out`, `cell_region.rs:150-170`), with a carve-out at the pole. Two spellings of "this cell holds none of its face", with different clearance tests, and nothing saying they are the same rule. Class: the row already proposes extending it to cells beside a pole, which would overlap `RegionMemo::ask` directly.
- **S4 (Q1, likely).** `apart`/`clear` (`injective.rs:3864-3883`) is another hand-rolled "does a box meet a rectangle over whole-turn copies", beside `copies`/`shifted` (`:11262`), `runs`/`meets_range` (`:14748`) and `sheets`' own inline ladder (`:4660`, which uses bare `k·TURN` and an ε slack). The extent reading is a second, stricter spelling of `sheets`' `Missed`.
- **S5 (Q7, likely).** `Off<'a> = &mut dyn FnMut(bool, (f64, f64)) -> bool` (`clearance.rs:5533`) is threaded through three functions and re-closed at `:5571`. The PR body says the shape was chosen so the `bounds-allowlist` count stays at 18. A lint count is shaping the API; not how I would do it.
- **S6 (Q2, unsure).** The reader's doc is about 65 lines of proof for about 100 lines of code, and the one line that broke (MINOR-1) carries a confident comment. The proof comment and the code were not derived from each other at the degenerate edge.
- **S7 (Q3, sure).** Row (ii)'s seam asserts (`clearance.rs:12044-12052`) exercise the extent reading only. The column reading across the seam is pinned only through the shared `apart` closure. Row (iii) pins exact receipt counts `(1, 0, 0, 0)` at `depth = 20`, which can go red for unrelated walk changes.
- **S8 (Q6, unsure).** The row's split-count table and wall times are dated measurements with no guard. They are labelled "MEASUREMENT ONLY" at the claim site, and nothing computes with them.
- **S9 (Q7, unsure).** `LocalMemo::poles` reads the extent on `own` but `cell_hulls` covers the sliver on `w.surface` (`clearance.rs:5577`). The comment "a motion keeps every chart parameter" carries that, and no row runs a placed window.
- **S10 (taste, sure).** The PR also edits `work/lathe/a-whole-ball-…` with an unrelated diagnosis. Honest and useful, but it rides in an embedwalk diff.

## Rubric (1-5)
- **Idiom/structure: 3.** Clean `Part` enum and `Hull::over` split; the `dyn FnMut` threading and a fourth turn-copy spelling cost it.
- **Test quality: 3.** Good negatives and a real through-the-walk row with a main-red control; three clearing arms and the degenerate edge are unpinned.
- **Doc/comment honesty: 3.** The proof is careful and mostly right; one comment is false (MINOR-1), "its extent misses" undersells the reading, and the module header is stale.

## Runs I made
All hosted `probe.yml`, topo unless noted, on scratch branches from the frozen head.

| Run | What | Result |
|---|---|---|
| 48928061723 | counterexample rows, default ε | PR rows 3/3 green; degenerate rows red |
| 48928076705 | same, 1e-6 | same |
| 48928093439 | same, 1e-12 | same |
| 48929409343 | seam-crossing column rows | 0 unsound of 252 inside cells; 90 of 120 off-face cells read by column |
| 48928103257 | geom-core census, slow, on the frozen head itself | green |
| 48928124428 | mutant: joints dropped | PR rows green |
| 48928133416 | mutant: piece boxes forced clear | PR rows green |
| 48928114880 | mutant: latitude line forced clear | PR rows green; my cap row red |
| 48928142940 | mutant: turn 0 only | PR row (ii) red |

All eight scratch branches are deleted and the workspace removed with `clean-lanes.sh`.

## Not verified
- **Claim 6** (witnesses still refuse `Budget(Pairs)`, the split-count table, wall times): not re-run.
- **Slow-set comparisons** for topo and sweep, and the lathe diagnosis: not re-run. I confirmed only the conclusions of the PR's cited runs (pins green, its three mutants red, 48910470919 red on the main-row branch, 48923613299 red on main).
- **Non-iso rows:** no tongue or tilted-circle face was built; no topo fixture has one. Those arms are by inspection plus the mutant showing they are unpinned.
- **A face with an inner ring, a twin-sheet extent (`v_lo` below `−π/2`), placed or posed windows, capped cells:** by inspection only.
- **`curved_face_placement`'s own soundness for `Out`:** taken as given.
- **Cost on embedding bodies:** not measured.
- No local build was done.

**Foreign comments:** the PR's only comments are two `github-actions` closure-red notices (bot). The closure red on `pncad::all the_north_star_audit_has_a_row_for_every_tour_stop` was not investigated beyond the PR's own account.
