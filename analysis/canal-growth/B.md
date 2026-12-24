# Review of PR 10456 at f833c8c890a (merge base 1efd3f66b6a)

**Verdict: NOT-MERGEABLE-AS-IS.** The core proof (cells, chain, layers) held up against an independent computation. Three kinds of false statement still leave the reading, each demonstrated, and removing most of the proof's links turns no test red.

**Method.** I wrote an f64 oracle from the definition, sharing no code with the PR. It uses its own distances and gradients, grows centres and feet step by step, and takes curvature by differences. It was run in release on:
- the PR's table, slanted and offset cylinders, and open arcs;
- 490 random poses over plane, sphere, cylinder, cone and torus, both sides, open and closed, balls and flats (seeds 1, 2, 11, 12, 13, 21).

A second program put real bodies through `fillet_edges` and `chamfer_edges`.

## Findings

**MAJOR 1. On an open edge, stations past its ends decide, so false folds and false stops are stated. DEMONSTRATED (library calls).**
- `growth/read.rs:176` and `growth/flat.rs:364` read every cell over its whole `(-h, h)`. The first and last cells are centred on the edge's ends, so half of each is not the edge. A cell may be 1/8 of the edge long.
- Hole 3 in shaft 10, an open arc of nearly half the rim, ball 3.1: true least fold **+0.131 mm**, returned [-0.037, -0.0005] mm. The battery would say "folds".
- Same hole, open arcs, flats of 20.3 and 21.0: `Stops(FootRunsOut)` on 6 arcs where the foot reaches the setback at every station I sampled on the edge. The station named lies past the end.
- The fold is off in milder form on many random open edges. In seeds 11 to 13, 28 of the 270 poses read a least below the true one, all of them open.
- `Growth::sections` says the pieces may run past the ends. `Growth::chord`, `Growth::fold` and `Stop` do not, and the README says "at the final size … over the whole edge".
- Not shown on a body: the cuts I wanted are refused by the Boolean (`ImageMismatch`).

**MAJOR 2. A flat is accepted through and past the size at which its two feet meet. DEMONSTRATED (library and body).**
- The chord is read at the final size only. Two parallel cylinders of radius 10 make a lens 8.718 wide.
- Flats of 9 and 12 return `Ok`, with chords of about 0.28 and 4.59 and a positive fold. The feet have passed through each other, so the band is inside out.
- On the extruded body, a 9 mm chamfer is told `ChamferArmUnsupported`. `sweep/README.md:252` now says that means the blend exists.
- The row asks for the chord "at the final length", so this follows the spec's letter. The definition ("the one that its edge grows into") needs the chord definite over the growth. A ball cannot do this.

**MAJOR 3. The size and reason of a stop are often not where the growth stops. DEMONSTRATED.**
- `UngrownWhy::Stops.by` is documented as "The size it stops at" (`blend/mod.rs:2310`), and `Stop::size` as enclosed. It is only an upper bound, three ways:
  - *`bore()`* (`growth.rs:469`) answers when no nearer stop was found. Random poses, stated against true: 5.98 for 0.51, 2.15 for 0.53, 1.34 for 0.54, 1.56 for 0.18, 2.44 for 0.31. The user is told that the ball "fills a face's bend" at 5.98, when it is caught at 0.51.
  - *`FootRunsOut`* reports the first station that failed, not the least. On the PR's own 3-in-10 shaft body, a 25 mm chamfer is told 0.0212 m. The true limit is 0.0200.
  - *`beside`* can enclose a later critical point. A torus/cone pose asked for 7.08 states `Pinched` at 2.6526, and the growth stops near 2.12.
- Refusing is right in every one. The size and often the reason are not. The PR's first sentence promises "why, at what size and where".

**MAJOR 4. The proof's links have no test. DEMONSTRATED.** I put 12 switchable faults into the library and ran all 15 `growth` rows in release.

| Link removed | Rows red |
|---|---|
| a stop need not be joined to the edge (`joined` skipped) | 0 |
| the path to a stop may cross an open edge's ends | 0 |
| the path's end need not be on the layer's cell | 0 |
| a cell need not run into the next | 0 |
| the last cell need not run into the first | 0 |
| a layer need not start on the one below | 0 |
| an open edge may "arrive" before it sets out | 0 |
| a cone's contact may pass the apex | 0 |
| a foot's bracket need not hold the last step's foot | 0 |
| the bore answers at once | 0 |
| a foot's bracket need not rise | 2 |
| the fold read over the ball's whole circle | 5 |

