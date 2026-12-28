---
id: a-collapsed-side-whose-rulings-part-at-second-order-has-no-certificate
kind: issue
title: A spline wall whose rulings leave its collapsed side in one direction has no certificate at the gate, where main builds it (the pinned joint at v-degree 1)
status: closed
opened: 2026-12-21
priority: P1
refs: [the-pinned-joints-two-face-pair-at-its-moving-slab-spends-the-pair-budget, a-pinned-sub-arc-joint-loft-is-refused-at-rest-on-the-gate, a-joint-pinned-in-one-slab-only-runs-past-seventeen-minutes-on-the-gate-after-mains-merge, a-first-order-zero-off-a-cells-middle-at-a-collapsed-side-ends-at-the-budget, 9654]
cost: M
closed: 2026-12-23
---


**What this row owns, and where it stands.** A spline face's self pair at a collapsed side whose rulings leave it in one heading had no certificate on the gate. PR 9743 (`embedgate/second-order-collapse`) builds one, two readings one order down, and the row closes with that merge. The pinned joint's pin, which found it, stayed red after that merge for its two-face pairs, which `the-pinned-joints-two-face-pair-at-its-moving-slab-spends-the-pair-budget` reads; with both the pin builds.

## Finding

`sweep::all pinned_corners_at_the_loft_door::a_joint_pinned_in_one_slab_only_refuses_at_degree_two_and_builds_at_one` (`crates/sweep/tests/pinned_corners_at_the_loft_door.rs:188`) lofts a half disc at v-degree 1 (`:218`). Main (`d9a79b806e`) builds it in 0.24 s (dev, alone), and asks no at-rest question in a loft's finish: `clearance::asked_at_stall` is the gate's alone.

**The wall.** Section 1 is section 0 turned about the line through the apex `(0, 1)` along `x`. The arc's tangent at the apex is along `x`, and the turn leaves it fixed. So the slab's ruled wall `S(u, v) = (1 − v)·A₀(u) + v·A₁(u)` has, at the side `u = 1`:
- `S_u = A₀′(1) = A₁′(1)`, one direction for every `v`, never zero;
- `S_uv = A₁′(1) − A₀′(1) = 0`, to the stored net's rounding (about 1e-17).

The rulings leave the apex in one direction and part at second order: `S_v` vanishes as `t²` at the side, not `t`.

**Why the first order cannot certify it.** PR 9654's certificates at a collapsed side (`crates/topo/src/injective.rs`) read `S_r = t·D_r`:
- `parted_at_collapse` needs the two cells' `D = S_t` on the two strict sides of one plane through the side's point, and every `D` here is one heading;
- `monotone_blown` needs `det(P S_t, P S_tr)` one sign, and `S_tr` holds zero at the side.

Without more, the walk splits the pair to the work bound, 2^26 decisions, in about ten minutes (`a-joint-pinned-in-one-slab-only-runs-past-seventeen-minutes-on-the-gate-after-mains-merge`).

## Fix: the blow-up read one order down

Two readings, weighed twice before code (Opus, Fable; the second weighing is on `analysis/second-order-spec-weighing`), with the orchestrator's rulings.

### Coordinates and what is already conceded

`t` is the chart coordinate across the collapsed side, measured from it. On a high side `t = side − u`, so odd-order `t` partials flip sign and even ones do not. `r` runs along the side. As in PR 9654's blow-up, the side's image is read as the one point `x`, so `S(0, r) = x` and `S_r(0, r) = 0`. That is the blow-up's order-zero reading, and nothing here adds to it.

Write `h(r) = S_t(0, r)` for the heading the chart leaves the side along, and `g(r) = S_tr(0, r)` for its turn along the side. On this row's wall `g` is zero only to within the stored data. Its sign is undecidable at `f64`, and either sign is possible; the wrong one folds the chart in a ball of radius ~1e-17 about `x`. So no exact certificate exists one order down. Each reading concedes a distance decided within ε beside what the cells share, which is `x`, and otherwise reads signs off their enclosures.

**Where Taylor holds.** Both readings expand in `t` from the side. So they are asked only where the rectangle grown to the side lies in the knot span next to the side along `t` (`in_side_span`), where `S_t` and `S_tr` are smooth along every segment from the side. Along `r` the hulls may span knots: every expansion is along `t` at a fixed `r`, and every average along `r` is of a piecewise-smooth function. The rule is stricter than needed. C¹ in `t` would be sound and would only buy depth; relaxing it is a change of the rule and of its rows together.

**The hulls.** The interval evaluation `NurbsSurface::ders` at a rectangle's intervals does not narrow enough to read: on an exact fixture it hulled `S_tt`'s first coordinate to `[−20, 19]`. The readings read restricted nets instead:
- `S_t` over a rectangle: `geom::NurbsSurface::rect_jet`.
- `S_tt`, and `h` and `g` on the side line: `geom_brep::ssi::enclose::rect_second_jet`, a new public door. It is `NurbsBoxes::jet` at `JetOrder::Second`, the second-order nets SSI already builds (`cell_second_net`).
- `S_ttr`: `geom_brep::ssi::enclose::rect_third_mixed`, a new public door over the new `geom_core::spline::cell_third_net`. It applies the quotient rule to the second-order quotient, `(M_x·W³ − M·(W³)_x)/W⁶`, or reads `A_uuv` over one at equal weights.

