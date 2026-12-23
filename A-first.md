Designer report: smooth corners at a shared vertex

## Recommendation (likely)

**Read each smooth corner in two pieces, cut at the vertex by a ray into the face, and part each of the four piece pairs by a plane through the vertex at first order.** No second-order reading, no new separator kind, no tier 3 fact, and nothing new conceded.

The reason: these faces leave `V` along different directions, so by the ratified text they part at first order (DESIGN `[topology.tiers]` item 3, "First order settles it wherever they leave along different directions", Ev's wording round on PR 9070). The bends `a`, `b` have no bearing on whether the faces meet: the row's own argument ("a common point must lie on the common line…") holds for every `a` and `b`. A reading that needs them reads something the truth does not depend on.

## Premise check

The row says no first-order separator exists because "each corner is straight, so the plane must hold both `f` and `g`". That is true only of a corner read whole.
- A plane through `V` can part two sets of directions only if each is convex and under a straight angle. A half plane is not. That is a limit of the means (one plane per whole corner), not of first order.
- The two faces' direction sets are `{cosφ·f + sinφ·x̂, φ∈[0,π]}` and `{cosψ·g − sinψ·x̂}`. They share no ray unless `f = ±g`. So the pair has no tangency of the body, and tier 3 rightly keeps nothing.
- Cut `F` along a ray into it (say `x̂`) and `G` along `−x̂`. Each half is a convex corner. For arms `σ, τ = ±1` a plane needs `n·σf > 0`, `n·x̂ > 0`, `n·τg < 0`. `f, g, x̂` are a basis, so such an `n` always exists.

**What the issue is evidence of.** The code already knows this for line edges: `present_plane` cuts every two-line corner that is "convex, straight to a rounding, reflex, or straight with no edge shared" into `Presentation::Pair` by a ray `m`, and `wedges_apart`'s doc says "a plane's straight corner is never one cone: it is two pieces". Corners with a curved edge never got the cut:
- two conic arcs at a straight angle become one run through the vertex (`alone_run`), which `stuck` types stuck at a vertex shared alone;
- `present_curves_corner` refuses a reflex corner of two curves as `Structural` ("a plane through `V` signs no sector past a straight angle at first order").
So the missing concept is: *a face's corner at a vertex is a sector, and a reader that needs convex pieces cuts it, whatever kinds its edges are.* The cut belongs to the face's presentation, not to the pair, the separator list or tier 3.

## The design as a final state

1. **Rule.** At a vertex a pair shares alone, a face whose corner is not decided under a straight angle (smooth through the vertex, straight, or reflex) is presented as pieces, each a convex corner: one rim arm and a ray into the face. A piece may be a superset of the face's part of the cell (axes leaned back off the rim's tangent, as `present_quadrant` already leans them), so a rim bending outward is held.
2. **Parting.** Each piece pair is parted by the existing wedge plane (`wedges_apart`), each sign read off its enclosure over the piece, held against no band. Leading term: slope × distance from `V` (row 1 of PR 9909's table). Any pair not parted leaves the face pair uncertified.
3. **Home.** The corner presentation in `injective.rs`, one cut for line and curve corners alike. Today's means would be the plane face's; the rule is stated for any surface, since it only uses the tangent directions at `V`.
4. **What stays.** The run through the vertex stays for the body's tangency, where the partner leaves along the rim's own ray and tier 3 holds a tie (the conic test `a_straight_angle_of_two_conics_at_a_vertex_alone_parts_a_corner_off_it` is that case). I did not weigh whether `alone_run` has any use left where no tie exists; the implementer should ask what breaks without it.

**Why no crossing pair passes.** A certificate says: every point of each `F` piece but its origin has `n·(p − V) > 0`, and every point of each `G` piece but its origin has `n·(p − V) < 0`, for that pair's `n`. The pieces cover both faces' parts of the cell, so a common point off the origins would need both signs under one `n`. The signs are derivative enclosures over the whole piece, so no parabola model is assumed.

## What it concedes at the vertex

Only what every corner at a shared vertex already concedes: order zero. Each piece's origin (its rim's own point at the vertex) lies on the separator through `V` only as well as the stored data does.

**The text must say this is a distance from the rim's end to the vertex, decided within ε once (tier 3's end pin, with the vertex's offset off the plane), and not the separator's value at the origin.** Measured: for pose 1's same-arm pairs the best plane has `n·x̂ = 0.064`. If `G` is moved by `h` along `x`, the origin stands only `0.064·h` across that plane. A reading that decides the implicit's value zero would pass `h` up to about 15 ε. `cornered` reads exactly that value for a curve corner (`psi.value(p.corner(s, t))` zero at the band); the two-line corner's composed read (`corner_on_its_anchor`) sums the recorded pins instead and is the right model. Likely; I read the code, I did not run it.

No sign of `h` is read. The proof uses the four derivative signs (decided) and that one distance (decided).

## Tested by hand and script

Second-order model of each pose, pieces leaned back by 0.05, max-min-cosine normal, signs sampled over a 2 cm cell:

| | same-arm pairs: least cosine | opposite-arm pairs | all four parted |
|---|---|---|---|
| pose 1 (7.77°) | 0.064 | 0.69 | yes |
| pose 2 (36.87°) | 0.29 | 0.67 | yes |
| pose 3 (90°) | 0.56 | 0.56 | yes |
| pose 4 (26.57°) | 0.21 | 0.68 | yes |

