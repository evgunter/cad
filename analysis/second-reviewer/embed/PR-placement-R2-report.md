PLACEMENT REVIEW
PR 9713 `embed/rest-trim-bound` @ 2b81a56124 (base d96775f6fa). Probe branch: `embed/placement-review-a0438a` @ 06b46d167c (not for merge; one row red by design).

## Verdict: APPROVE-WITH-FIXES
The reachable reading is sound as far as I could falsify it: 8,100 random parts beside a holed face and a tilted L-shaped cap, 2,303 cleared by projection, 0 wrong. The fixes owed are pins and text, not code: the lines that make it sound can be mutated into silent wrong `Clear`s with every committed row green.

## MAJOR
**M1. The soundness lines are unpinned (test gap; DEMONSTRATED, surviving mutants).** Each mutant below leaves green: the unit rows (`margin_rows rest_rows part_distance`, slow rows included, 33), topo lib ci (4382) and topo `tests/all` ci (1122).
- `high` — `run.high()` for `run.low()` in step 1 (cell_region.rs:753-ish loop). My fuzz then reads 20 parts `Clear` inside the band (e.g. a part touching the face at 0 distance, band 1e-8). No committed row goes red.
- `noplane` — the plane gate dropped (part_distance.rs:554).
- `noline` — `carrier.as_line()?` dropped (:563).
- `posed` — both motion gates dropped (:554 and clearance.rs:5592).
  The last three are load-bearing BY-INSPECTION (a curved part's feet are not its ends' chord; the nearest-point-on-boundary argument is a plane's). The PR body states all three exclusions; no row holds any.
The margin row's subject is "by the piece's own distance to each stop", from below; its fixtures are segments parallel to the edge, where low and high coincide. Under the review policy an untested axis that is the row's subject blocks.

## MINOR
**m1. `near_region_lifted` places a set that lies on both sides of the trim (contract/API; DEMONSTRATED, red probe).** `cell_region::margin_rows::probe_a_piece_that_leaves_the_carrier_and_returns_across_the_trim`: a half circle of radius 0.2 standing on the cube's top face at (0.5, 0.2, 1) and coming down at (0.5, −0.2, 1), read at `within = ε`. Answers `Inside` from one station and `Outside` from the other; the set is two discs, one each side. `Near`'s doc (cell_region.rs:672-681) says each point's ball cuts the carrier in one disc; a point farther than `within` from the carrier cuts nothing, so the union is not connected. Nothing checks that the piece stays within `within` of the carrier. Not reachable from this PR's one caller (a line or a point on a plane gives a convex set). It matters because the open row's item 2 names this as "the one placement" later units build on.
**m2. More surviving mutants (test gap; DEMONSTRATED).**
- `nooff` (`within = near.within`, cell_region.rs:738): survives everything, my fuzz included. At f64 `off` is ~1e-15; it only bites at `Interval`, where no row reads it.
- `nohull` (no hull branch, part_distance.rs:571): survives; projection clears fall 683→401 on the holed face. Liveness only, and no row has a part square to the plane or a `PartAt::Point` cleared by projection.
- `onedge` (`Outside` on `OnEdge`/`OnVertex`): survives everything. After step 1 the station is past every stop's error, so the door never answers `OnEdge`; the arm is unreachable in every case I drew.
**m3. The rest rows' "Red where" text is not what they catch (doc/claim; DEMONSTRATED).** rest_rows/rows.rs neck row: "Red where a rest past the pinch is cleared (a placement read on the wrong side of a face, or a projection that crosses the face's trim read as wholly off it)". Under `inside` (`Inside` → `Clear`), `nostep1`, `high` and `onedge` both neck rows and both pyramid rows stay green.
**m4. The stand-down is wider than its cause (test gap; DEMONSTRATED).** The row stands down under ε = 1e-10 at both scalars; the f64 row at `CAD_TOLERANCE_EPS=1e-12` with the stand-down lifted passes (1.5 s). Only `Interval` needs it.
**m5. The author's mutants cannot be re-run (claim only).** "M4, P1 and P2 are caught" appears in the PR body with no definition there, in the row, in a commit message or in a comment. Not re-run.
**m6. Three timings for the same rows (doc).** `.config/nextest.toml:1564-1568` says 2.6 / 2.3 / 0.55 / 0.48 s; the PR body says 1.09 / 0.86 / 0.30 / 0.26 s; I measured 1.36 / 1.11 / 0.42 / 0.38 s (gate env, opt 1).
**m7. The P3 row's pointers (filing).** It cites `part_distance.rs:538` and `:549` (the function is at 548, the projection at 559) and `rows.rs:251` (fn at 256), and two patches under `~/.local/share/cad-work/rest-of-an-edge/` on the implementer's box, which nobody else can open.

