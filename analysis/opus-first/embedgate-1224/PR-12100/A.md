

**Verdict: APPROVE-WITH-FIXES.** The new rule does what it says: with the two edges meeting exactly at the vertex, I found no hole left. But the same fold-back still certifies crossing faces, far deeper, when the next edge starts a rounding away from the vertex. That is already so with the rule off, and the PR does not make it worse. The PR's rewritten argument says it cannot happen. Two of the PR's rows also do not go red for what they claim.

Head `c2631d2a69`. "Rule off" is a run-time switch in the head build. I did not build the merge base; its fold-back differs only by this rule.

## Findings

**1. MAJOR (pre-existing, not a regression), sure, demonstrated. The first leg is not shown when no piece of `O` meets `R`.**
`injective.rs:24433-24509` (`walk_from_vertex`), used at `:25415`, argued at `:24928`.

- **Cause.** The walk returns `Holds` if no piece of `O` meets `R`, and `leaves_curve_as` turns that into `Leaves::Face`. `off_the_near_side` also passes, with nothing to read. `on_vertex` allows `O` to start up to ε from `E`'s vertex. The cell is widened to `E`'s vertex, so `R` often ends exactly at its column. If `O` starts just outside, a reflex corner with both edges leaving away from the cell is folded back. The whole cell is face, and all of it is dropped.
- **Pairs.** I took the PR's wall and plane at such a corner, with the crossing at least 1.5 ε clear of the vertex, the plane face's second edge and the cells' sides. 300 poses at each gap, ε = 1e-9:

| gap at the vertex | certified, crossing (both orders) | deepest |
|---|---|---|
| 0 | 0 | none |
| 1e-11 ε | 211 | 863 ε |
| 1e-9, 1e-6 and 1e-3 ε | 230 each | 863 ε |
| 0.03 ε | 225 | 863 ε |
| 0.3 ε | 85 | 863 ε |

- With the rule off, the same poses give the same counts. The next edges were 100 to 10,000 ε long, so this is not a short-edge defect.
- **Presentations.** With half the draws gapped by up to 1e-9 ε, 71 of 1,437 fold-backs leave out face, up to 2,327 ε deep. None of the 71 is a gapless draw.
- **Cause confirmed.** Refusing the fold-back when no piece of `O` meets `R` brings the pairs to 0 at every gap. That blunt test also barred 533 fold-backs in 8,000 draws gapped up to 0.3 ε, most of them sound.
- **Do real bodies have such gaps?** Likely. `on_vertex`'s doc says edges meet "within it, not exactly". `work/embed/a-corners-vertex-gap-past-its-rectangles-side-…` counts 24 of 160 gapped readings in a `sweep` union with the other edge's end outside `R` (straight edges, on a cylinder). I did not look for a whole body falsely embedded.
- The PR body's "the walk already reads it strictly on the face's side" and the doc at `:24928` are therefore false as written. This needs a fix here, or its own P0 row with both texts corrected.

**2. Related to 1, outside the diff: likely MAJOR. Presentation demonstrated, no pair asked.** `leaves_curve` reads circle arcs on a plane by the same walk. For a corner of two arcs, 4,000 draws per gap: 0 of 3,192 presentations are wrong with no gap. With a 1e-9 ε gap, 127 of 3,340 put face points on the wrong side of the shared arc, up to 2,869 ε deep. Every caller of `walk_from_vertex` deserves the same question.

**3. MINOR, sure, demonstrated. Two rows do not pin what they claim.** `fold_near_side_rows.rs:423` and `:445`.
- `a_next_edge_up_from_the_near_side_is_folded_back` stays green without "rises".
- `a_next_edge_that_levels_off_is_folded_back` stays green without "past the band".
- Counters show each mutant does bar that row's fold-back. The cell is still presented or certified, probably by the next-edge columns reading (`along_the_next_edge`). The rows assert only the outcome, never that the fold-back was taken.
- "Red without" in the PR body is therefore wrong at this head.

Mutants over the six new rows and `curved_fold_rows`:

| mutant | result |
|---|---|
| rule off | red, 2 rows |
| undecided piece passes | red, 2 rows |
| drop "rises" | green |
| drop "past the band" | green |
| forget pieces after the first | green |
| swap near and far side | green |
| `rising` not cumulative | green |
| pieces not reversed at `End::Finish` | green |
| `end.away()` dropped | green |
| metric replaced by 1 | green |

