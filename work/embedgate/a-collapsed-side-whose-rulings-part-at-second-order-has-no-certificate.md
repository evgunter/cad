---
id: a-collapsed-side-whose-rulings-part-at-second-order-has-no-certificate
kind: issue
title: A spline wall whose rulings leave its collapsed side in one direction has no certificate at the gate, where main builds it (the pinned joint at v-degree 1)
status: open
opened: 2026-12-21
priority: P1
refs: [a-pinned-sub-arc-joint-loft-is-refused-at-rest-on-the-gate, a-joint-pinned-in-one-slab-only-runs-past-seventeen-minutes-on-the-gate-after-mains-merge, a-first-order-zero-off-a-cells-middle-at-a-collapsed-side-ends-at-the-budget, 9654]
cost: M
---


**It blocks EMBEDGATE's landing on main.** Main builds this pin; the gate refuses it. That is a build → refused against main, so it waits on this row.

## Finding

`sweep::all pinned_corners_at_the_loft_door::a_joint_pinned_in_one_slab_only_refuses_at_degree_two_and_builds_at_one`
(`crates/sweep/tests/pinned_corners_at_the_loft_door.rs:188`) lofts a half disc at v-degree 1 (`:218`). On main (`d9a79b806e`) the loft builds in 0.24 s (dev, alone). Main asks no at-rest question in a loft's finish: `clearance::asked_at_stall` is the gate's alone. On the gate, the loft's finish asks that question, and the self-pair of the first slab's quarter wall `4v1` at its collapsed side `u = 1` (the semicircle's apex joint, pinned in that slab) cannot be certified at any depth.

**The wall.** Section 1 is section 0 turned about the line through the apex `(0, 1)` along `x`. The arc's tangent at the apex is along `x`, and the turn leaves it fixed. So the slab's ruled wall `S(u, v) = (1 − v)·A₀(u) + v·A₁(u)` has, at the side `u = 1`:
- `S_u = A₀′(1) = A₁′(1)`, one direction for every `v` (|S_u| ≈ 1.414 wherever sampled, never zero, so this is not `a-first-order-zero-off-a-cells-middle-at-a-collapsed-side-ends-at-the-budget`);
- `S_uv = A₁′(1) − A₀′(1) = 0`.

The rulings all leave the apex in one direction and part at second order: `S_v = A₁(u) − A₀(u)` vanishes as `t²` at the side, not `t`.

**Why the blow-up cannot certify it.** Both of PR 9654's certificates at a collapsed side (`crates/topo/src/injective.rs`) read the side to first order, `S_r = t·D_r`:
- `parted_at_collapse` needs the two cells' `D = S_t` on the two strict sides of one plane through the side's point. Here every `D` is one heading.
- `monotone_blown` needs `turn = det(P S_t, P S_tr)` one sign. Here `S_tr` holds zero at the side.

Before PR 9654 the pair refused `CollapsedChart` in 0.6 s. After it, the walk split the pair to depth 16 and refused at the work bound, 2^26 decisions, after 630 s (dev): `a-joint-pinned-in-one-slab-only-runs-past-seventeen-minutes-on-the-gate-after-mains-merge`. Since `embedgate/area-floor-bound`, two readings (`one_heading_at_collapse`, `unturned_at_collapse`) refuse it typed in 0.4 s, `RulingsWithinBand`. They decide, within the band, that the rulings part by less than ε across the face's run from the vertex: a linearisation that only refuses. The pin stays red, asserting the build main makes.

**A second pin of the same shape.** `pinned_corners_at_the_loft_door::a_full_turns_pinned_vertex_builds` (`:89`) lofts a circle turned about the tangent at its vertex. The quarter walls beside the pinned vertex leave it in one heading, for the same reason. On the gate it was already red before `embedgate/area-floor-bound`, refusing `Uncertified { a: 1v1, b: 2v1, arm: Departure }` at the shared vertex (1.0 s, dev). With the readings its first finding is the self pair's, `RulingsWithinBand { face: 3v1 }`. Both are refusals, so this is no build → refused within the gate. The second-order reading clears only the self pair. The two-face Departure may still stand behind it, so whether this pin then builds is not known.

**A third.** `pinned_corners_build::a_pinned_sub_arc_joint_builds_as_a_pinned_corner` (the half disc) was red on the gate refusing at the Departure arm. With the readings, its first finding is the self pair's, `RulingsWithinBand`. As for the full turn, the second-order reading clears only the self pair, and the Departure on its two-face pair may still stand. That Departure is `a-pinned-sub-arc-joint-loft-is-refused-at-rest-on-the-gate`'s finding on the merge of main.

## Next

Spec a second-order blow-up at a collapsed side. Where `S_tr` holds zero along the side's reach in a cell, read `S_r = t²·F` and certify on `F`: the plane parting reads `F`'s headings, and the monotone reading reads the determinant of `S_t` against `F_r`. Then the pinned joint's pin builds as on main (its only finding is the self pair's), and `one_heading_at_collapse` and `unturned_at_collapse` refuse only where the second order does not part either. The full turn and the sub-arc joint may then refuse at their two-face pairs' Departure, which this row does not cover.