### 1. Two cells that do not meet: parted by their bends (`parted_at_collapse_two`)

The separator is a plane through `x`, square to a unit `n`. `f = (S − x)·n` is a height in metres. Along each segment from the side at a fixed `r`, `f(0) = 0` and `f_t(0) = h(r)·n`, and Taylor gives

`f(t) ≥ (h·n)·t + ½·m·t² ≥ −(h·n)²/(2m)`,

with `m` the least magnitude of the cell's bend `S_tt·n` over the grown cell, oriented so its side is positive. On the second cell that is `−hi(S_tt·n)`, as `depth_within`'s contract asks. That bound is DESIGN's **depth**, "(the largest first derivative on what is shared)² ÷ (2 × the least second derivative over the piece)".

The readings:
- `n` is [`bisector`] across the two cells' middle bends, square to the first cell's middle heading. It is a choice the signs then decide; any `n` is sound.
- **Sign** `self_intersection_collapse_bend`: each cell's bend decided on its own side.
- **Distance** `self_intersection_collapse_depth`: each cell's depth `max|h·n|²/(2m)`, `h` hulled over the cell's reach on the side line, decided within ε (`order_two::depth_within`). It is read only where `h·n` holds zero at the side, `depth_within`'s premise. A heading decided on the bend's side needs no depth; one decided the other way is not read.

**Why it certifies.** Off the side, `f > −d_X` over one cell and `f < d_Y` over the other, so the two meet only at `x` or within their depths of the plane. Each cell's depth is decided on its own and never summed with the other's. That is this row's argument, not a DESIGN sentence: each cell is held to its own side, and its depth is how far it may stand past that side. So the two may interpenetrate by up to both depths, at most 2ε, in the slab between them.

2026-12-24: that paragraph no longer holds. PR 10599 adds the two depths and decides the sum within ε once (`within_one_depth`), so the two overlap by at most ε.

**What is conceded is the depth, and only the depth.** The crossing's reach along the plane, about `√(8d/m)·|S_t|`, is **not** within ε. DESIGN concedes depth, not lateral extent, so this is licensed. But it means reading 1 can certify, at a shallow cell, a real transversal crossing no deeper than ε and wide. On this row's wall the depth is ~1e-34 m. The depth is invariant under any reparametrisation of `t`, and scales with the body as a length.

### 2. One cell, or the hull of a pair: one-to-one one order down (`monotone_blown_two`)

For `p = (t₁, r₁)` and `q = (t₂, r₂)` in the grown rectangle with `t₂ ≥ t₁`, along `(t₁, r₁) → (t₂, r₁) → (t₂, r₂)`, `S(p) − S(q) = Δt·Ā + Δr·S̄_r(t₂)`, with `Ā` in the hull of `S_t`. One order further, `S_r = t·g + t²·F` with `F = ∫₀¹(1 − τ)·S_ttr(τt, r) dτ` in `½·hull(S_ttr)`. So, projected on a plane `(c, e)`, `P(S(p) − S(q)) = [PĀ, P(ḡ + t₂F̄)]·(Δt, t₂Δr)`. Its determinant is `α + t₂·β`, with `α = det[PĀ, Pḡ]` (the order-one turn) and `β = det[PĀ, PF̄]` (the order-two turn), each held by its enclosure over the hulls.

"Order" counts the power of `t` in `S_r`; it is not DESIGN's order of contact. The reading is not even in `t`'s sign: `α` is even, `β` odd. So `S_t` and `S_tr` are read along `t`, negated on a high side, and `S_ttr` is read as the chart's own.

The readings:
- **Sign** `self_intersection_collapse_monotone_two`: `β` decided positive. `e` is taken along `F`'s part square to `c`, so a decided `β` is positive.
- **Distance** `self_intersection_collapse_fold`: the fold's reach `ρ = t₀·sup|S_t|`, `t₀ = max(0, −lo(α))/lo(β)`, decided within ε.

**Why it certifies.** For `t₂ > t₀` the determinant is positive, so `S(p) = S(q)` forces `p = q`. Every other coincidence has both points at `t ≤ t₀`, so their images lie within `t₀·sup|S_t| = ρ` of `x`, since `|S − x| = t·|D|` with `D` an average of `S_t`. Over the hull of a pair apart, the two cells therefore meet only within `ρ` of `x`.

