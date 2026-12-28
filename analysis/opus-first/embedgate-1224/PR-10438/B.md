

**Verdict: APPROVE-WITH-FIXES.** I found no pair certified across a crossing, and no region that misses part of its face. The fixes are one completeness fault (F1), one false statement of what is conceded (F2), tests that don't pin what they say, and stale text.

All runs were on `9dd9ff839e2`, at ε 1e-9 unless said, with mutants switched by an environment variable. "Base" below is this head with both readings and the fact switched off, not a build of main.

### Findings

**F1. MINOR (sure, demonstrated). Which crossing is found does matter; the wrong one leaves a readable corner unread at every depth.**
- Where: `injective.rs:17374`, `:17418`; the claim is at `:17261` ("Which crossing `t₁` is does not matter").
- `PLACES_ALONG` tries the far end first. If the shared edge crosses near `V`, goes behind the next edge's line and ends past it again, the far crossing is taken. The region then stretches that far whatever the cell, and the answer is `Declined::Here`.
- Repro: `cubic_along_the_line`'s fixture with net `(1,0) (1.05,0.6) (1.25,-1.5) (1.4,0.9)` gives `Here` at every cell half-width tried, 1e-1 to 1e-9. A copy that takes the nearest crossing reads it from 1e-2 down.
- In a random search of 500 draws, 16 corners were `Here` at all six sizes tried. The nearest crossing read 14 of the 15–16 I would expect it to: 14 of 16.
- This stays sound. The cost is an unread corner, and `Here` turns a `Structural` refusal into `Local` (`present_corner`). So "split, not refuse" does not end there except at the depth floor. One of the 16 was `Structural` without that conversion. I know of no body with such an edge.

**F2. MINOR (sure, demonstrated). The concession at the edge's end is up to two ε, not one.**
- Where: `injective.rs:26822` ("its ends included, no deeper … than ε"), and the PR body.
- The fact concedes ε. `on_vertex` (`:17489`) then concedes another ε between the two edges' ends, and the two are never summed.
- Using the PR's own plane and cylinder fixture: carrier 0.95 ε outside the cylinder (`image_within` true) and the next edge's start 0.95 ε further out. The plane face's corner is 1.9 ε past the cylinder, and `departure` returns `Certified`. At 0.95 + 1.2 it splits.
- By inspection, the older arms stack `is_zero` and `on_vertex` the same way, so this is not a new class of hole. The new text denies it, and the filed row on the graph separator does not cover it.

**F3. MINOR (sure, demonstrated). Tier 3's choice of surface is pinned nowhere, though the PR body says "pinned on planes".**
- Where: `validate.rs:10001`. With `on = by.surface`, all 281 tests matched by `tier3_tests`, `validate::` and `rest_facts` pass.
- On two planes with projected images both choices give the same sum, so planes cannot tell them apart. It needs a row whose image distance differs from the carrier's.
- Also green there: dropping the `owed` guard (a missing curved row read as a projection) and dropping the `analytic` guard.

**F4. MINOR (sure for the rows run). Live code that no row I ran guards.**
- *Pair arm's use of `up_to_the_vertex`* (`:27292` on): with it dropped, all 753 `presentation_rows` and all four new body rows pass, two donuts included. Only the carrier arm's use is pinned.
- *`across_the_line`* (`:27282`): its direct rows were retargeted to `up_to_the_vertex`. With it dropped, the 753 and the donuts pass. I did not run main's other sweep bodies.
- Also green when dropped: `wraps`, `chart_regular`, `from = start.lo()` and the graph's reach in `y.1`.
- The doc of `the_columns_along_the_next_edge_hold…` (`:64619`) says it goes red if the columns before `V`'s are cut. It does not (`from = 0` is green).

**F5. MINOR (sure, inspection). Stale tracker text.**
- `two-faces-each-read-by-a-run…md:68-69` says the P0 row "closed" and that the new reading is "in `across_the_line`'s place". The row is open and `across_the_line` stays.
- `the-fold-back…md` also says that the reading was "replaced".
- `a-section-edge-between-a-plane-and-a-ring…md:42-45` says a body row "holds one refused pair at an ε below 1e-11". That row now asserts every pair embedded.

