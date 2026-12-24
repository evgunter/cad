# Review of PR 10456 at f833c8c890a (merge base 1efd3f66b6a), lane this-lane

## Verdict: NOT-MERGEABLE-AS-IS

The core is sound where I could test it: cells, chain, layers, and the fold and chord formulas for a closed edge. The ball reading never disagreed with an independent computation about *whether* a closed edge grows.

What is wrong is what gets stated:
- **Open edges** are told of stops and folds that are not theirs, on real bodies through the public door.
- **Closed edges** are told a size, and sometimes a reason, that is not where the growth stops.
- **A chamfer** whose feet have already met and passed each other is accepted as grown.

M1, M2 and M4 each refuse or accept wrongly. M3 states a wrong size.

Probes ran in release, against the PR's own module or its sweep door, with oracles written from the definition. "Mine" means my own integration of the growth flow.

## Findings

**M1. MAJOR, sure, DEMONSTRATED (API and body). An open edge is told "the ball is caught at 3.5" when its growth passes 3.5.**
`growth/stop.rs`, `joined` (the "Within the layer the ends' paths are in its first and last cells, and above it they are carried on" step).
- **Cause.** The joining path may dip below the layer it starts from, since only `rho > 0` is asked. The ends' paths at those smaller sizes are never checked. So the path goes round the edge's end underneath, to a singular point outside the edge's part.
- **API.** Hole 3 in shaft 10, edges that do not contain the thin station: 9 of 60 random open edges were given a false stop.
- **It contradicts itself.** Edge [0.0076, 0.7267] rad is proved to grow at 3.52, 3.56, 3.6, 3.7 and 4.1, and told "stops at 3.5" at 3.8, 3.9, 4.0 and 4.2. My flow loses none of 201 stations at any of these.
- **Body.** Shaft cut flat at |y| = 2.9997 mm, then drilled. `fillet_edges` at 3.6 says not built, so it exists. At 4.2 it says "no ball ... grows from the edge: at 0.0035 m it is caught".
- **Cause confirmed.** In a copy I refused paths that dip below the layer. All 9 false stops vanished, and all 9 sizes were then proved to grow.
- **That guard is not the fix.** It also turns the true stop in `an_open_edge_is_judged_over_its_own_stretch` red. The ends' paths need checking at the smaller sizes.

**M2. MAJOR, sure, DEMONSTRATED (API and body). Open edges are judged on stations past their ends.**
`growth/read.rs`, `ball` (`(-c.h, c.h)` for every cell) and `growth/flat.rs`, `Run::flat` (the same ranges).
- The first and last cells are centred on the ends, so half of each lies off the edge, up to 1/8 of its length. The `sections` doc says they "may run a little past". Nothing says that refusals are decided there.
- **Flat, false stop.** In 15 of 20 random open edges with a setback the whole edge has room for, the answer was `FootRunsOut` at a station before the edge's start. Example: edge from 1.0494 rad, true limit 23.29 mm, asked 23.01, told it stops at 22.75, at station 1.0291.
- **Flat, body.** Shaft cut at |y| = 1.5 mm, chamfer 22.5: refused at 22.465, "near (0.009874, -0.00158, 0.00255)". That y is outside the cut.
- **Ball, false fold.** Cut at |y| = 2.997, fillet 3.2: "folds over itself", margin [-5.0e-5, -2.8e-6] m. Over the edge itself the least is +1.4e-4 (mine). The door gives "not built" at 3.1, "folds" at 3.2 and "not built" at 3.3.

**M3. MAJOR, sure, DEMONSTRATED. The stated size, place and reason of a stop are often not where the growth stops.** The refusal itself is right. The sentence is not, and `Stop::size` ("the largest size the growth can have reached, enclosed") and the README's "what fails, at what size and where" are untrue. There are three routes.
- **A later pinch** (`stop.rs`, `beside`). It returns the singular point it happened to propose. For holes off the shaft's axis by d, the first stop is (R-a-|d|)/2, and 16 of 200 were told a later one. Example: hole 5.702 off by 0.752, asked 5.56, told 2.5252, true 1.7731. Asked 1.80, the reading itself says 1.7731. Someone who reduces to 2.4 on that advice is refused again.
- **The bore** (`growth.rs`, `Run::bore`). An upper bound is stated as the stop. The PR's own torus fixture (true limit 2) is undecided at 2.1 and 2.9. At 3.1 it is told "Headroom, at 3". A slanted hole of true limit 3.5 is told 10. So the whole-circle row's "It is no false answer" holds only below the bore.
- **A flat** (`flat.rs`). It stops at the first station that fails, not the shortest. On the PR's own body, chamfer 25 is told 19.99 mm at one rim and 21.22 mm at the other, which is its mirror image. The true limit is 20 at both.

