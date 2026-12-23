# Review of PR 10137 at d476e6996 (the PR's head has since moved to 8532bfd5b; I did not read that)

**Verdict: APPROVE-WITH-FIXES.** I found no contact that the head decides wrongly where the base decided it rightly. Findings 1 to 4 should be settled before merge: the PR's text claims more than the code does, and one cost at `f64` is not disclosed.

Probe rows: branch (probe branch) at , never-merge, `crates/topo/src/census/review_10137.rs`. On the unmodified frozen head r4, r5 and r8 are red and the other six pass.

## Findings

**1. MINOR, fix before merge, demonstrated, sure. The point-in-loop walk of an all-straight loop still reads chords (claim 5).**
- `containment.rs:1813` sends such a loop to `point_in_vertex_polygon`, which calls `ray_walk::on_boundary` on bare vertices (`:729`). `LoopEdge::Chord`'s held line is thrown away there.
- So these are false: the body's "The census and the point-in-loop walk … now read it along the line the edge holds", and its "`on_boundary` has no edge: `chart_region` … is the only caller left".
- The PR creates a split. Row r5 at `Interval`, one face, one point, wide end second: `contfp` answers `OnEdge`, `point_in_loop_projected` escalates. At the base both read the chord.
- Limit: at `Sym<Interval>` both decide on this fixture (r5s, green), so I have not shown a leaf that it costs.

**2. MINOR, by inspection, sure. The records say that the readers are done, and they are not.**
- The PR deletes the README's *Not yet* "readers in `topo` still draw chords of their own", and `work/boxfinish/a-straight-edges-line-is-redrawn…md:36` now says "**The readers** are done".
- Still drawing a chord between an edge's two ends, in production: finding 1's walk; check 9's arm 5 (`validate.rs:11575` and `window`, `:11866`); `link.rs:3697`. No open row that I found names them as this.
- The new row's last paragraph ("Also not moved: `ruled_region.rs`'s `on_edge`…") is stale: a162d2c32 moved it.

**3. MINOR, demonstrated, sure. Claim 1 is false as worded: the miss leaves open crossings that the base decides rightly at `f64`.** The body does not disclose it.
- Rows r1, 6000 random pairs a cell, edges 1 mm to 1 m, angles log-uniform from the parallel zero to square. "T" is a vertex of one edge on the other's interior. Right / undecided / wrong, against the aim:

| case | base | head | lost | 90% of the lost lie under |
|---|---|---|---|---|
| ε 1e-9, 10 m out, T | 5962 / 38 / 0 | 5900 / 100 / 0 | 62 | 1.2e-6 rad |
| ε 1e-9, 100 m, T | 5835 / 163 / 2 | 5538 / 462 / 0 | 306 | 8.6e-6 |
| ε 1e-9, 900 m, T | 5499 / 454 / 47 | 4793 / 1206 / 1 | 723 | 5.8e-5 |
| ε 1e-12, 100 m, T | 3545 / 2162 / 293 | 1756 / 4233 / 11 | 1821 | 3.5e-3 |
| ε 1e-12, 100 m, 1.1Kε inside | 2691 / 1952 / 1357 | 1709 / 4198 / 93 | 982 | 5.4e-3 |

- It is a trade, and mostly a good one: at 1e-12 the head turns most of the base's wrong answers into escalations. At the default ε only very shallow angles pay.
- `pair_edge_edge` (`census.rs:6371`) asks every pair, so an escalation there refuses the body (read; I built no such body).
- Overlaps (r2) and points against an edge (r3): no wrong answer at either, and the head gains more than it loses. For example ε 1e-12, 900 m, 0.99ε off: 203 gained, 139 lost.

**4. MINOR, demonstrated, sure. The miss is charged where nothing owes it (claim 3).**
- `ee_lines_closest` (`census.rs:6921`) charges both edges' miss to all four pairs of ends. The line starts at `p0`, so by the table's own argument `p0` owes none, and `p1` owes only its own.
- With each end charged its own (probe `Own`), the ε 1e-9, 100 m T cell loses 89 and not 306, and the 900 m one 212 and not 723.
- That variant's wrong answers go back to about the base's (5 and 62). So the surplus is absorbing the vertices' own rounding, which the table says is not charged. Either state that as the reason, or charge each end its own.

**5. MINOR, demonstrated, sure. The two box rows pin less than they say (claim 10).** Row r8 on the walk row's own fixture:

| | wide vertex second | wide vertex first |
|---|---|---|
| `Interval`, held | on | **undecided** |
| `Interval`, chord | undecided | undecided |
| `Sym<Interval>`, held and chord | on | on |

- The line is anchored at the loop's first vertex, so at `Interval` a wide first vertex brings the box's width back.
- At the scalar that E6 says a leaf is replayed at, the chord decides too. The row therefore does not show the gain that the PR is for. Only the `kitchen_sink#v18` run does, and I did not repeat it.
- The ruled row has the same shape; I did not run it at `Sym`.

