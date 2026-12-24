---
id: the-pinned-joints-two-face-pair-at-its-moving-slab-spends-the-pair-budget
kind: issue
title: The pinned joint at v-degree 1, its self pairs certified at order two, spends the pair budget on two-face pairs at the pinned apex, beside the pinned slab's collapsed sides
status: closed
opened: 2026-12-21
priority: P1
refs: [a-collapsed-side-whose-rulings-part-at-second-order-has-no-certificate, a-pinned-sub-arc-joint-loft-is-refused-at-rest-on-the-gate, a-pair-sharing-a-vertex-alone-routed-to-the-certificate-cannot-be-told-a-touch-away-from-it]
closed: 2026-12-22
---

**It blocks EMBEDGATE's landing on main.** Main builds this pin; the gate refuses it.

## Finding

`sweep::all pinned_corners_at_the_loft_door::a_joint_pinned_in_one_slab_only_refuses_at_degree_two_and_builds_at_one` (`crates/sweep/tests/pinned_corners_at_the_loft_door.rs:188`) lofts a half disc at v-degree 1. Its section 1 is section 0 turned about the apex tangent (`:197`). Main builds it, asking no at-rest question.

On `embedgate/second-order-collapse` (PR 9743), the order-two readings at a collapsed side certify the self pairs of both collapsed faces at depth 0 to 2: `4v1` (high side `u = 1`) and `5v1` (low side `u = 0`), the two quarter walls of the pinned slab. The loft then refuses `EmbeddingUncertified { Budget { Pairs { max_cell_pairs: 65536 } }, a: 5v1, b: 8v1 }` after 248.1 s (local, gate env, opt 1, `--profile ci`, at that branch's head). That is a two-face pair, which spends the whole cell-pair budget.

## Diagnosis (instrumented and prototype runs, local, opt 1; no code kept)

**Four pairs spend the budget, not one.** The query's pair budget is shared, and `5v1 × 8v1` is only the pair it stopped on. The splits last logged for each pair, all still growing at depth 41 to 44:

| Pair | Shares | Splits logged |
|---|---|---|
| `2v1 × 5v1` (bottom cap, first slab's quarter wall) | edge `3v1` | 20,480 |
| `2v1 × 4v1` (bottom cap, first slab's other quarter wall) | edge `2v1` | 20,480 |
| `5v1 × 8v1` (first slab's quarter wall, the second slab's above it) | edge `8v1`, the middle section's quarter arc | 12,288 |
| `4v1 × 7v1` (the mirror of `5v1 × 8v1`) | edge `7v1` | 8,192 |

In each, one face is a wall of the pinned slab (`4v1`, `5v1`) with its collapsed side at the apex, vertex `3v1`, and the shared edge is an arc ending there. The splits are all beside the apex, along the whole collapsed side, and their number doubles about every four levels.

**A reading is missing; no enclosure is too wide.** The plane of the shared arc parts the two faces exactly. Along the wall, with `t` from the apex and `b` the chart distance from the shared edge, its height off that plane is `c·t²·b`, `c` of one sign. `sign_on` reads a wall at its collapsed side to first order in `t` only:
- on a cell at the collapsed side and off the shared edge, `n·S_t`, which is zero there;
- on a cell at the corner of the two, `n·S_tr`, which is zero there too.

Every ruling leaves the apex along the shared arc's own tangent, so any separator holding the arc has both at zero. No smaller cell at the apex changes that. PR 9743 reads the next order for a wall against itself only.

**The next order signs them.** Measured with a throwaway prototype that skipped two of the checks a real reading would answer to: `read_apart`'s test that the two rates part at the band, and, for a cap, the check of the side against tier 3's turn. So these numbers show that the signs resolve and at what depth. They do not show that a certificate resting on them is sound. The prototype read `n·S_tt` on the first kind of cell and `n·S_ttr` on the second, through the doors PR 9743 added:
- on the half cells, `n·S_ttr` is in `±[0.756, 1.011]`, and the depth the zero first order concedes is about 1e-30 m;
- `5v1 × 8v1` and `4v1 × 7v1` certify within 5 splits, and `2v1 × 4v1` and `2v1 × 5v1` within 11, at depth 5 or less.

**The pin still does not build then.** With the prototype it refuses in about 13 s, where it spent about 250 s, at `Uncertified { 2v1 × 7v1, shared: Vertex 3v1, arm: Departure }`: the bottom cap and a wall of the second slab, which share the apex alone. The full turn and the sub-arc joint refuse in the same arm at their pinned vertex, on two plane caps `1v1 × 2v1`, with or without the prototype. The next section traces both.

## Trace of the pairs that share the apex alone (probe runs, local; no code kept)

**It is the same gap in another place: the contact has order two, and only order one is read.** One face's own plane parts each pair, touching the other face only at the apex. The other face has an edge that leaves the apex inside that plane and bends off it. Measured off that plane, per unit length for a sine and per unit parameter squared for a bend:

| Pair | Separator | Across the edge (order one) | Along the edge, first derivative | Along the edge, second derivative |
|---|---|---|---|---|
| `2v1 × 7v1`, pinned joint | cap `2v1`'s plane | sine −1.000 | 0 at the apex (sine −4.2e-6 to 0 over a 4e-6 cell) | −0.779 |
| `2v1 × 8v1`, its mirror | cap `2v1`'s plane | sine −1.000 | 0 at the apex | −0.779 |
| `1v1 × 2v1`, full turn | either cap's plane | sine −0.479 | within 1.4e-15 | −0.479 |
| `1v1 × 2v1`, sub-arc joint | either cap's plane | sine −0.389 | within 7.2e-16 | −0.389 |

In every row the face leaves the edge to the same side the edge bends to, so the whole cell is on one side. For the caps, only the arc the cell is presented by was measured. The other arc at the vertex was not.

**Why nothing reads it.**
- `sign_on` at a corner point asks both of its sides to leave the separator at order one. One does. The other's sine reaches zero at the vertex in every cell, so no smaller cell helps.
- `sign_on` reads a curve run on past the vertex only against a partner whose zero is on the shared cell, and only where the separator holds the whole curve. Here the separator meets the curve at the vertex alone.
- `tied_apart` finds the right tie for `2v1 × 7v1` (edges `7v1` and `2v1`) and still cannot part the pair, by its shape. It reads a pair under the plane of the tie's ray and parting, and asks each face's tied edge to lie on that plane. The parting is the difference of the two edges' bends, so both edges lie on that plane only where their bends are parallel. Here one arc bends in the cap's plane and the other in the turned section's. Neither of the wall's sides is found on the plane, down to cells about 1e-6 across. The cap's curve is found on it only in small cells, and is refused there as a curve run on along the next edge.
- The open row `a-tied-pair-at-a-named-vertex-with-several-ties-is-read-at-the-first` is not the cause here: the first tie found is the right one.

**The exits differ.** `2v1 × 7v1` splits to the depth floor (last cell at depth 79, `Depth { max_cell_depth: 40 }`). The two caps refuse at once: each is presented by a curve run on past the vertex, `stuck` calls both stuck there, and `first_order` refuses them before any separator but the carriers is tried.

## With both prototypes, all three pins build (local, 2026-12-22; no code kept)

**No other pair refuses on these three bodies.** A second throwaway prototype signs a face off a cap's plane at a vertex the two share alone: order one across the edge, order two along it, at both edges where the cap has two. With it and the first prototype on, each pin passes with every assertion it makes:

| Pin | Before | With both prototypes |
|---|---|---|
| `a_joint_pinned_in_one_slab_only_refuses_at_degree_two_and_builds_at_one` | refuses, about 250 s | passes, about 2 s |
| `a_full_turns_pinned_vertex_builds` | refuses | passes, 2.6 s |
| `a_pinned_sub_arc_joint_builds_as_a_pinned_corner` | refuses | passes, 4.3 s |

They pass at ε = 1e-6 and 1e-12 too.

**Measured with these checks skipped:** the test that the two rates part at the band, in both prototypes and, at the vertex, also where a face is signed at order one; and the check of a cap's side against tier 3's turn. So this shows that no further reading is missing for these pins. It is not evidence that the readings are sound.

**The second arc has to be read over the cell, not over its edge.** A cap's cell at the vertex holds parts of two arcs. A first run read the second arc over its whole edge, and the full turn still refused: that arc is a quarter turn, and its bend off the plane falls to zero at the far end. Read over the part a cell of that size can hold, it certifies at the first cells. `Curved::next` carries the whole edge's parameters today, so a real reading has to clip them.

**The other `pinned_corners` tests:** 29 were run with both prototypes on, all but the `half_disc_turned` rows.
- At the default ε all 29 pass. `an_elbow_reads_alike_from_every_spelling` was run alone, in 313 s, and takes 315 s without the prototypes.
- At 1e-6, 28 pass, and that elbow test was stopped by the run's time limit.
- At 1e-12, 26 pass, the elbow test was stopped the same way, and two fail. `a_tilted_circle_elbow_just_clear_of_its_tangent_builds_unless_its_wall_turns` and `a_circle_elbows_pinched_wall_is_embedded` fail there without the prototypes as well (`work/embedwalk/a-tilted-circle-elbows-cap-against-its-wall-refuses-departure-at-1e-12` names the first).

## The mixed derivative on the side line, and the ties kept (probe runs, 2026-12-22; no code kept)

**`n·S_tb` on the collapsed side is zero to rounding in all four pairs.** `n` is the shared arc's unit normal. The enclosure is over the side line, for the whole width of the wall, and `n·S_ttb` is over the half cell beside it. Both are signed along `t` from the apex and `b` from the shared edge.

| Pair | `n·S_tb` on the side line | `n·S_ttb` over the half cell |
|---|---|---|
| `2v1 × 4v1` | [−6.2e-16, 8.5e-16] | [0.756, 1.011] |
| `2v1 × 5v1` | −7.9e-17 | [0.756, 1.011] |
| `4v1 × 7v1` | [−1.6e-15, 1.4e-15] | [−1.011, −0.756] |
| `5v1 × 8v1` | 7.2e-17 | [−1.011, −0.756] |

It is not exactly zero, and on two of the pairs it has a sign. The same readings on the full turn and the sub-arc joint stay within 1.9e-15.

**Tier 3 keeps both ties at every pinned vertex, on both faces of each pair.** `T` is the direction the edges leave along.

| Pair, vertex | Tie along `+T` | Tie along `−T` |
|---|---|---|
| `2v1 × 7v1` and `2v1 × 8v1`, `3v1` (pinned joint) | `7v1`, `2v1` | `3v1`, `8v1` |
| `1v1 × 2v1`, `1v1` (full turn) | `1v1`, `8v1` | `11v1`, `4v1` |
| `1v1 × 2v1`, `3v1` (sub-arc) | `7v1`, `2v1` | `3v1`, `8v1` |
| `1v1 × 2v1`, `2v1` (sub-arc) | `8v1`, `1v1` | `2v1`, `9v1` |

For the caps, both ties join an edge of one cap to an edge of the other. `tie_between` returns only the first, so a reading of a run through the vertex, which needs both, cannot get them from it.

## A face that returns within the band past the vertex (2026-12-22)

The body: a profile with two rounded feet on the line `y = 0`, lofted to itself turned 0.4 rad about that line. The first foot's corner is pinned, so the two caps share it alone. The second foot, 3 m away, stands at a chosen height off the other cap's plane.

| Height of the second foot | The gate today | With both prototypes | With both, and the boundary-part distance off |
|---|---|---|---|
| 0.3 ε and 3 ε | `Sliver`, naming the second foot's edge | the same | `Uncertified`, at the walk's depth floor |
| 30 ε, 1000 ε, 1e6 ε, 0.2 m | `Uncertified` at the pinned vertex | builds | builds |

- **In the band it is refused twice over.** The distance of the boundary part (PR 8408) names it, and its refusal is held whatever the walk certifies. The walk alone refuses too: its cells at the second foot split to the depth floor, about 3 m from the vertex. The refusal it gives still names the vertex, as the only cell the two faces share.
- **Clear of the band, only the missing reading at the vertex stops it.**
- **Not covered:** an edge that itself leaves the shared vertex and comes back. A profile's segments are lines and arcs, and no arc tangent to the line comes back to it short of a full turn. That case needs a spline edge, and it is the one no distance asks about. The next section measures it.

Two tests: `a_second_foot_within_the_band_of_the_other_cap_is_a_sliver` passed before the reading was built, at the default ε, 1e-6 and 1e-12, in about 4 s, and `a_second_foot_clear_of_the_band_builds` was red until it was. Both are in the slow set.

## An edge that itself returns within the band (2026-12-22)

The edge is the quartic `z = x²(x − 3)²/10 + dip·x²/9` in the plane `y = 0`. It is tangent at the origin to a floor in `z = 0`, and stands `dip` over it at `x = 3`. The face on it rises along `y`, so it shares the origin alone with the floor. No distance asks about this edge. Two hand-written STEP files hold it:
- **the horn:** a slab under a roof. The floor's own edge runs along `x` under the quartic, so tier 3 keeps a tie at the origin;
- **the blade:** a blade over the middle of a floor. No floor edge leaves the origin along the quartic, so there is no tie.

| Body, dip | The gate today | With both prototypes |
|---|---|---|
| horn and blade, 0.3 ε and 3 ε | the walk is exhausted | the walk is exhausted |
| blade, 30 ε, 1000 ε, 0.2 m | the walk is exhausted | builds, in about 1 s |
| horn, 30 ε, 1000 ε, 0.2 m | the walk is exhausted | embedded, then refused by tier 3′ (below) |

This holds at the default ε, 1e-6 and 1e-12. "Exhausted" is `Uncertified` at the depth floor at the default ε and at 1e-12, and the pair budget at 1e-6.

- **No reading certifies the dip.** The first runs could not have shown this: over large cells the prototype's second derivative came back as [−∞, ∞], and it never signed one. Rerun with the jets of PR 9743 (`rect_second_jet`), the two tests below give the same answers at the three ε settings. With the prototypes the faces part beside the origin, and the cells near `x = 3` split until the walk stops. Nothing but the walk refuses these bodies, at a cost of 70 to 150 s each at 1e-6.
- **The blade is a valid body with no tie at its vertex.** The prototype asks for none and builds it. A reading that refuses wherever tier 3 keeps no tie would refuse the blade at every dip. DESIGN lists its contact among the body's tangencies: "an edge and a face at a vertex: the edge leaves along a ray in the face's tangent plane, inside its corner".
- **The clear horn meets a second refusal.** Tier 3′ refuses `UnrecordedContact { EdgeEdgeCross }` between the two tied edges, beside the vertex they share (at `x = 3.8e-6`, `1.3e-11` apart, at the default ε). `work/topo/census-reads-two-arcs-sharing-a-vertex-by-meets-stretches-not-their-largest-distance` holds that reading.

The test `an_edge_back_within_the_band_of_the_face_it_left_is_not_certified` (`crates/step-import/tests/an_edge_back_within_the_band_of_a_face_it_left.rs`) holds the horn's two dips in the band; it passed before the reading was built too (22 s, 333 s at 1e-6, 7 s at 1e-12). `a_blade_builds_where_its_edge_clears_the_floor_and_not_where_it_comes_back` holds the blade at the same dips, and builds it where its dip is clear, on the side tier 3 keeps of its edge.

## An edge that hugs the floor is certified by the prototypes (2026-12-22)

**This is a hole in the reading as prototyped, and in any that asks only the bend's sign and the conceded depth.** The body is the blade above, its edge the parabola of height `h` at `x = L`, with `(x − L)²/10` added past `L`. It bends one way throughout, so it has no return dip.

| Hug `L`, height `h` | The gate today | With both prototypes, tight jets |
|---|---|---|
| 8 mm, 1 m and 3 m; `h` = 0.0001 ε, 0.3 ε and 3 ε | refused at the pair budget, 32 to 75 s | **builds, in about 1 s** |

The gate was measured on all nine at the default ε, and on 3 m at 0.0001 ε and 0.3 ε at 1e-6 and 1e-12. The prototypes certify all nine at all three settings.

- **Why it certifies.** The first derivative at the vertex is zero exactly, so the conceded depth `γ²/(2m)` is zero for any positive bend `m`, however small. One cell then holds the whole hug and is certified. The faces do not cross. They stand within the band of each other for up to 3 m, and nothing reports it.
- **No other check sees it.** The edge meets what the faces share, so the boundary-part distance does not ask about it. The census passes it. The unbuilt distance for the rest of such an edge starts where the edge first leaves the band, which here is past the hug.
- **What refuses it today** is the walk's budget alone, and only because no reading certifies the vertex.
- **Where the edge is tied, tier 3 asks the size of the bend.** On the horn, `TiedVertexUnread` (`tied_vertex_parting`) refuses 1 m at 0.0001 ε and 0.3 ε, and 3 m at 0.0001 ε, 0.3 ε and 3 ε. The other four pass it, and the embedding question with the prototypes, and stop at the tier 3′ refusal named above. On the blade no edge is tied, and nothing asks.
- **A hug whose far end is still in the band** (the parabola alone, 4 m long) is refused by checks that do see it, with and without the prototypes: `BoundaryMeetsItself` at 0.3 ε, and `Sliver` at 3 ε (default ε only).

The test `an_edge_that_hugs_the_face_it_left_is_not_certified`, in the same file, holds the 3 m hug at 0.0001 ε and 0.3 ε on both bodies. It passed before the reading was built, at the three ε settings, in about 70 s.

## Built (2026-12-22, on PR 9753's ruling)

Three readings, in `crates/topo/src/injective.rs`:
- **The corner of a collapsed side and a shared edge, one chart order down** (`leaves_past_collapse`). The side and its sine come from `S_ttb`. The reach `ρ = t₀·sup|S_t|` is read off the size of `S_tb` on the side, whole and not along `n` alone, and decided within ε, beside the regular side's own offset. A cell off the shared edge is read on its rectangle grown to it (`grown_to_arc`).
- **A side tangent to the other face's own surface at a vertex the pair shares alone** (`tangent_at`, `bent`): order one across it, order two along it, DESIGN's depth within ε. It certifies only where the sine across parts the two past the band, and every tie tier 3 keeps for the tangent edge parts it from the other face's surface, past the band too (`held_to_facts`). The second arc of a cap is read over the rectangle's columns.
- **An edge tangent to a plane face inside its corner, with no tie, refuses** `EngineRefusal::TangencyUnread` at the vertex, naming the edge (`unread_tangency`).

**A first derivative at a vertex is read by its size, not by whether its enclosure holds zero.** At a point scalar it is a rounding such as `6e-17`, which has a sign. The depth bounds it whichever way it points. An edge is tangent, and owed a tie, where its sine at the pair's extent is not decided past the band.

**Tier 3's reading of an edge inside a face's corner is not built here.** It is not cheap beside `read_tie`: it needs a finding of its own (`TiedVertexUnread` names two edges), a reading of a ray inside a corner that holds at a collapsed apex, where the face has no normal of its chart's, and the coincidence rule for an edge lying in another face. It would also add refusals to every body's tier 3. So the blade is refused at its vertex until `tier-3-reads-no-edge-tangent-to-a-face-inside-its-corner-at-a-vertex` lands. Where the other face is not a plane, such a pair still splits until the walk stops.

| Body | Before | Now |
|---|---|---|
| the pinned joint | refused after about 250 s | builds, 0.7 s |
| the full turn, the sub-arc joint | refused | build, 1.3 s and 2.3 s |
| two feet, the second clear of the band | refused | builds |
| two feet, the second in the band | `Sliver` | `Sliver` |
| the blade, at any height, and the blade hugging the floor | the walk is exhausted | `TangencyUnread`, under 0.3 s |
| the horn, its edge back in the band | the walk is exhausted | the walk is exhausted |
| the horn hugging the floor for 3 m | `TiedVertexUnread` | `TiedVertexUnread` |

## Spec as it was put to the designers

This is the record of the question. What was built is PR 9753's answer, in "Built" above: reading A was not needed, B concedes a reach and not a depth, and C is held to tier 3's ties.

### The principle

DESIGN `[topology.tiers]`, "A side, and the order it is read at": "The side is read at the order of contact", and "Orders one and two are read". `sign_on` reads one face's side of a separator at order one only. PR 9743 added order two for a face against itself. This adds it to `sign_on`, so the carrier arm and the planes both have it.

It is asked only where order one cannot answer: where the first derivative's enclosure holds zero at a point of what is shared. A first derivative decided onto the wrong side is not read at order two.

Let `ψ = n·(p − q)` with `n` unit, a height in metres, and `g = ψ∘Φ` over the cell.

### The three readings

`t` is the parameter from the collapsed side, or along the tangent edge from the vertex. `b` is the distance across, from the shared or tangent edge. `m` is the least magnitude of the order-two derivative over the cell, its sign decided off the enclosure. `γ` is the largest magnitude of the first derivative on what is shared.

**A. A collapsed side alone** (a cell of `5v1` at the apex, off the shared arc). `g` is zero on the side. Along each line across it, with `γ` from `n·S_t` on the side and `m` from `n·S_tt`, `g ≥ −γt + m·t²/2 ≥ −γ²/(2m)`. That is DESIGN's depth as written.

**B. The corner of a collapsed side and a shared edge** (a cell of `5v1` holding both). `γ` is from `n·S_tb` on the side and `m` from `n·S_ttb` over the cell. `g` is zero on both sides, so
`g(t, b) = ∫₀ᵇ∫₀ᵗ g_tb ≥ b·(−γt + m·t²/2) ≥ −b·γ²/(2m)`.
The conceded depth is `B·γ²/(2m)`, `B` the cell's reach in `b`.

**C. An edge tangent to the separator at a shared vertex** (`7v1` off the cap's plane; one cap off the other's). The face leaves the edge at order one, `g_b > 0` over the cell. Along the edge, `γ` is from the first derivative at the vertex and `m` from the second over the edge's piece. Then `g(t, b) ≥ g(t, 0) ≥ −γ²/(2m)`: DESIGN's depth again, read along the edge. Both signs must be the same. Where the vertex is inside the presented curve, both edges at it are read, each on its own image and over the part the cell can hold, not the whole edge.

In each, off what is shared and outside the conceded depth, `g` has one strict sign. Each depth is decided within ε on its own through `order_two::depth_within`.

C does not use the tie. It proves a side outright, so it needs no fact of tier 3's.

### Question 1: is B's depth DESIGN's depth?

DESIGN: "(the largest first derivative on what is shared)² ÷ (2 × the least second derivative over the piece)".

Read with one supremum and one infimum over the whole cell, the formula never resolves for B. Along the line at `b` the second derivative is at least `b·m`, which is zero at `b = 0`, so the quotient is unbounded in every cell.

**Argument that the text already covers it.** The passage defines the reading along a path: "Follow that function along the piece, leaving what is shared." Take the path at fixed `b`, across the collapsed side:
- it starts at the apex, which is shared;
- its first derivative there is `∫₀ᵇ g_tb`, at most `b·γ`;
- its second derivative is at least `b·m`;
- so its depth is `(bγ)² ÷ (2·bm) = b·γ²/(2m)`.

This is DESIGN's quotient on each path, and B's bound is its largest value over the cell's paths. The depth bounds how far any point stands past the separator. Each point is on one path, so the largest of the paths' depths bounds them all.

**What the argument needs, and what could defeat it:**
- `g(t, 0) = 0`: the shared edge lies on the plane. It does so only to the edge's residual, which DESIGN concedes beside the depth and does not sum with it.
- `g(0, b) = 0`: the collapsed side is one stored point.
- `B` is a length of the cell, and it multiplies the quotient. DESIGN says "No length gates that proof" and "No rate in it is multiplied by a length". `γ²/m` is in metres per unit of `b`, so `B` converts it to metres; the product does not change if `t` or `b` is reparametrised. And `B` works against the certificate: a larger cell concedes more. The rule was made against a length that lets a weak rate pass. I read this as outside it, but it is a reading.

**Options.**
1. Build B on the per-path reading, with no change to DESIGN.
2. Ask Ev for one sentence saying that the depth is taken along each path, and the cell's is the largest.
3. Do not build B. Then a cell holding both the collapsed side and the shared edge never certifies, at any depth, and the pin stays refused.

I recommend 2. The mathematics is the same as in 1, but the literal formula gives a different answer here, and the next reader should not have to rebuild this argument.

### Question 2: what replaces "the rates part at the band"?

On the gate, `read_apart` asks more than opposite signs. Where neither face is clear of the separator, `parts` wants the sum of the two sines, times the pair's run, past the band. At order two a face has no such sine: it is zero at the contact.

**Nothing should replace it. Ev has already ruled that test out:**
- PR 8452: a certified pair "is proved to meet only on what the cells share. No length gates that proof".
- PR 8533: "No rate in it is multiplied by a length", and beside a tangent contact the certificate reads a sign and a depth.
- PR 8537 (open, not on the gate) removes `parts` from `read_apart`, leaving the two signs. PR 8634, stacked on it, does the same to the tied vertex and the second-order arm.

**Why that is sound.** Two claims were mixed in the test:
- *The cells meet only on what they share.* The two strict signs and the two depths prove this without any rate.
- *The faces are not a sliver.* This is about the faces, not the cell. DESIGN gives it to the distances between faces that meet. The first of these, each boundary part that does not meet what is shared, is on the gate (PR 8408, `EngineRefusal::Sliver`).

**What is still open.** DESIGN's second distance, the rest of an edge that does meet what is shared, is not built (`work/embed/the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band`, dispatched). These pairs have such edges: two arcs leaving the apex along one ray. Until it lands:
- if both arcs stay in the band all the way, the far vertex is in the band too, and PR 8408's distance should refuse it;
- if an edge clears the band and later comes back into it without touching, nothing asks about it. The order-two reading would certify that body. Today such a pair refuses only because the reading is missing.

PR 8537 holds its merge on this same gap.

**Options.**
1. Order two asks signs and depths only. Order one keeps `parts` until PR 8537 lands. The gap above is stated in the code and in a row.
2. The same, but landing only after the second distance does.
3. An interim test: the bend as a sagitta at the pair's run, past the band, as `curves_off` does today for an edge's end. This is the length PR 8533 removed, and PR 8634 would have to take it out again.

I recommend 1. It matches the ruling, and PR 9743's readings already certify at order two with no such test. If the designers find the returning edge reachable on a body the gate builds, 2 is the fallback.

### Scope

- **In:** the four pairs beside the collapsed sides (A and B), and `2v1 × 7v1`, `2v1 × 8v1` and the caps `1v1 × 2v1` (C).
- **Changes outside `sign_on`:** C has to be tried before `first_order` refuses two stuck faces. The carrier arm already runs first, so C belongs there. A certificate there across a crease is still held to tier 3's turn.
- **Out:** order three; `tied_apart` for edges that bend in different planes, where neither face's own plane parts the pair; any change to `parts` at order one.
- **Where no depth certifies:** the readings are taken first at the contact's own point. If the bend is not one sign there, or its depth is past ε, no smaller cell helps, and the pair refuses at once naming the contact (PR 8533, decision 5).

### Rows it owes

- The three pins build, as they do under the prototypes.
- Each reading on a low and on a high collapsed side. `S_ttb` keeps its sign when `t` is reversed, and `S_tb` does not.
- For A and B, a wall that crosses the shared arc's plane beside the apex. For C, an edge that bends to one side while its face leaves to the other. All refuse.
- For B, a depth just under and just over ε, moved by the cell's reach in `b`, so that a reading that drops `B` goes red.
- For C on a cap, two arcs at the vertex that bend to opposite sides. It refuses. And a second arc of a quarter turn, which goes red if the arc is read over its whole edge.
- A body whose tied edges stay within the band to their far ends. It refuses `Sliver`.
- The census before and after: nothing moves from built to refused.