Dropping `end.away()` is a real hole: 8 of 376 fold-backs in my gapless draws. In the PR's crossing rows `O` always starts at the vertex, so `End::Finish` is never tested against a crossing.

**4. NOTE, sure, by inspection.** `injective.rs:20226`: "The vertex is in `R`, so the edge is no nearer to that side than there" holds for `E`'s vertex. A rising `O` starts at its own end, up to ε away, possibly past the near side. I found no hole from this beyond the conceded ε.

## Claims checked

- **Path argument.** Third edges, other loops and vertices are stopped by `beside.is_empty()` and `clear`; `E` coming back by `apart`; `O` coming back by `gone`. A clip past the vertex's column is covered, since every column is asked. Only the first leg fails (finding 1).
- **Rate at the vertex's own end.** Correct in the code. An unread or zero-holding rate ends "rising" for every later piece.
- **Metric.** Right for both columns. A degenerate or unbounded jet gives undecided, so no fold-back. A piece within the band is refused too, which is stricter than needed.
- **Correction to the brief.** `next.k` is always zero here: the fold-back needs `runs_through`, and no spline chart counts as periodic. `off_the_near_side`'s `vertex` argument only feeds it.
- **Own oracle.** Closed loops, random linear charts, next edges of 1 to 5 chords or one Bézier (chords 5 to 300 ε, the last sometimes longer), both sides, both ends, vertex inside, on or beside the cell. I had read the PR's rows before writing it. Gapless results:

| ε | rule | fold-backs | with a hole |
|---|---|---|---|
| 1e-9 | off | 1,193 | 35, up to 993 ε |
| 1e-9 | on | 1,154 | 0 |
| 1e-6 | on | 310 | 0 |
| 1.37e-12 | on | 310 | 0 |

- **Crossing pairs, gapless, both orders:**

| ε | rule off | this PR |
|---|---|---|
| 1e-9 | 9 of 2,000 | 0 |
| 1e-6 | 2 of 500 | 0 |
| 1.37e-12 | 2 of 500 | 0 |

- **Straight fold-back.** Sound in 352 taken, on a plane, gaps up to 0.3 ε. By inspection its side is read over the whole line and not over `R`, so finding 1 does not reach it.
- **What is lost.** The rule would bar 34 of 1,158 sound fold-backs in my draws (3%, against the PR's 2 of 1,132; the draws differ). At most 32 presentations were lost in 8,000, some of them the unsound ones.

## Ratings

- **Idiom and structure: 4.** One small function with one job, in the file's idiom.
- **Test quality: 2.** The crossing rows are good; the two rows guarding against over-refusal are inert, and most parts of the rule are unpinned.
- **Honesty of docs and comments: 3.** The watch rows and unmeasured items are disclosed, but two "Red if" claims and the first-leg claim are false.

## Style

- **Matters most, sure (Q3).** Rows that assert an outcome another reading also gives (finding 3). Other fold-back rows may have gone inert the same way; `curved_fold_rows` partly avoids it by matching the zero's shape.
- **Likely (Q1).** `injective.rs:20252` and `stands_clear` at `:23889` spell the same metric, `|Φ_x × Φ_y|` over a speed, each with its own doc argument.
- **Likely (Q1).** `NextAt::of` is read again here after `leaves_curve_as` and `curve_onward`, and the pieces are cut and ordered from the vertex a second time beside `walk_from_vertex`. The two walks can drift.
- **Sure (Q4).** `InjectiveRead::Column` documents a rate along the column axis; here it decides one on the other axis. `Corner`'s list of distances lacks the near side.
- **Unsure (Q7).** The tupled arguments (`(surface, o)`, `(column, above)`, `(r, jet)`) seem to be there for the argument-count lint and read awkwardly.
- **Unsure (Q2, Q8).** `graph_read`'s fold-back argument is longer than its code. Its one false premise sits mid-paragraph with nothing enforcing it.

Exercised: Q1 to Q4, Q7, Q8. Q5 only through finding 1. Q6: the untouched straight fold-back is justified.

## Not checked

- Any `sweep` body, and the PR's own counts (42 of 92, the 6,000-draw oracle, the `sweep` tables).
- The merge base as a separate build.
- The straight fold-back on a spline chart.
- Creased or degenerate nets by run; clippy; the full fast set.
- I saw two commit subjects by accident while dating a file, against the brief.

