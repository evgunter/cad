# Review of PR 11533 at `c889b729b4c0264286cb5dbb5fb6de73ddfc476a` (merge base `2cc079359c68`)

## Verdict: APPROVE-WITH-FIXES

Every enclosure I checked is sound, and the change does what it is for on real bodies. But claim 5 is false, and it shows at the kernel's own ε and budget: a claim can still spend its whole budget on flux while an area 10¹² too wide is all that spoils the answer. M1 should be fixed, or the closed row reopened and the doc sentence taken out. Nothing I found is wrong by unsoundness or worse in kind than main.

Demonstrated means that I ran it. Read means by reading only. Lines are the frozen head's. Bodies `(p,q) a b c` are the PR's own spline-wall witness with other degrees and weights. Its V₀ is 0.5708 m³.

## Findings

**M1 (MAJOR, demonstrated, sure). `ClaimRound::waits` asks for flux alone where only the area can help.** `crates/topo/src/props.rs:1255`; doc at `:1250`; closes `a-claim-on-a-volume-stays-open-on-an-area-that-no-round-narrows`.
It tests whether the claim would *settle* at the least area held. A claim that is undetermined never settles there. Yet a higher least area can make it known to be undetermined, and a lower greatest area is what tells it off. "Where the round would not at the least area it holds, the flux has to narrow whatever the area is" is false in both modes.
- Unit: flux 4e-6 wide with area [0.1, 60], and flux 2e-6 wide with area [0, 1e6]. `waits` returns `flux 1, area 0`; narrowing the area alone makes the claim known undetermined. With flux 6e-7 wide and area [3.1, 60], already known undetermined, narrowing the area alone makes `tells()` true, and `waits` again asks for flux alone.
- End to end, at ε 1e-9 and 64 M work: `(11,1) 1 200 0.01`, V ≤ V₀. Every batch in the trace's tail (all I kept) asks `area: 0.0`, with the area 1.3e12 m² wide and the flux 1.5e-8. The refusal says `change: 1285.69` and `holds_at: 1285.69` m³, of a body of 0.57 m³. With a plant that always asks for both, the same budget gives `change 6.92e-9, holds_at 1.30e-8`.
- `(5,1) 1 200 0.01` at ε 1e-10: `holds_at` 5.77 m³, against 7.38e-10 with the plant.
- Main gives the same 1285.69 and 5.77, so this is no regression. It is the closed row's subject ("a question refines whatever its answer still waits on").
- Always asking for both is not a free fix: on `(5,1) 1 2000 0.001` the head ends `Undetermined` (change 2.7e8) and the plant ends `Undecided`.
- No test I ran pins the rule: the plant passes all 112 of `topo`'s `props` rows and the 7 wall rows.

**m1 (MINOR, demonstrated, sure). When a claim waits on an area, the walk still fills its batches with flux that buys nothing.** `crates/topo/src/props.rs:1898` (`worth_beside` is applied to blocks only); `crates/geom-brep/src/props/quad/run.rs:919`.
`(5,1) 1 200 0.01`, V ≤ 1.0000120·V₀, ε 1e-6, 64 M: the best unit costs 161 792 and is wanted for its area. Its batch costs 28.5 M, nearly all of it two other faces' flux, already 8.9e-10 wide. The question ends `Undecided (Wall)` with the area 1.0e-3 wide and still narrowing. It settles at 90 M. With `worth_beside` applied to every unit while an area is waited on, it settles inside 64 M (20.7 s, against 34.9 s undecided). The asymmetry is stated in `worth_beside`'s doc; this cost of it is not. Main is undecided there too.

**m2 (MINOR, demonstrated, sure). A question that waits on no area can be about 35 % slower than on main.** `rim_below_its_corner`, V ≤ 1.0000001·V, one thread, interleaved three times: main 26.2, 32.0, 24.9 s; head 39.1, 36.9, 35.4 s. Both trace as flux only.
The traces show why. The reading now carries the area pass (696 832 units against 38 400), and a batch aims at what is already spent, so each batch reaches further down the ranks. The last one takes `Cell(1)` a round further: 1 904 640 of work against 1 413 120. The answer is tighter (3.5e-7 against 5.2e-7) than was asked. The PR states the charge, not this effect of it. The same body to 1e-7 m goes the other way, 50.7 s to 19.0 s.