**M4. MAJOR, likely, DEMONSTRATED. A chamfer whose feet have met and crossed is accepted.** `flat.rs` reads the chord at the final setback only.
- On a crescent section the two feet meet at the other tip and then swap sides. The chord goes to zero and grows again.
- **API.** Napkin ring (sphere round a bore), bore 5, height 6. Flats of 6.6, 7.5 and 9 mm are `Ok` with positive chord and fold.
- **Body.** Bore 10, height 4: `chamfer_edges` at 5 and 7 mm answers "not built", which the README says means that one exists. Its foot would be past the other rim.
- I say "likely" only because the README names meeting contacts as a failure without saying "at any size on the way". By "the band is the one that the edge grows into" it is a stop. `Growth` is meant to be handed to a builder.

**m5. MINOR, sure, DEMONSTRATED. `crossing_cylinders_agree_with_their_closed_form` fails on its own at about 1% of seeds** (6 of 414 runs on unchanged code). Two different causes:
- `CAD_FUZZ_SEED=0x54b55a68b874a772`: `Undecided`, given up in `chain_at` at exactly the size asked, with 59,302 of 60,000 cells left. It is not out of work, so this is a fault in how the zero-thickness layer starts or closes. Another case, square axes: shaft 12.4458, hole 2.7577, ball 3.5822.
- `0xf54adbd4c22b9e18`: a stop enclosed only in [2.2616, 2.4782] because the joining path bulges.

**m6. MINOR, sure, DEMONSTRATED (planted faults). The rows cannot see the arguments the PR asks reviewers to look at.** All 17 stay green with each of these removed:
- all of `joined` (any critical point accepted);
- its last step, `carries`;
- the check against the ends;
- `runs_into` (cells need not connect);
- `reaches`' test on the start;
- the flat's bracket holding its last angle;
- the growth past the size asked.

Red as they should be: strict containment, the fold over the ends only or the whole circle, the flat's fold sign, `rises`. Not tying a closed layer to the one below ("nostart") gave only one red, in the flaky row, so I do not count it as caught.

**m7. MINOR, sure, BY INSPECTION. `StopKind::ContactsMeet` cannot be returned**, so `GrowthEnd::ContactsMeet`, its sentence and its arms are dead.
- At such a point the two slopes are equal, so `rising` in `joined` contains zero and the first piece always fails.
- Such points also come in whole lines along the common normal, so Krawczyk cannot isolate one.

**m8. MINOR, sure, DEMONSTRATED. A flat's chord lower bound is -inf as it nears zero** (`flat.rs`, the square root of a slightly negative enclosure).
- Napkin ring at 3.9 of 4 mm: "undecided: enclosure [-inf, 1.9e-5]", after 16 s.
- At 3.6 the least is about 7e-5 m, far above the band, and the lower bound is still -inf.

**m9. MINOR, sure, BY INSPECTION. The README overclaims.** "Where one does exist it refuses `SpineUnsupported`..., so those two say something of the kernel and nothing of the part" (`crates/sweep/README.md`).
- The same refusal is given for an edge ending at a touch, a spline support or a knife, none of which is judged.
- The reading never sees the faces' trims, so "known to exist" in the PR body is not known either.

**N10. NOTE.** `turn` in `growth::grow` is the sign of a midpoint, and nothing refuses where that enclosure holds zero. It picks the arc of an open edge. No failure found.

**N11. NOTE.** At a wide `Interval` size, chord and fold use the path at the size's upper end only (`chain_at(.., asked, ..)`). By inspection.

**N12. NOTE.** Python sees one tag, `ungrown`, for both "impossible" and "the kernel could not tell".

## The claims

1. **The argument.** It holds for closed edges. Uniqueness, `runs_into`, shared sizes and closing are all enclosures, and each layer is tied to the last. "Once round" rests on the walk's step bound and is not proved, but a second lap would change no answer. For open edges it fails at the ends (M1, M2).
2. **The stop.** Enough to refute the size asked for on a closed edge. Not enough on an open one (M1), and not evidence of the size stated (M3).
3. **First layer.** The brief is wrong that growth is singular at size zero. The centre moves at (m1+m2)/(1+m1·m2), which is finite wherever the faces cross. The start is the edge's own point, proved by a cell at radius 0. Fine for both sides and for angles down to |cos| = 0.95.
4. **Fold, chord and table.** Correct. First fold at 3.028 mm (mine), stops at 3.5 and 0.75. Signs, arc and units checked by re-derivation and by finite differences.
5. **The flat.** No foot jumped, and an extension beyond the *section's* edge was never counted. An extension along the edge is (M2). Crossed feet: M4.
6. **Runs.** I found no wrong join. `RunOut` in place of `Seam` is true and right: `rim_of` does not list such a rim, so `Seam`'s advice would be false (by inspection). Two equal cylinders whose rim is cut by a seam might be told `Undecided` instead of "not built" (unsure, not run).
7. **Agreement.**
   - 500 sampled coaxial pairs over plane, cylinder, cone, sphere and torus, both sides, ball and flat. The 370 that crossed at a usable angle gave no disagreement on fit, chord or fold. One had a stated size past the truth (M3).
   - 150 pairs with no common axis: none refused or accepted wrongly. At least one (sphere round an offset cylinder) was told a later stop's size.
   - 80 slanted crossings: no disagreement.
