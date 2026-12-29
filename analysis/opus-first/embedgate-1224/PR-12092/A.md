

**Verdict: APPROVE-WITH-FIXES.** I found no body that overlaps by more than ε and is certified, and no certificate that main gave and this loses. The fixes are one stale tracker row and one reader-level widening to put on file. "Base" below is a run-time switch in the PR's own build that restores main's listing (each plane lists its exact arcs alone), not a build of the merge base.

## Findings

**MINOR 1. An open tracker row now states what this PR made false.** `work/embedgate/a-spheres-poses-group-its-circles-by-their-lifted-axes-alone.md:19` says two arcs of one turned circle at `Interval` "still get a plane each, and a pair whose cell holds both is refused". The planes remain; the refusal is gone. Its `## Fix` also sends the reader to a row that this PR closes. *Sure, by inspection; the behaviour was run.*

**MINOR 2. A new way into the known 2 ε gap (`Unread::Row`).** In `planes_through` (`injective.rs:31198-31206`), one face can be a curve with no value read (`Form::Row`) on the plane's own arc, zero by membership. The other can now be a side on another arc, held by value. `one_spread` then answers `Unread`, which parts.
- With the row 0.95 ε one way and the side 0.95 ε the other, 1.9 ε past each other, the PR parts them and the base does not.
- On one shared arc main already concedes this, and README and `a-shared-cells-error-with-no-value-read-…` disclose the class. Neither names two different arcs.
- I know of no body that reaches it. A curved side over two arcs that are not one conic is a run, which a plane refuses.

*Demonstrated at the reader with hand-built presentations; reachability unsure.* A line in that open row would do.

**NOTE 3. "Whichever conic it is" is pinned by no row.** Holding only conics whose own arc is within ε of the plane leaves all five reader rows green. It is a different rule: my fuzz parts 3,768 pairs under it against the PR's 5,170. The extra ones are sound. *Sure, run.*

**NOTE 4. No row has a corner point, or a corner beside a pole, on a conic held to the band, and none has an ellipse.** Listing the held arcs' ends by membership is green everywhere, my fuzz included, so nothing here tells it from the PR. My rod cut aslant, the one ellipse body, reads the same with and without the change. *Sure, run.*

**NOTE 5. The PR body undersells the fix.** At `Interval` the base also refuses:
- the bushings in the other order, once the union is turned;
- two spun sphere zones, on and off the equator, in three of four order and pose cases each.

All are embedded now, and only the bushings have a body row. *Sure, run.*

## The claims

1. **Far conics: holds.** `On` from this function reaches only `sign_on`, and the zeros' values `one_spread`. A side or corner point on a held conic always has its value read. Adding a square circle, touching or 10 m off, changed 0 of 12,000 random verdicts.
2. **By value: holds.** The whole side's box is read, at `Interval`. A curve on a held arc is refused, not read. A collapsed side's vertex is taken with no value, as before, and the corner bound does not need one.
3. **One ε: holds.** My oracles were each side's place in space.

| Test, through | Cases | Certified past ε |
|---|---|---|
| Sphere grid, `certify_pair`, stated and bracketed, with and without a box | 12,500 | 0 (worst 0.95 ε) |
| Level sides, 2, 3 and 4 arcs, all cells together, `certify_pair` | 5,615 | 0; no valid case refused |
| Random tilts, heights, boxes, 2 to 4 arcs, reader, at each of the three ε | 12,000 | 0 (worst 0.999 ε) |

With the spread switched off the last gives 930 past ε, up to 1.98 ε, so the oracle does bite.

4. **Different planes per cell: holds.** Each reading bounds all common points of its own cell pair to one slab ε thick, so nothing adds up across cells. The level-sides test is this case.
5. **Second order: no second concession.** `curving`, `tied_parted`, `lens_parts` and the horn are not handed this `On`. By inspection.
6. **Over a box: loses families and gains none.** At 0.2 ε either way, nothing that overlaps was certified.
7. **Nothing lost.** 0 against the base in the grid (3,248 gained) and in the fuzz. By inspection, a plane newly read can only add a parting.
8. **Bodies.** Bushings, shaft in bore, frustum on a rod, sphere zones and a rod cut aslant, both orders, as built and turned, `f64` and `Interval`, three ε: every union that built is embedded. One union, the aslant rod at `Interval` and 1.37e-12, refuses in the boolean itself. Frustum on its twin and spheroid zones cannot be united here.
   - **Invalid ones:** two coaxial walls sharing both arcs of a rim, each slipped off it, at 1e-9, tier 3's joinable-vertex check bypassed. All 26 completed cases past ε (1.02 ε and up) are refused at both scalars. All 12 that overlap by less are embedded, 8 of which the base refuses.
9. **Mutants.**

| Mutant | Reader rows red, of 5 | Bushings body |
|---|---|---|
| Own arc alone (PR's) | 5 | red |
| By membership (PR's) | 3 | green |
| Spread off (PR's) | 2 | green |
| Only near conics held | 0 | not run |
| Ends by membership | 0 | not run |
| Side's distance off its arc left out, spread off | 2 | green |

The PR's three do what its body says.

10. **Docs.** The module docs, `on_one_plane`, `planes_through` and the README's clauses match the code. Finding 1 is the exception in the tracker.

I also ran 775 existing `presentation_rows` at 1e-9 on this head: all pass. It merges into today's `main` without a textual conflict.

## Ratings

- **Idiom and structure: 4.** One small change that reuses `banded_on` and adds no new concept; the naming is below.
- **Test quality: 4.** The rows go red for what they say and pin both signs; the gaps are findings 3 and 4.
- **Honesty of docs and comments: 4.** The concession, the lost box case and the unfinished slow rows are all disclosed; one open row was missed.

## Style

- **Matters most: `held` means two opposite things** (`injective.rs:31202`, *sure*). The closure `held` picks the conics that lie in the plane exactly, under a comment saying that the others are "held to it by the band". It also shadows the outer `let mut held`, the list being built (`:31193`).
- **The same split is written twice** (`:31204-31206`, `:31291`, *likely*). The chain-of-lines arm also partitions rims into exact and other and calls `banded_on(On::through(..), ..)`. The two-parallel-lines arm does it by an `if`. One helper could serve all three. (Q1)
- **`frames[j].2.is_some()` stands for "is a conic"** (`:31203`, *likely*). The reader has to go back to `EdgePlane`'s doc to learn that. (Q7)
- **A rule nothing enforces** (`:416-418`, *likely*). "A tighter rule for either … is owed by the other" is kept by hand, and leaves out splines, which are held to the band too. (Q2)
- **`tilted_wall`'s doc describes another function** (`:62174-62176`, *sure*). It promises a circle "at height `h`" as an arc; the function returns only the wall and takes no `h`. (Q5)
- **`walls_parted` takes nested bare tuples** (`:62207`, *unsure*). Calls such as `((1, 0.0), (2, 0.0)), up, (0.3, 0.0)` are hard to read.

**Questions exercised:** Q1 to Q5, Q7, Q8. Q6: the box loss is disclosed with no row of its own; I would not ask for one.

## Not checked

- The slow set, including the two rows that the PR says had not ended; other crates; clippy and the doc gate.
- The slipped bodies at 1e-6 and 1.37e-12, and the rest of that matrix: I stopped it at 48 of 180 cases at `f64` and 42 at `Interval`.
- A slipped cap against a wall with both arcs shared (my cap cases slipped the wall alone), and slipped ellipses.
- The PR's comments and commit log.