- A row that kills the first two exists. Take hole 3 in shaft 10, an open arc from 5% to 45% of the rim, balls of 3.6 and 4.0. It grows, and the PR is right to accept it. With `joined` skipped, it states `Pinched` at 3.5.
- With only the ends check removed, the arc from 2% to 30% at 4.0 states the same false stop.
- The body rows were not run under faults.

**MINOR 5. Ball blends on ordinary open edges are proved to the size asked for, then refused `Undecided`. DEMONSTRATED.**
- After the layer that reaches `asked`, `Run::ball` (`growth.rs:376`) grows one more, only the band's half-width (1e-8 m) thick. On an open edge that sliver often fails.
- An 8 mm arc of a tilted 5 mm boss on a plate failed at 0.1, 0.5, 1 and 2 mm: 4 of 4, in about 0.02 s each, with nearly all the work left.
- In seeds 11 to 13, 7 of the 12 open balls that exist but were undecided failed this way, and one closed ball.
- The user reads "not settled: the reading proves it to 0.001 m" for a request of 0.001 m. The PR's limits section omits it.
- Likely cause, not checked: the cell across the sliver is thinner than the uncertainty of the end carried into it.

**MINOR 6. `StopKind::ContactsMeet` can never be returned. BY INSPECTION (argument).**
- `joined` needs `∇φ₁ − ∇φ₂` to have a positive part along `up` over the first piece, which holds the critical point. There the two gradients are equal, so the piece always fails.
- Such points also come as a whole line (every ρ along the common normal), so `pinch` cannot isolate one.
- `GrowthEnd::ContactsMeet` and its sentence, decision arm and facade row are therefore dead.

**MINOR 7. `sweep/README.md:252` overclaims. BY INSPECTION, partly demonstrated.** "Where one does exist it refuses `SpineUnsupported` or `ChamferArmUnsupported`, so those two say something of the kernel." The same two refusals go out when nothing was judged: a node end, a spline, a spindle (`told`, where `judged` gives `None`). The equal tee's rim gets one, as does MAJOR 2's lens.

**MINOR 8. Two gaps in `joined`'s argument. BY INSPECTION; no pose found for either.**
- The path to the stop may dip below the layer's least size (only ρ > 0 is asked), but the ends' paths are cleared only in and above that layer. So "inside the strip" is not shown there.
- Where the path rises above the critical size but stays under the size asked for (`stop.rs:49`), only sizes from the path's top on are refuted. The stop is still stated at the critical size.

**NOTE 9.** An open edge that is almost a whole loop is `Undecided` at size 0: flats of 8 and 10 on a rim with a gap of about 0.03 to 0.06 in 19. `reaches` (`tube.rs:330`) cannot separate the end from the start within one cell. DEMONSTRATED.

**NOTE 10.** Asked for exactly the limit (3.5 in the 3-in-10 shaft), the reading is `Undecided` after 2.2 s. The answer is honest.

## The brief's claims

1. **The argument: holds**, by inspection and by every closed pose tried. Each cell's across-slope determinant is clear of zero, so the path runs one way through every cell. A forward walk back into its first cell is therefore a whole component, and layers share a size. I found no branch change and no midpoint that decides. Open edges fail in what is read (MAJOR 1), not in what is carried.
2. **The stop: no false one found on a closed edge.** `joined` is sound but for MINOR 8, and it does real work. The size and reason stated are MAJOR 3.
3. **The first layer: holds.** At size zero the centre is the edge's own point and the offsets cross there, so nothing is singular. Decided at least sines from 0.31 to 0.87, on both sides.
4. **Fold, contacts and the table: confirmed** independently. The fold begins between 3.02 and 3.03. The stops are 3.5 and 0.75.
5. **The flat: no foot jumped** to another part of the section. A support's extension does count: past the edge's end as a stop (MAJOR 1), and past the other edge as room (MAJOR 2).
6. **Runs: no wrong joining found.** `RunOut` for part of a seam-cut rim is true and its advice works; `Seam`'s door would not list that rim. The equal tee refuses as not built, as documented. Two edges of a pair can meet at a node where no other edge of the pair remains, so the comment at "Where more than two edges of the pair meet, its two surfaces touch" is not the whole test.
7. **Agreement: no acceptance or stop contradicted the oracle on a closed edge.** Two oracle conventions account for the rest:
   - it caps a flat's fold at the setback;
   - it steps over a cone's axis, where the PR's definition stops.

   I compared with the definition, not by calling `arms.rs`.
8. **Undecided.**
   - Slanted axes (30, 45 and 60 degrees) and offset axes (2, 4, 5 and 6.5 of 10): 35 of 36 decided. The miss is a 3.6 ball at 30 degrees.
   - Random poses: 69 of 270 undecided, 53 of which exist.
   - The refusal says truly that it is the reading's limit, except as in MINOR 5.