## NOTE
- **n1.** `by_projection`'s `Clear` compares the distance to the lifted 3-D edges with the band, while `Outside` is relative to the trim as the door reads it on the carrier, up to the stop's error away. `by_placement` does the same on main. Not demonstrated; in-plane it is first order in the error. unsure.
- **n2.** The brief says one stub answers `Inside`. Two do: part_distance.rs:2512 (the plateau, whole) and :2941 (both faces whole). Both mirror `RegionMemo::near`'s `Region::Whole`.
- **n3.** `tests/all` + lib ci here is 5504 against the PR body's 5539; I did not chase the 35.

## Claims
1. **Held.** Nearest point: a point of the region interior to it in the plane is a local minimum of distance only at the foot, so a point whose foot is off the face has its nearest on the boundary; holds with holes and non-convex. `trim_low` is over every non-seam edge and every vertex of every loop (`Keyed::trim_parts`, `FaceView::boundary`), an unread edge reading 0. Fuzz: 0 wrong in 8,100 (n1 is the residue).
2. **Held, by inspection and fuzz.** Every step is inclusion-isotone; the hull is convex; a short chord only widens `dir`. Five poses of a tilted cap, 0 wrong. The stored frame is the carrier; its lift's unit normal is taken as exact, kernel-wide.
3. **Held on a plane** (plane ∩ a convex neighbourhood of a segment or box is convex; the finite check is all a plane needs). A far `chart_point` only raises `off`. **Falsified for the type as written**: m1.
4. **Held.** `low()` is certified at each cut (floors carry down, never past high). Clear past the error keeps every door-read trim point farther than `within` from the piece. `Unreadable` → false; a `Band` stop clears only on `Positive` at the band.
5. **Held by reading; unpinned (M1).** No other path reaches `Outside`: three `RegionAsk::Near` arms all call `RegionMemo::near`.
6. **Held.** `None` falls to `by_placement` and the cells as before; lib and `tests/all` ci unchanged.
7. **Held, likely.** Plane points within `trim_low` of the part are one convex set holding the feet and no trim point, so all of it is decided outside; the surface less that is at least `trim_low` away. That is the sentence read directly; the nearest-point wording at the site is the same fact. It changes nothing the principle decides.
8. **Held, measured.** ε = 1e-12, `Interval`, s = 1e-4, stand-down lifted: two rests `Undecided(Floor)`. Trace of the failing sets: `off` = `within` = 4.78e-12, projected end 5.9e-12 to 9.3e-12 wide, low to the stops 4.49e-12, high 1.10e-11, error `Certified(1.0017e-12)`. Undecided, not wrong; the P3 row says what I measured. See m4.
9. **Falsified in part.** Red, by name:
   - step 1 skipped → `cell_region::margin_rows::a_set_about_a_piece_is_placed_past_the_trims_certified_error`;
   - reach not taken off (mine) → the same row;
   - `Inside` clears (mine) → `clearance::part_distance::rows::a_straight_part_beside_a_plane_face_is_read_by_its_projection`;
   - `off` dropped, `high` for `low`, `Outside` on `OnEdge`, no hull branch → **nothing**.
10. Fast rows 0.009 s and 0.014 s (bar 0.25 s). Slow rows above (m6). Roster: red only for the two 9654 names; `CELL_REGION_NEAR` is not among them. Filings: m7; otherwise they say what was measured.