## Spec: the blow-up read one order down

It is a new certificate, so it was weighed before code (Opus weighing, 2026-12-21; the Fable read follows). Reading 1 is built on this branch with the weighing's fixes. Readings 2 and 3 are drafted here with its changes, and wait for the second read.

### Coordinates and what is already conceded

`t` is the chart coordinate across the collapsed side, measured from it (on a high side `t = side − u`, so odd-order `t` partials flip sign and even ones do not), and `r` runs along the side. As in PR 9654's blow-up, the side's image is read as the one point `x`, so `S(0, r) = x` and `S_r(0, r) = 0`. That is the blow-up's order-zero reading, conceded where `singular_ends` decides the vertex's offset from `x` within the band (DESIGN `[topology.tiers]`: "Order zero is among the lower orders"). Nothing here adds to it.

Write `h(r) = S_t(0, r)` for the heading the chart leaves the side along, and `g(r) = S_tr(0, r)` for its turn along the side. The first order is what 9654 reads. This row's wall has `h` one direction and `g = 0`, to the rounding of the stored net. Both are only *zero to within the stored data*: the net's residue is about 1e-17. So no exact certificate exists at second order, since the residue's sign is undecidable at `f64` and either sign is possible. A wrong sign folds the chart in a ball of radius ~1e-17 about `x`. The second order therefore concedes a distance, as DESIGN's order two does ("The lower orders are zero on what is shared only to within the stored data. How far they could carry the piece across the separator is bounded as one distance and decided within ε"). Each reading below is a sign read off its enclosure, or a distance decided within ε beside what the cells share, which is `x`. No length gates a sign, and no rate is multiplied by a length.