**m3 (MINOR, demonstrated, sure). Five faults in the area rule leave `props::quad`'s 162 rows green** (`swap_rows` left out). Main guarded the first; its test was deleted with no successor.
- A finer polygon that refuses fails the face instead of falling back (`area_blocks.rs:709`). Deleted: `a_level_whose_polygon_refuses_leaves_the_area_read`.
- `beside_the_chart` pays only the boundary defect and drops what lies off the chart (`trimmed.rs:3423`). This one would make an enclosure too narrow.
- `fixed: swept(..)` is zero, so the vertex slack's sweep is unpaid (`trimmed.rs:3312`). Likewise unsound if it broke.
- `|wound| + 2·off` is read as `|wound|` (claim 3's own constant). My density probe did not catch it either, so I have no wrong number to show.
- The polynomial grids are always built as for a first reading. This looks like cost only (read).

**m4 (MINOR, read, likely). The spline lane that is integrated exactly has none of this.** `crates/geom-brep/src/props/quad/patch.rs:213` calls `gate(bounds.area)?` on the area it holds, with no refinement of one that straddles, and `:224` reports `spent: 0`. So for a whole-face call the PR's "a face's first reading charges the area pass on every spline lane" does not hold there, nor does the extent gate refine. I built no face that straddles.

**m5 (MINOR, in part demonstrated, likely). An area with no upper end ranks last and counts as finished.** `yield_rank(∞)` is 0, `at_floor(∞, ∞)` is true, and a block of width ∞ offers no step, since `gain > FLOOR_SHARE·∞` is false (`area_blocks.rs:550`; all three run). `mean_boundary_displacement` errs on such an area, so `resolution_waits` asks for flux alone (read). In the witness the first batches do narrow it, by way of a NaN gain. I found no body that ends there.

**n1 (NOTE, read). "A walk keeps the narrower of two enclosures" is not so for blocks.** `FaceRun::advance` (`props.rs:6525`) takes the block reading as it comes. After a face has moved, `refine` reads all of it afresh, which can be wider than what was held and costs more than the pick was priced at. Sound.

**n2 (NOTE, demonstrated). Small bodies cost a little more.** Minimum of 24 runs: `ridge_u` 3.0 to 3.5 ms, `against_column` 18.6 to 19.5 ms, `wave` 52.4 to 54.5 ms.

**n3 (NOTE, checked). No hosted run has tested the frozen head.** Its check runs show every test job skipped (a draft). Run 51935390008 ended in failure on `310a141e8337`, and 51942251354 was pending on `763749e4db3c` when I looked, both older commits. The body gives the one red and the slow sets as not run. The slow sets matter: they hold most bodies whose volumes these walks measure.

**n4 (NOTE). README O6 is re-worded** ("as tight as the question that reads it needs"). The PR says so and says that no clause is retired. I agree on the substance; whether it needs Ev is the coordinator's call.

## The ten claims

1. **Covered area: held.** 48 000 cells over 8 kinds of closed polygon (self-touching, holes, chords on a cell's side, near-vertical, cells a few floats wide), against exact fractions of my own. None outside its enclosure. Widest relative excess 2.7e-12.
2. **All in or all out: held.** The same run, 3 796 cells read as whole and 24 538 as empty. None wrong.
3. **Lune charge: held.** About 2 100 blocks a run with the worst density put wherever polygon and face differ; least margin −2e-16, my own sum's rounding. The factor 2 is unguarded (m3).
4. **Mean distance: held.** 200 000 cells: neither the mean nor the greatest reach falls short, loosest ratio 1 + 1.3e-15. A halved pad turns `a_cells_part_holds_a_density_that_bends` red.
5. **Never flux alone where area could decide: false** (M1).
6. **`worth_beside`: no early stop seen, one half untested.** Taking blocks at any yield, or only the best, both turn `a_steep_walls_area_narrows_as_it_is_refined` red. The best unit always stays, so dropping cannot empty a batch (read). I did not test that spend is independent of how a surface is cut into faces: `walk_cell_faces` asks for flux alone.
7. **Bounds kept from different rounds: sound by reading**, since each holds the same true number. But not keeping the narrower area, not re-reading an area taken at another round, and not marking a moved face's cell area as moved all pass the 112 and 7 rows of `topo`. `sweep` may guard them; I did not run it.
8. **False in part** (m1, m2). Of 384 timings over 96 solids, no answer changed in kind, no two enclosures were disjoint, and the total fell from 34.4 s to 28.6 s. **`rim_back_on_the_plate` at 2e-6, five interleaved runs, one thread**: main 11.1, 10.8, 11.2, 10.6, 10.6 s; head 10.2, 10.5, 10.8, 10.2, 11.0 s. The author's 12.7 against 17.1 s is not a difference between the trees.
9. **False for claims** (M1), and see m4 and m5. For resolutions I found no gap: `(5,1) 1 200 0.01` to 2e-6 m ends with area 27.9 ± 21.7, where main has ± 2.9e10.
10. **Ten of the twelve rows read as answered.** `a-claim-on-a-volume-stays-open…` is not (M1). The row on early-round decisions and the extent gate is answered except on the exact lane (m4). The deleted tests leave the refusal fallback unguarded (m3).

## Plants

Of 15 in `geom-brep`, 10 turned a test red. Green: the five of m3.
Of 10 in `topo`, 3 turned `a_claim_beside_a_wide_area_is_decided` red: claims always asking flux alone; the area weighed even where the resolution is unmet at the greatest area; and a round no longer run for its area alone. Green: always asking for both; the three of claim 7; a resolution that never asks for area; an extent that never refines; `worth_beside` on flux as well (m1's). So **resolution's half of the PR has no row in `topo`'s `props` or wall tests that fails without it**. My `topo` build had every other module's tests switched off, because the full test build was killed for memory; `sweep` and `step-import` may guard more.

## Real bodies

- The purpose is met. `half_elliptic_cone`, V ≤ 1.0000075·V, ε 1e-6: main undecided after 24.1 s, head settled in 4.3 s. `half_cone_spline_rim`, V ≤ 1.0000068·V: main undecided after 28.5 s, head gives the true refusal in 2.3 s.
- To a resolution: `dome` at 2e-6 1008 to 628 ms, `half_cone_spline_rim` at 2e-6 128 to 66 ms, `c_prism` at 2e-6 74 to 9 ms.
- The unit's price: 0.69 to 0.79 µs over five charts of degree 1 to 11, against the table's 1.45. Even across degrees, so the weights rank well.

## Deviations not disclosed

M1 against the row and DESIGN `[tolerance.measure]`; the exact lane (m4); the slowdown by the reading's charge (m2); the lost fallback test (m3). Also, the body's table for main was built at `4570df53a`, not at the merge base.

## Ratings

- **Idiom and structure: 4.** `area_blocks.rs` is one home for what three lanes did, and I found no second copy of the old climb left. The grid set-up is still spelled at six sites (Style).
- **Test quality: 3.** The cell and sum rows are sharp. The rule of what a question waits on, the subject of the PR, rests on one test for claims and none that I found for resolutions.
- **Honesty of docs and comments: 3.** Costs and re-pinned floors are disclosed with care, but the one sentence that justifies asking for flux alone is false, and two "every spline lane" sentences are too wide.

## Style

Exercised: Q1, Q2, Q3, Q5, Q6, Q7. The three that matter most are marked.

- **Q6, `area_blocks.rs:33`, `run.rs:43`, sure. Matters.** The area's weights are measured numbers with nothing that takes them again, and their evidence is given as "PR body", which is not in the tree. My walks took 0.69 to 0.79 µs a unit against the 1.45 stated, on another day and load. That is harmless to the ranking, and nobody would learn of it. The class is every constant fitted to one run.
- **Q5, `props.rs:1250`, sure. Matters.** The doc of `waits` promises that flux "has to narrow whatever the area is" where the round would not settle at the least area. M1 shows that it need not. The sentence reads as a proof, so a reader would not look for the case.
- **Q1, `patch.rs:322`, `patch.rs:340`, `patch.rs:464`, `rational.rs:410`, `trimmed.rs:3446`, `trimmed.rs:3457`, sure. Matters.** The density's grids are laid out by hand at six production sites, two for each kind of surface in the rectangle lane alone. `nurbs_patch_face_area` rebuilds what the first reading built. A change to one has to be made in the other, and nothing would say if it were not.
- **Q3, `crates/topo/tests/a_spline_walls_volume_holds_at_every_degree.rs:291`, sure.** The witness asks two claims that both settle, so it cannot go red for a claim that ends undetermined, where the rule is wrong. The class is wider: no row that I ran goes red when a resolution stops refining its area.
- **Q7, `props.rs:1980`, `props.rs:6530`, likely.** `FaceState::Area` is a read's result that lives in the type of a face's state. Each `match` on a state then has an arm for a thing that a walk never holds, and the new `unreachable!`s are the sign of it.
- **Q2, `area_blocks.rs:557`, `run.rs:920`, likely.** The polygon's `0.75` and the one half in `worth_beside` steer every walk as bare numbers. The first has a reason beside it, the second a description, and neither says what was tried.
- **Q7, `area_blocks.rs:552`, unsure.** A polygon step is priced at twice the block's work, though it reads one block again and not two halves. It is then ranked at about half its worth. The comment there explains the gain and not the price.
- **Q1, `run.rs:798`, unsure.** `cell_face_extent` only forwards to `face_extent`, so the extent has two names.

## What I ran, and what I did not

Probes, my oracle and the planted faults (`kestrel-plants.patch`, with the batch trace) are on `review/kestrel-5337e91e`, over the frozen head. I posted nothing on the PR.
I ran `props::quad` and `topo`'s `props` and wall rows only as the baseline for my plants; all green. Not run: the other suites that the PR body lists, the slow sets, and `rim_back_on_the_plate` under claims near its volume (over 130 s on both trees). The machine was shared, with load from 1 to 8, so I trust the interleaved timings and not the single ones.
Glimpse of the other reviewer: only a directory name, `plover`, and its build scripts' names, in the build slot's process list. I opened nothing of theirs.
A side effect of mine: about four compiles on this machine were killed for memory while a build of mine ran. By their times two were mine, and one at 14:33 UTC was probably the build then holding the main slot (`plover`'s), while my express build ran beside it. A build of theirs that died then may owe it to me and not to the code.
Seen on the way: `a_face_entered_for_its_side_reads_its_volume_wherever_it_is_placed` fails now and then under plain `cargo test` (once in three runs of `swap_rows`; never in 60 alone). It asserts on an edge count that other tests seem to share. I did not trace it, nor run it on main.