- **`G` on the same ray of the common line** (a real crossing at `V`): no pair is parted.
- **`G` moved `+x` by `h`, vertex still listed:** the derivative signs are unchanged, so the signs alone cannot see `h`. Only the order-zero distance does. `h > ε` refuses there, or earlier at tier 3's end pin if the vertex is stored at `F`'s end. `h ≤ ε` certifies, conceding that distance.
- **Angle → 0:** the same-arm least cosine falls as `sin(θ/2)` (0.0048 at 0.01 rad). At zero no plane parts the same-arm pieces: refused. No angle threshold is introduced; a sign is decided off its enclosure or the pair refuses, naming the vertex.
- **Bend grows:** at bend 1000/m in a 2 cm cell two pairs are not signed, so the cell splits; smaller cells part. A second stretch of the common line is another part of the face, read in cells that do not hold `V`.

## Limits I could not close

1. **Thin angles rest on the three distances, not on this proof.** At tiny θ with exact data the signs decide, and the pair is certified although the faces run within the band of each other far from `V`. That is PR 9952's thin wedge ("no limit on length"), and what refuses a lobe thinner than the band is the rim's *rest*. Main's README marks the rest "Not yet". If it is also unbuilt on the gate, a thin overlapping lobe (pose 1's `s < 0` arm near zero angle) would pass. Sure of the dependency; unsure of the gate's state.
2. **Where a conceded meeting can lie.** With each rim's end within ε of `V` and `V` within ε of both planes, the planes' true common line can pass up to ε/sin θ from `V`, and the faces can meet there over a length of order ε. This is already true of every pair sharing a vertex alone, two-line corners included. The text concedes "the crossing of the separator within ε", not "a meeting within ε of the vertex". Ev may want that said plainly; I would not bound it by an angle.

## Alternatives, and why each loses

- **A curved separator at second order** (a quadric through `V` tangent to `x = 0` with `q(f) < a/2`, `q(g) > b/2`). It exists for every pose. It loses: it decides on bends the truth ignores; its coefficients grow as 1/sin²θ; it has nothing to read where both rims are lines, which today already pass in pieces; and it needs a depth concession where none is owed.
- **Read the planes' common line** (each face holds one ray of it from `V`, opposite rays). Sound and the most direct for two planes. It loses as the general form: only two planes have that line, it reads a face against the other's surface run on, and the four planes carry the same information (they exist exactly when the rays are opposite).
- **A tier 3 fact at the vertex.** Loses: tier 3 keeps a side only where two cells leave along one direction. Here first order settles it, and a kept fact would be a second copy.
- **Keep refusing.** Loses: ordinary booleans make these (a rod through a plate's rim), ten pairs in five gate tests, and the refusal is of a reading the question in effect already has.

## Ratified text I would change

`crates/topo/README.md`, "The embedding question" (main). Provenance not checked: the checkout is shallow, so `git log -S` reads nothing.
- "A side is read at the order of contact": add the principle, with the cut as today's means. Draft: *"Pieces that leave what they share along different directions part at first order. A plane through it shows that where each piece's directions lie under a straight angle; a corner that fills a straight angle or more is read in pieces, cut by a ray into the face (today's means: a plane face's corner)."*
- "Whose tangency — the proof's": "the proof reads the cell another way, as one curve through the vertex" names one means as the only other way. Say instead that the proof reads it another way, and name both: in pieces at a vertex shared alone, as one curve through the vertex where an edge there is shared or tied.
- The concession sentence above ("a distance from the rim's end to the vertex, not the separator's value there") belongs beside "The error of the shared vertex or edge itself is held within ε separately."
DESIGN needs no change.

## For the orchestrator

- **Errors in the brief or row.** "Why each separator fails → A plane through `V`" should say "of a corner read whole". The row says the common line is square to both rims; the design does not need that (any rim not tangent to the line works), and the row should not suggest it is required.
- **Assumed.** That the six pairs in pose 1 and the plane–cylinder pairs behave as the four tabulated poses; that tier 3's check 2 pins every curved edge's end to its vertex within ε.
- **Not checked.** No test was run; the code claims are from doc comments and bodies of `present_plane`, `present_curves_corner`, `alone_run`, `stuck`, `wedges_apart`, `cornered`, `corner_on_its_anchor`. The reflex-curve-corner refusal is read from `present_curves_corner`'s doc only.
- **Tree state.** This branch's `crates/topo/README.md` and `origin/embedgate/gate`'s have no "The embedding question" section (the clause is still in their DESIGN); I took the section from `origin/main` and the long form from this branch's DESIGN.
- **Off the question.** (a) The reflex corner of two curves at a vertex alone is the same defect and the same fix; it deserves a row if none exists. (b) `cornered`'s value-only reading of a corner's order zero under a steep plane (above) is a defect whatever is decided here; it belongs in `work/embedcorner/`.
- **Independence.** I read none of the excluded material. PR 9909's and 9952's bodies name `analysis/design-fork/*` branches; I did not open them.
- Scratch script: `/tmp/claude-0/s/960718485293/scratchpad/poses.py`.