8. **Undecided.** Slanted cylinders are decided up to about 60 degrees from square, then mostly not (15 of 80, all at 61 degrees or more). Axes that do not meet cost nothing extra. The wording is truthful.
9. **Cost, release, loaded machine.**
   - One judgement: 0.03 to 0.75 s for square cylinders, up to 6 s slanted, 1 to 8 s when it gives up.
   - Through the door: 0.1 to 1.3 s for the hole's rim, 1.6 to 16 s for the napkin ring's chamfer, where the answer used to be immediate.
   - Fair for a final refusal, heavy for anything interactive.
   - The 17 growth rows take 34 s in release.

## Deviations from the spec

- The spec asks for a refusal that says "which failed and where". M3 falls short of that, and the PR does not report it.
- Undecided classes are reported and filed as rows. The slant gap is reported as unmeasured, and now it is measured.
- "Crossing cylinders are decided from 0.1 rad up" is not quite true (m5).
- The PR honestly lists what it did not run: clippy, rustdoc, `editor-core`, most of `sweep`.

## Style

Questions exercised: Q1, Q2, Q3, Q5, Q6, Q7.

- **Idiom and structure: 3/5.** Clear split by question, and good types (`Growth` can only be made by the proof). Against it:
  - (sure, matters most) Krawczyk's step is written by hand three times: 2D in `tube.rs`, 4D in `stop.rs`, 1D in `on_the_axis`. The crate already has `krawczyk.rs`, whose header says it exists to share this.
  - (sure) `StopKind` and `GrowthEnd` are the same enum twice.
  - (sure) `Growth::{sections, swept, grown, size}` have no caller outside tests. `swept` is about 13,600 pieces on the torus fixture. It could come with its first user.
  - (likely) `support.rs` is another copy of distance, normal and bend beside `implicit.rs`.
  - (unsure) `Run::flat` is about 180 lines doing search, fallback and two readings. `grow` passes several values as tuples.
  - (likely) About a dozen tuning constants, spread over five files, with three separate work budgets for a flat.
- **Test quality: 2/5.** Good independent oracles. But the central arguments can be deleted unseen (m6), one row is flaky (m5), and the open-edge row uses a 1 mm ball, where reading past the end does not show. `holds_sampled`, `encloses` and `decides` are three near-copies.
- **Doc and comment honesty: 3/5.** Mostly short and precise, and limits are said. Untrue: `Stop::size`, the README sentence in m9, and the ends comment in `joined`. One comment line in `read.rs` (`bend_toward_the_arc`) runs well past the width.

## What using it showed

- The scope is right, and the hole-in-shaft sentences are good: size, reason and place, readable.
- "Not built" does not tell the user that the blend exists. The PR body's table says "known to exist"; the sentence is unchanged from before.
- The advice to reduce the size is only as good as the size stated, which is why M3 matters.

## Not checked

The PR's existing suites in place (I ran its growth rows in a copy, not the `sweep` rows), clippy, rustdoc, `Interval` and symbolic scalars on bodies, other tolerances, demos, the viewer, a merge with main, and equal-cylinder rims.

## Gate

- `gate ok` reads success on f833c8c890a, but the PR is a draft and every test and lint job was skipped. That green covers nothing.
- The PR's local runs were on 35e97c132bb. I confirmed that the head differs from it only in `.config/nextest.toml`.
- `work.py lint` passes here. `rustfmt --check` printed no differences on the four files I gave it.

## Isolation and leftovers

- I saw no other review.
- By a slip, the last body probe was built in my clone's own `target/` and not in my target directory. Same sources, and both are now deleted.
- Kept in `/home/user/scratch-this-lane/`: `probes.patch` (two example programs; subcommands `open`, `self`, `sym`, `flat2`, `off`, `ring`, `tube`, `square`, `coax`, `slant`, `mix`), `faults.diff`, and the outputs.
- Worth keeping as rows: the open-edge self-contradiction, the off-axis hole's first stop, the two rims told unlike sizes, and the napkin ring.