## Style
Exercised: Q1 (prose and constants sweeps of cell_region.rs and part_distance.rs), Q2, Q3 (by mutation), Q4, Q5, Q7, Q8 (cell_region.rs end to end, 1323 lines; not clearance.rs). Q6 only for the stand-down.
- `part_distance.rs:489-493, 512-516, 589-593` — the foot-to-station idiom (`chart_point`, the singular check, `place_mid` of both coordinates) is now written three times, the third added here. No sentence admits it. sure.
- `cell_region.rs:739-745` against `part_distance.rs:88-93, 409, 421` — the quarter-of-the-reach rule has two homes, each matching `MedialDistance` itself. `Near`'s doc points at the other one in prose. sure.
- `cell_region.rs:772-785` against `:174-186` — the tail of the placement (`place`, then the four-way match) is the cell reading's, copied. sure.
- `part_distance.rs:395` and `:548` — two placements of a part beside a trim, tried one after the other, with different margins (the band; the certified error). On a plane with a straight part both apply. I could not tell what `by_placement` still decides there that the projection does not. likely.
- `cell_region.rs:749-752`, `:321`, `:609-615` — a `Ball` is built with a centre nothing reads, to carry a reach that is not a ball's radius. `stop_clear`'s doc still says "from a ball's centre"; its second caller passes a distance from a piece. sure.
- `part_distance.rs:530-532` — the doc opens with "`trim_low` is a distance from the part to the face's trim from below, past the band", and the function takes no `trim_low`. Its `Clear` is true only because the caller checked first; nothing at the function holds that. sure.
- `cell_region.rs:1-48` — the module doc describes cells only; the file now holds a second reading with its own types and carrier. likely.
- `clearance.rs:5584` — `RegionMemo::near` memoises nothing but the lifted boundary. Every part beside a plane face past its trim now runs a near run per stop, up to 64 cuts each, before the reading that ran before. Cost on `Inside`/`Undecided` is unmeasured. unsure.
- `clearance.rs:286-292` — `RegionAsk` lost `Copy` for a boxed arm. Nothing wrong seen. unsure.
- `part_distance.rs:2146, 2544, 2679, 2829` — four stubs answer `Near` with `Undecided` and say nothing. `:2544` knows its hole exactly for cells and not for sets. The two `Inside` stubs are covered by their "whole" comments. likely.
- `part_distance.rs:2364-2393` — the projection row's door re-derives a crossing test of its own, so the row never runs `near_region_lifted`; the only rows that run both together are the slow rest rows, which catch no unsound mutant (m3). sure.
- `cell_region.rs:904-907` against `:855-858` — the chart coordinates of a point of the top face, written twice in one test module. sure.
- `cell_region.rs:660` — `NEAR_CUTS = 64` has no row varying it and no reason for the number. unsure.
- Class: M1 and m2 are one class (a gate or a bound with no row that goes red without it). Other places I would look: `by_placement`'s `w.posed` gate and its `top < l` premise.

## Spec deviations
- Reported by the author: the rest ask is not wired (measured locally only); the stand-down under 1e-10, scheduled by the P3 row.
- Not reported: m4, m5, m6.

## Rubric
- Idiom and structure: 3 — one shared comparison, but three fresh copies and a `Ball` that is not one.
- Test quality: 2 — 4 of 5 requested mutants and 3 gate mutants survive every committed row; one yields wrong `Clear`s.
- Doc and comment honesty: 3 — the filing matches the measurement; the `Near` doc, the neck row's "Red where" and the timings do not.

## Executed, as against read
- **Built** three times in the gate env (opt 1, jobs 3). **Ran**: the six unit rows timed; eleven mutants (`PLACEMENT_MUT` = nostep1 nooff high onedge nohull inside noreach posed noplane noline nostand, each defined at its site on the probe branch) against the unit rows; seven survivors against topo lib ci and four against `tests/all` ci; four against my fuzz; the curved-piece probe; the 1e-12 trace at `Interval` and the f64 row at 1e-12; the roster row.
- **Fuzz**: `clearance::placement_probe::probe_no_part_beside_a_holed_plane_face_clears_within_the_band` (4×2×2 block, two square holes, described and scaffold) and `..._tilted_ell_cap_...` (five poses), each `Clear` checked against 4001 sampled distances.
- **Read only**: sweep ci, hosted CI, the row's lens/ruling/B∖A baselines, clearance.rs beyond the diff's sites.
- Wall clock: about 45 minutes.