**The licence** (the orchestrator's ruling, no `[ev]`). The reading concedes `ρ`, "a **distance**, decided within ε where the proof concedes it beside what the cells share" (DESIGN `[topology.tiers]`, `docs/DESIGN.md:1085-1086`, Ev on PR 8533): every conceded point is within `ρ` of `x`, which is what the cells share. The second weighing asked for a DESIGN sentence, because reading 2 has no side and no separator. That reads the sentence more narrowly than its text: it names a distance beside what is shared, not a side.

No length the walk chose gates the proof, and no rate is multiplied by one. `t₀` is a ratio of the reading's own operands, `α/β`, carrying one `[t]`, and `sup|S_t|` carries `m/[t]`. So `ρ` is in metres, invariant under any reparametrisation of `t` and of `r`, and scales with the body as a length. A cap at the cell's own extent, `min(t₀, t_far)`, was dropped (orchestrator's ruling on the soundness review's S3). Where `t_far < t₀` the determinant proves nothing, and such a cap would certify "the grown cell lies within ε of `x`": a length the walk chose, gating the proof.

On this row's wall `|α|` encloses the residue, and `ρ` is ~1e-17 m.

### Where the readings go

- `certify_self`'s collapsed branch, after `parted_at_collapse`: reading 1, then reading 2 over the hull of the two cells.
- `monotone_at_collapse`, after `monotone_blown`: reading 2.

A pair that none certifies splits until the walk's budgets refuse it.

**No early refusal.** The early refusal that stood in for these readings, `RulingsWithinBand` (`one_heading_at_collapse`, `unturned_at_collapse`), is removed. A refusal before the budget must lose no certificate a deeper walk would make (the early-refusal fork, three designers over two rounds; `[ev]` PR 9735 carries the DESIGN sentence), and its band test, a linearisation over the face's run, did not meet that rule. A refusal at a collapsed side may come back with order two only as the exact negation of its own certificate, read at the side points the cell holds on point jets. For reading 1 that is: at two side points, one in each cell's reach, the bends' parts square to `h` are not signed strictly opposite by their [`bisector`]. It is not built.

### Tier 3's tie

Tier 3 keeps the side two faces or two edges lie of one another at a tied vertex, and the question reads that fact rather than deciding it again. The self pair here is one face against itself at its own chart singularity, of which tier 3 keeps no fact (`tied_apart` and `tied_parted` read two entities leaving one point). So the readings decide nothing tier 3 decided.

### Rows (`crates/topo/src/injective.rs`, `presentation_rows`; `crates/geom-brep/src/ssi/enclose.rs`)

Each kills a mutant. Each reading has a row only it certifies: the planar lune for reading 2, the bends past a half turn for reading 1.
- `a_wall_whose_rulings_part_at_second_order_is_parted_at_its_collapsed_side`
- `the_order_two_parting_reads_each_cells_heading_along_t`
- `a_cells_heading_holding_zero_concedes_only_a_depth_within_the_band`
- `the_order_two_reading_reads_no_cell_grown_across_a_knot`, at both readings
- `a_wall_whose_bends_fold_back_is_not_parted_where_they_overlap`
- `a_planar_lune_at_its_collapsed_side_is_certified_by_its_turn_alone`
- `the_turn_one_order_down_concedes_only_a_fold_within_the_band`
- `the_folds_reach_is_read_in_full_near_the_band`: `|S_t|` of three and `ρ` at 0.8 ε and 1.1 ε, so a reach read low by its `½`, by `sup|S_t|` or by `α`'s upper end goes red
- `bends_turning_past_a_half_turn_are_parted_by_a_plane_and_by_no_turn`
- `a_wall_whose_rulings_leave_its_side_in_one_heading_splits_at_depth_two`
- the doors' containment rows, `the_second_jet_door_is_the_boxes_jet` and `the_third_mixed_partials_hold_the_sampled_ones`, at 64 ulps' slack, over windows of positive width and of none (on the domain's edges and on an interior knot)

### Measured on the pinned joint

The joint has two collapsed faces: `4v1` (high side, `u = 1`) and `5v1` (low side, `u = 0`), both walls of the pinned slab. Instrumented runs before reading 2 was built (dev, alone):
- **Reading 1 alone:** refuses `Budget { Decisions 2^26 }` on `5v1 × 5v1` at 611 s. Reading 1 certifies 121 pairs apart, at u-depths 2 to 7. The meeting cells never certify.
- **With reading 2:** the self pairs of both faces certify at depth 0 to 2, twelve certifications, and reading 1 never fires there.

At that branch's head, before the two-face readings, the loft refused `Budget { Pairs 65,536 }` on the two-face pair `5v1 × 8v1` after 248.1 s (local, gate env, opt 1, `--profile ci`). That is `the-pinned-joints-two-face-pair-at-its-moving-slab-spends-the-pair-budget`. The full turn (`a_full_turns_pinned_vertex_builds`) and the sub-arc joint (`a_pinned_sub_arc_joint_builds_as_a_pinned_corner`) refused at their two-face `Departure` at the pinned vertex (`a-pinned-sub-arc-joint-loft-is-refused-at-rest-on-the-gate`).