**F6. NOTE (sure).** `injective.rs:45228` says "Past half the band out the corner is not read". It is read at 0.999 ε and refused at 1.1 ε. The row tests only 0.4 and 1000.

**F7. NOTE (sure).** `Presented::row`'s doc (`:6151`) still says the carrier arm signs a row "only for a plane against a spline wall". This PR ended that.

### Claims

1. **Region: held.** Random cubic corners on a plane, a cylinder and a torus: near-zero and near-straight angles, near the cuts, cells a turn on. No missed face point in over 1,000 regions read.
2. **Fact.**
   - 2a, 2b, 2d and 2f held by inspection. The envelope keeps every term that bounds a distance. `hull_sup` is the widest over both operands.
   - 2c is demonstrated: summing a pass, dropping a term, swapping the pair and swapping the key each go red in `geom-brep`.
   - 2d's carrying through a graft, a turn and a mirror is demonstrated; an edge split I did not check.
   - 2e: only `Intersection` edges get it, twice over, since the others hold no `carrier_off`.
3. **Use: held.** Letting the fact cover a run goes red.
4. **Concession:** see F2.
5. **`unsigned_by_row`:** F1 gives a split to the floor at the corner. I did not measure a whole pair's budget.
6. **Oracle: no crossing certified.** Floor corner against a cylinder, sphere, torus or cone, near-node sections included, Y unpresented, the carrier arm alone. An earlier run flagged two cone cells; checked against the exact section, they were my fitted edge's error. Few crossing cells were presented (about 55), so this is weaker evidence than claim 1's.
7. **Lost bodies:** none seen, on a small set.
8. **Table.** 12 bodies on this head, all `Embedded` (splits):

| body | − | reversed − | ∪ | ∩ |
|---|---|---|---|---|
| drum, ball 0.2 | 637 | 167 | 315 | 518 |
| drum, ball 0.1 | 469 | 209 | 375 | 214 |
| cylinder, tilted rod | 367 | 545 | 886 | 151 |

   - Base refuses 11 of them at `Departure`. The twelfth, cylinder ∩ rod, hit my time limit there. So main does not free them by itself.
   - Counts differ from the table both ways: drum less the 0.2 ball is 637 against 274.
9. **Mutants.** 22 of the 34 single mutants went red in at least one row. The survivors are F3, F4 and the redundant `Intersection` guard. The `Declined::Here` conversion is caught only by the slow ring body, and `ux`×`ay` / `ax`×`uy` by nothing I ran.
10. **Text:** F2, F3, F5, F6, F7.

The new topo rows also pass at ε 1e-6 and 1.37e-12. No red was found that needed comparing with main.

### Ratings

- **Idiom and structure: 4.** `OffBy` makes a pass impossible to sum as a number; `in_columns` takes nine arguments.
- **Test quality: 4.** The random corner rows really go red (four mutants), but F3 and F4 are gaps.
- **Honesty of docs and comments: 3.** The limits are stated frankly, but F2 and F3 are claims the code contradicts.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7.

- **Most worth attention (Q1, likely):** a corner now has three readings of one region: the fold-back, `across_the_line` and `along_the_next_edge`. Only the fold-back is filed for merging. With F4, `across_the_line` may be removable.
- **Q7 (sure):** `first_order` (`:27282` on) tries second readings in four hand-listed combinations. A list of readings per face would say it once.
- **Q2 (likely):** `along_the_next_edge`'s doc is about as long as its code. The one sentence in it that is wrong (F1) reads as proved.
- **Q7 (likely):** `On::surface: bool` changes what `edges` means, and about 20 fixtures gained `surface: false`. An enum would fit.
- **Q4 (sure):** F7 is probably one of several. `unsigned_by_row`'s "it signs no side a row bounds" survives only through the paragraph above it.
- **Q5 (unsure):** the module header's "ε concessions" list has no entry for the fact.

### Not checked

- A real build of main, the donut and bar group (my runs timed out), and the "still refused" boxes.
- Slow suites, clippy, the gates, and the bodies at other ε.
- `image_off` against a row deliberately stored on a wrong copy (inspection only).
- `chart_proof_moved` by running, and splits as a cost comparison with main.