**6. MINOR, demonstrated, sure. `16u·(|a| + |b|)` is not the size of a moved vertex's rounding (claims 4 and 9).** It reads the final position, and the rounding is at the size of the terms that cancelled.
- r7: a 1 to 3 cm brick brought to the origin by one turn about a pivot 1, 10 or 100 m off. 50, 371 and 462 of 468 edges read their chord at `f64`.
- r6: carried 10 m out, turned and carried back: 443 of 468, the worst miss 70 times the bound.
- It is harmless, since the chord is the base's reading. But the fallback is not rare for turned bodies, and the row names vertices off their line, not this.
- Over a box: in `a_bar_tangent_to_a_pipe…_at_interval` all 692 logged fallbacks have an `off` enclosed as `[0, ~1e-14]` against bounds of about 5e-15 to 1.2e-14. There the enclosure's own rounding decides, not a box's width.
- Joins do make edges truly off their line: `tool_on_a_block_corner_tilted_at_its_arm` reads 5.02e-10, half a zero. Elsewhere in what I ran, no `f64` chord.

**7. MINOR, demonstrated, sure. `on_one_line`'s new contract sentence is false** (`one_line.rs:187`; the same claim at `HELD_TILT`, `certify.rs:5044`). A tilt θ moves a projection by `D·θ²/2` only for a point on the axis. A point `h` beside it moves by `h·θ`. r4: 1 mm edges 900 m out, 1 m apart, moved 2e4 times the charge. I see no wrong verdict in the census, because a definite line gap settles such a pair and at a zero gap `h·θ` is negligible. That is the argument to write.

**8. MINOR, by inspection, sure. A new site rounding charge against a ratified rule.** The geom-core README ("No site holds a rounding bound") says that at `f64` nothing reads or decides one. `line_through` decides its pick on one and hands it on to three more charges. The marker is there, but the gate's header says that `site-rounding-charges-owed-a-re-posing.md` lists every such file, and `certify.rs` is not in it.

**9. NOTE, demonstrated, sure. Mutants that survive:** the `HELD_TILT` cap removed (the only thing holding finding 7's contract), the rounding constant times 100, and `span_reach`'s share dropped.

**10. NOTE, by inspection, likely. `line_edge_hit` needs `t0 ≤ t1`** (`Line::param_within`), where the segment between two ends did not. On a reversed span it would read one end only. A certified edge's span runs forward, so I see no way to reach it, and nothing states the premise.

## The claims
1. False as worded: finding 3.
2. Holds, by reading. A `Positive` over a box bounds every member's miss, and either mixed case differs by at most that bound. I found no reader that decides something rounding-sized on the pick.
3. Nothing missing from the table. Overcharged: finding 4.
4. `miss/s` and `n/s` are right (derived again). "One `u` more" holds only on the axis (7). `16u` is not a moved vertex's rounding (6). README: 8.
5. False: findings 1 and 2.
6. Holds, by reading. Equal vertices give a tie, then the chord's poison, as at the base; `on_segment_margin` screens zero length before it asks for the distance.
7. Holds, by reading. `edge_geo` always filled both keys, so the old fault could not fire. One difference: an edge whose sides do not resolve was skipped and is now read, so the comment "as `line_edges` skips it" is not exact.
8. One point set for a forward span. Reversed: finding 10.
9. Not rare for turned bodies: finding 6.
10. Every mutant that the body names is red, on its named row. That no behaviour row can hold `span_reach`'s share: agreed, by reading.

`edge_line` (PR 10113): I read it and found nothing wrong.

## Style
- **(matters most)** Q1, sure: the census still has two readings of a stored straight edge, `edge_geo` and `on_its_line` (`census.rs:13807`). `line_passes` calls `edge_geo` (`:13867`) for keys and faces alone and drops the direction, now with a `choose` for each edge. That is the waste this PR removed from `shared_segments`.
- Q1, sure: "no held line, so the chord with a zero miss" is built twice, in `read_through` (`census.rs:2662`) and in `line_through`'s else arm. `containment` reaches into `census` for it; the home looks like `geom-brep`.
- Q4, sure, a class: prose that still says chord. `cell_region.rs:584` (this PR edited the line below it), `containment.rs:1416`, `census.rs:7390` ("`a`'s far end is the chord's norm").
- Q7, likely: `LoopEdge::Chord(Option<Line>)` is now named for what it mostly is not.
- Q2, likely: `line_through`'s doc is longer than its code, and "Nothing rests on that constant" sits beside a contract in another crate that rests on the cap.
- Q6, sure: the corpus counts in F60 and the row have no register that takes them again.

Exercised: Q1 to Q8.

## What I ran
- **Measured:** r1 to r8. 14 switchable mutants: the geom-brep ones on the certify row; the topo ones on `arc_interiors`, `segment_fuzz`, `containment`, `contain`, `ruled_region` and `ray_walk` (171 tests, green with no mutant). Picks logged over sweep's lib tests (complete), topo's `boolean`/`chord_join`/`splitting` (stopped at 100 s, log capped) and sweep's `all` (stopped at 420 s): both partial.
- **Read:** the brief's texts and code, though not every caller to its end.
- **Inferred:** that a lost pair refuses its body.
- **Not run:** the slow sets, `kitchen_sink#v18`, `f64` pairs with vertices off their line (they take the chord, the base's reading).

## Ratings
- Idiom and structure: 3. One good function, but two readings of a stored edge remain and one walk was missed.
- Test quality: 3. Every named mutant is red; the box rows do not separate the two readings at a leaf's scalar.
- Honesty of docs and comments: 3. The miss table and the unpinned share are candid; "only caller left" and "the readers are done" are false.