9. **Cost: in proportion in release.** One judgement: median 1.5 s, 90% under 7.3 s, worst 13.5 s, with three running at once. The PR's rims take 0.1 to 1 s, and bodies 0.05 to 2.2 s. The 15 rows take 30 s together. The opt-0 minutes come from the build, and buy little (MAJOR 4).

## Deviations from the spec

- **Reported:** whole-circle stops, shallow crests, nothing built.
- **Not reported:** MAJOR 1, MAJOR 3 and MINOR 5.
- "On the arms that exist it agrees with their closed forms": tested against closed forms written in the test file, not against `arms.rs`.
- The row's status is still `dispatched`.

## Style

Questions exercised: Q1 to Q8. The findings that matter most are marked (*).

- **(*) Surface with no user** (Q7, sure). `sections`, `swept`, `Section`, `Piece`, `Piece::place`, `Piece::ends`, `Layer::ends` and `beside_the_ends` are read by nothing outside the tests. The row does not ask for them. They are "for the units that build and clear the band", and belong with those units.
- **(*) Three dead or near-dead names for one event** (Q5, sure). See MINOR 6. `UngrownWhy::ContactsMeet` remains for a flat, where it fires only if the feet meet within tolerance at exactly the size asked for.
- **(*) One argument written four times** (Q2, sure): the `growth.rs` header, `tube::layer`, the `geom-brep` README and the PR body. "So the edge is carried to one path, once round" is in two of them nearly word for word.
- **Krawczyk's step is written out twice more** (Q1, sure), in `Cell::image` and in `pinch`, beside the one in `curve_face/spline_face.rs`. `krawczyk.rs` is the shared home and has only the inverse.
- **A support's distance has several spellings** (Q1, likely). `value`, `jet`, `slopes` and `on_the_axis` each restate the cone's and torus's formulas, with no test that they agree.
- **Unexplained numbers** (Q7, sure): `0.02`, `1e-9`, `1e-14`, `4.0`, 24 and 14 rounds in `stop.rs`; `1e-3`, `3e-2`, `1e-4`, `0.7`, `16` in `flat.rs`. `tube.rs` names most of its own.
- **`Run::flat` is one function of about 150 lines** (Q7, likely), holding the station search, the stop search and both readings, with three work budgets. It drops the caller's `work` for a new one, so `WORK` does not bound a flat.
- **Tuples as parameter lists** (Q7, unsure): `(from, to), (longest, size)` and `(grown, size)` are easy to swap, and nothing would notice.
- **A test of a derive** (Q3, sure). `a_run_goes_on_over_one_footing_alone` checks a derived `PartialEq`, not that `run` uses it.
- **A slack that hides the defect** (Q3, sure). `holds_sampled` in `an_open_edge_is_judged_over_its_own_stretch` would catch MAJOR 1, but its arc has its least fold well inside.
- **Small** (sure): `chain_at` says "`None` where it is not shown" and returns a `Result`; one doc line in `bend_toward_the_arc` is not wrapped.

Ratings:
- **Idiom and structure: 3/5.** Typed and clearly split; carries unused surface and one very long function.
- **Test quality: 2/5.** Good closed forms for the values, but 10 of 12 faults in the proof pass.
- **Doc and comment honesty: 3/5.** Limits are mostly stated plainly, but `by`, `Stop::size` and the README's "where one does exist" are untrue.

## What using it showed

- For whole rims the messages are what a user needs, and lowering the radius as told works.
- For a chamfer that runs out, or a stop at a bore, lowering to just under the size named refuses again.
- Open edges are the weak half: wrong folds, and refusals at sizes already proved.

## Not checked

- Clippy, rustdoc, `interval` rows and ε other than the default.
- `editor-core`, `pncad`, demos, and a merge with current main.
- `arms.rs` called directly, and MAJOR 1 on a body.
- No second review was seen.

## Gate

On f833c8c890a, `gate ok` reads *success*, but the PR is a draft: lint, tests and the slow set all read *skipped*. **No hosted run has tested this commit**, and the PR says clippy and rustdoc were not run locally. It needs a real gate run before any merge.

## Files

- Probes as a patch: `/home/user/scratch-this-lane/probes.patch`. It also adds a `[[test]]` target to `geom-brep`'s Cargo.toml, for my use only. The 12 faults are not in it.
- Outputs are beside it: `bodies.txt`, `f11.txt`, `f12.txt`, `f13.txt`.
- Nothing was pushed or posted.