**Where Taylor holds.** Both readings expand in `t` from the side. So they are asked only where the rectangle grown to the side ([`blown_jet`]'s growth) lies in the knot span next to the side along `t`, where `S_t` and `S_tr` are smooth. Along `r` the hulls may span knots: every expansion is along `t` at fixed `r`, and every average along `r` is of a piecewise-smooth function.

**The hulls.** The interval evaluation `NurbsSurface::ders` at the rectangle's intervals does not narrow enough to read: on an exact fixture it hulled `S_tt`'s first coordinate to `[−20, 19]`, and `h` to `[0.6, 1.67]`. So the second partials are read off the restricted second-order nets that SSI already builds (`cell_second_net`), through `geom_brep::ssi::enclose::rect_second_jet`, which is `NurbsBoxes::jet` at `JetOrder::Second`. It hulls every knot cell the rectangle meets and narrows with it. `h` is read there over a window of no width on the side line. Reading 2's `S_ttr` needs a third-order net, which is not built yet.

### 1. Two cells that do not meet: parted by a plane at order two (`parted_at_collapse_two`)

The separator is a plane through `x`, square to a unit `n`. `f = (S − x)·n` is a height in metres. Along each ray from the side at fixed `r`, `f(0) = 0` and `f_t(0) = h(r)·n`, and Taylor gives

`f(t) ≥ (h·n)·t + ½·m·t² ≥ −(h·n)²/(2m)`,

where `m` is the least of `S_tt·n` over the grown cell, positive where the bend is decided so. On `Y`, oriented so its side is positive, that is the least of `−S_tt·n`, `−hi(S_tt·n)`: the bend's least magnitude, as `depth_within`'s contract asks (`order_two.rs:30`). The most negative value, the largest magnitude, would shrink the depth and is unsound. That is DESIGN's **depth**, "(the largest first derivative on what is shared)² ÷ (2 × the least second derivative over the piece)", with `crate::order_two::depth_within`'s reading as it stands. The function is already in metres, so `metres_per_unit = 1`.

The readings, over cells `X` and `Y`:
- `n` is [`bisector`] across the two cells' middle `S_tt` headings, square to `X`'s middle `h`: the existing helper, which keeps the parting where the dihedral is small and `a − b` loses it to rounding. It is a choice the signs then decide; any `n` is sound.
- `h` is read on the side line itself: the interval jet at the side's `t` as a point, against the cell's reach along `r`, oriented along `t` (negated on a high side). `S_tt` is read over the grown rectangle, and is even in `t`'s sign.
- **Sign** `SELF_INTERSECTION_COLLAPSE_BEND`: `S_tt·n` over `X` grown to the side is decided positive, and over `Y` decided negative, off the enclosure. Dimension `m/[t]²`, read for its sign alone.
- **Distance** `SELF_INTERSECTION_COLLAPSE_DEPTH`: each cell's depth `max|h·n|²/(2·m)`, with `m` the least magnitude above and `h` hulled over the cell's reach on the side, in metres. It is decided within ε (`depth_within`, `Zero`) only where `h·n` holds zero at the side, `depth_within`'s premise, as `bends_onto_face` checks. Where `h·n` is decided on the bend's side, no depth is needed, since `f > 0` off the side. Where it is decided the other way, the cell is not read at this order. Each cell's depth is decided on its own and never summed with the other's. The argument is this spec's own, not DESIGN's (DESIGN's "not summed" is about the depth beside the shared vertex's own error): each cell is held to its own side of the plane, and its depth is how far it may stand past that side. So the two may interpenetrate by up to both depths, at most 2ε, and only in the slab between them. The depth joins the module's list of ε concessions (`injective.rs`, "The ε concessions").

**Why it certifies.** Off the side, `f > −d_X` over `X` and `f < d_Y` over `Y`. So the two cells meet only where both are within their depths of the plane: at the side, which is `x`, or in the conceded crossing. What is conceded is the depth, and only the depth. The crossing is also confined along the plane: over `X`, `f ≤ d_Y` forces `t ≤ (|h·n| + √((h·n)² + 2m·d_Y))/m`, so it lies within that `t` times `max|S_t|` of `x`. **That lateral reach is not within ε.** It is first order in `|h·n|/m`, about `√(8d/m)·|S_t|`, far past ε at `d ≈ ε`. DESIGN concedes depth, not lateral extent, so this is licensed. But reading 1 is asked wherever the first order fails at a cell, not only on walls whose order one is a residue. So at a shallow cell it can certify a real transversal crossing no deeper than ε but wide. On this row's wall the numbers are 1e-34 m and 1e-17 m, so there it does not bite. The depth is invariant under any reparametrisation of `t`, since `(h·n)²/m` carries `[t]` out. It scales with the body as a length.

On this row's wall, `h·n` encloses the 1e-17 residue, so the depth is ~1e-34 m. `S_tt` at the side is `(1 − v)·A₀″(1) + v·A₁″(1)`. Its part square to `h` sweeps monotonically through the turn between the two sections' curvature vectors. So two cells whose reaches along the side are apart have `S_tt` headings on two strict sides of a plane through `h`, once their hulls narrow.

### 2. One cell, or two that meet: monotone at order two (`monotone_blown_two`)

**Built** (ruling 2026-12-21, after the measurements): in `monotone_at_collapse` after `monotone_blown`, and in `certify_self`'s collapsed branch over the hull of a pair apart, after reading 1. Over the hull, the face is one-to-one on the hull grown to the side but within the fold's reach of `x`, so the two cells meet only there. `S_ttr` is read off a third-order restricted net, through the new door `geom_brep::ssi::enclose::rect_third_mixed` (`geom_core::spline::cell_third_net`, the quotient rule on the second-order quotient `M/W³`, `(M_x·W³ − M·(W³)_x)/W⁶`). It is general, not exact only at v-degree 1, and has a containment row of its own (`the_third_mixed_partials_hold_the_sampled_ones`).

**The licence** (the orchestrator's ruling, no `[ev]`). Reading 2 certifies only where `ρ = min(t₀, t_far)·M` is decided within ε, beside `x`, the collapsed side's point, which is what the cells share. That is DESIGN `[topology.tiers]` (`docs/DESIGN.md:1085-1086`) word for word: "a **distance**, decided within ε where the proof concedes it beside what the cells share", approved by Ev on PR 8533. The second weighing asked for a DESIGN sentence, because reading 2 has no side and no separator. That reads the sentence more narrowly than its text: the sentence names a distance beside what is shared, not a side. No rate is multiplied by a length the walk chose. `t₀` is a ratio of the reading's own operands, `α/β`, which carries one `[t]`, and `sup|S_t|` carries `m/[t]`. So `ρ` is in metres, invariant under any reparametrisation of `t` and of `r`, and scales with the body as a length.

**Each reading has a row only it certifies:**
- Reading 2: a planar lune, bends of one heading but turning in size, which no plane parts at either order (`a_planar_lune_at_its_collapsed_side_is_certified_by_its_turn_alone`).
- Reading 1: bends round three sides of a square, whose turn holds no one sign over the side, where reading 2 over the hull fails (`bends_turning_past_a_half_turn_are_parted_by_a_plane_and_by_no_turn`).
- The fold row runs on all four sides, low and high (`the_turn_one_order_down_concedes_only_a_fold_within_the_band`).

**Orientation (weighing, MUST).** The reading is not even in `t`'s sign. `α = det[PA, Pḡ]` is even, while `β` is odd. So on a high side (`u = 1`, this row's wall) `S_t` and `S_tr` are read along `t`, both negated from the chart's own, before `α` and `β` are formed. Otherwise `t₀` reads 0 where `σα` is negative, and a real fold is missed. The fold row is pinned on a low side and a high side.

"Order" here counts the power of `t` in `S_r`: `S_r = t·g + t²·F` is the blow-up's second order, the turn of the side's rulings. It is not DESIGN's order of contact three, which is not read.

Take 9654's proof, for `p = (t₁, r₁)` and `q = (t₂, r₂)` in the grown rectangle with `t₂ ≥ t₁` (swap the points if not), along `(t₁, r₁) → (t₂, r₁) → (t₂, r₂)`. That gives `S(p) − S(q) = Δt·A + Δr·S̄_r(t₂)`, with `A` in the hull of `S_t`. Now one order further: `S_r(t, r) = t·g(r) + t²·F(t, r)`, where `F = ∫₀¹(1 − τ)·S_ttr(τt, r) dτ` lies in ½·hull(`S_ttr`). So `S̄_r = t₂·(ḡ + t₂·F̄)`. Projected on a plane `(c, e)`:

`P(S(p) − S(q)) = [P A, P(ḡ + t₂F̄)]·(Δt, t₂Δr)`, with determinant `α + t₂·β`,

where `α = det[PA, Pḡ]` and `β = det[PA, PF̄]`, each enclosed over its hulls.

The readings:
- **Sign** `SELF_INTERSECTION_COLLAPSE_MONOTONE_TWO`: `β` is decided positive off its enclosure. As built, `e` is taken along `F`'s part square to `c`, so a decided `β` is positive, and `σ` is `1`. Dimension `m²/([t]³[r])`, read for its sign alone.
- **Distance** `SELF_INTERSECTION_COLLAPSE_FOLD`: the fold's reach `ρ = min(t₀, t_far)·M`, with `t₀ = max(0, −lo(σα))/lo(σβ)`, `t_far` the grown cell's far `t`, and `M` the upper bound of `|S_t|` over the grown cell, in metres, decided within ε (`decide(…, Margin::of(ρ))` reads `Zero`).

**Why it certifies.** For `t₂ > t₀` the determinant is one sign, so `S(p) = S(q)` forces `Δt = 0` and `Δr = 0`. Any other coincidence has both points at `t ≤ t₀`. Their images then lie within `t₀·max|D| ≤ ρ` of `x`, since `|S − x| = t·|D|` with `D` in the hull of `S_t`: a crossing beside `x`, conceded within ε. The license is DESIGN `[topology.tiers]`'s "a **distance**, decided within ε where the proof concedes it beside what the cells share" (`docs/DESIGN.md:1085-1086`, Ev on PR 8533). The fold joins the module's list of ε concessions beside the depth. `α` is the order-one turn, zero to within the stored data, and `β` is the order-two turn. `ρ` is in metres: `α/β` carries `[t]` and `M` carries `m/[t]`, so it is invariant under reparametrising `t` and `r` and scales as a length. `c` is `S_t`'s middle heading and `e` the part of `F`'s middle square to it, choices the sign decides.

On this row's wall, `β ≈ ½·|h|·|A₁″(1) − A₀″(1)|⊥ ≠ 0`, since `F` lies in ½·hull(`S_ttr`), and `|α|` encloses the residue, so `ρ` is ~1e-17 m.

### 3. Where the readings go; the refusal is removed

Reading 1 goes after the first-order reading fails, in `certify_self`'s collapsed branch after `parted_at_collapse`. Reading 2, when it is wired, goes in `monotone_at_collapse` after `monotone_blown`.

**`RulingsWithinBand` is removed** (ruling 2026-12-21, after both weighings), and with it `one_heading_at_collapse`, `unturned_at_collapse` and `rulings_one`. The early-refusal design fork converged, over two rounds and three designers, on this rule: a refusal before the budget must lose no certificate a deeper walk would make (`[ev]` PR 9735 carries the DESIGN sentence). The refusal's band test does not meet that rule, since it is a linearisation over the face's run. Today's DESIGN text ("Where neither resolves, the walk's budgets refuse it") already allows the removal.

A pair at a collapsed side that no reading certifies therefore splits until the walk's budget refuses it. The pinned joint is such a pair until order two certifies it: about ten minutes to the work bound, so its pin is in the slow set.

**No gate on a refusal now.** The spec's `S_tt⊥` heading gate is not built. It would turn a fast typed refusal into a work-bound run on a zero-bend wall, and it does not match reading 2, whose order-two operand is `S_ttr` against `h`, not `S_tt⊥`'s heading. A refusal may come back later, with order two, only in one form: the exact negation of its own certificate, read at the side points the cell holds, on point jets. Every descendant holding those points has hulls holding the point values, so "no depth certifies" is then a fact, not a linearisation. That is DESIGN's "An order is not enough where its derivative's enclosure holds zero at a point of what is shared. No smaller cell holding that point changes that", and `unled_at_collapse` already has this shape at order one. For reading 1 that negation is: at two side points, one in each cell's reach, the bends' parts square to `h` are not signed strictly opposite by their [`bisector`]. Drafted only.

A second-order analogue of `unled_at_collapse` (`S_tt` square to `h` holding zero at the cell's middle) is not added.

### Predicate audit rows (docs/predicate-dimension-audit.md)

| site | quantity | dimension | verdict |
|---|---|---|---|
| `self_intersection_collapse_bend` | `S_tt·n` over a cell grown to the side, `n` unit | m/[t]², sign alone | OK (a sign held against no band) |
| `self_intersection_collapse_depth` | `max\|S_t·n\|²/(2·min\|S_tt·n\|)` at the side | m | OK (DESIGN's depth through `order_two::depth_within`, decided within ε) |
| `self_intersection_collapse_monotone_two` | `det[P S_t, ½·P S_ttr]` over the grown cell, both along `t` | m²/([t]³[r]), sign alone | OK (a sign) |
| `self_intersection_collapse_fold` | `min(t₀, t_far)·sup\|S_t\|`, `t₀ = (−σα)⁺/(σβ)` | m | OK (a distance beside the shared point, decided within ε) |

### Rows to pin it (each kills a mutant)

- **The pinned joint builds:** the existing pin, green.
- **The order-two parting reads `S_tt`:** a blown net with `h` one heading and `S_tt⊥` turning certifies, and fails with the bend reading dropped.
- **The depth is decided:** a blown net whose heading `h` is tilted off the plane by a set angle, so that its depth `(h·n)²/(2m)` is past K·ε, does not certify (it splits or refuses). That kills the depth reading dropped.
- **The fold is decided:** a cell whose order-one turn `α` is opposite `β` and large enough that `ρ > K·ε` does not certify. That kills the fold reading dropped. The same cell with `α` of `β`'s sign certifies.
- **The span gate:** a cell grown across a simple `t` knot of a degree-2 wall, where `S` is C¹, is not read. The rule is "the knot span next to the side". The row goes red if the rule is relaxed to C¹ in `t` (no interior knot of multiplicity at least the degree), which is also sound, as the second weighing notes, and would only buy depth. Relaxing it is a change of rule and of this row together.
- **The door's containment:** `geom_brep::ssi::enclose::rect_second_jet` reads `NurbsBoxes::jet` at the second order bit for bit, and holds `ders`' jet at every sample (`the_second_jet_door_is_the_boxes_jet`), beside that jet's own containment rows.
- **No early refusal:** a wall whose rulings leave in one heading and do not bend splits at every depth (`a_wall_whose_rulings_leave_its_side_in_one_heading_splits_to_the_budget`).

### Tier 3's tie

DESIGN has tier 3 keep the side two faces or two edges lie of one another at a tied vertex, and the question reads that fact rather than deciding it again over a cell. The self pair here is one face against itself at its own chart singularity, the side its chart collapses to a vertex. Tier 3 keeps no fact of a face's own bends there: its tie facts are of two entities leaving one point (`tied_apart`, `tied_parted`). So the readings here decide nothing tier 3 decided, and read the face's bends afresh.

### Measured on the pinned joint (2026-12-21, after `RulingsWithinBand`'s removal)

The joint at v-degree 1 has two collapsed faces: `4v1` (high side, `u = 1`) and `5v1` (low side, `u = 0`, the moving slab's). Instrumented runs, dev, alone:
- **Reading 1 alone (the branch):** refuses `Budget { Decisions 2^26 }` on `5v1 × 5v1` at 611 s. Reading 1 certifies 121 pairs that do not meet, on `4v1`, at u-depths 2 to 7: 3 at 2, 2 at 3, 15 at 4, 28 at 5, 34 at 6, 39 at 7. The meeting pairs never certify: `monotone_at_collapse` fails more than 4,096 times, to depth (8, 7). The collapsed side's splits pass 1,024, the per-route cap `MAX_VERTEX_ALONE_SPLITS` of PR 9721, if 9721 charges this route.
- **Reading 1 and a prototype of reading 2 on meeting cells** (high side flipped; `S_ttr` read exactly because the wall is linear in `v`): the self pairs of both faces certify at u-depth 1 to 2 and v-depth 0 to 1, in twelve certifications. Reading 1 never fires, since the halves are certified before a pair apart at the vertex exists. The loft then refuses at a two-face pair, `Budget { Pairs 65,536 }` on `5v1 × 8v1`, at 241 s.
- **Reading 2 alone, on the hull of a pair apart too:** the same, at 239 s.

So reading 2 is what certifies this pin's self pairs, and shallowly, and reading 1 is not enough on its own. Even with both self pairs certified, the pin does not build on the gate. The two-face pair `5v1 × 8v1` spends the pair budget, and this row does not cover it.

### After it, by expectation

The pinned joint builds, as on main. Its only finding was the self pair's. The full turn and the sub-arc joint stop refusing at the self pair, and may refuse at their two-face Departure, which this row does not cover. The census records what they do.
