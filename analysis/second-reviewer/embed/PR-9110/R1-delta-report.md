# Delta review: PR 9110 `embed/corner-order-up` @ `1e4d94b636` (unit delta `79b73784fd..5e72accc07` + two remerge diffs)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. Every TAKEN item is done at the site and row named; the mutant table re-runs red row for row; the census and the hosted gate are green on the head. Two small fixes: the gap term's sign is pinned by no row (my row kills it), and the unit row's reach figures disagree with the body.
Hosted: `gate ok`, `test (kernel)`, `slow set`, `lint` all success on `1e4d94b636` (check-runs by SHA; the body's "not yet run" is out of date).
Probe branch: `embed/corner-order-up-review-ef51be-delta` @ `c3d8124807` (the head plus `RV_MUT` switches, a trace, one `rv_` row). No PR.

## Findings by claim

**1. TAKEN items — held, with one MINOR and one NOTE.**
- Item 1: `no_speed` at `leaves_line` → `the_depth_off_a_line_…`; at `leaving` → `the_depth_off_a_curve_…`; `far_not_negated` → the slot row; chart twin → `a_short_rim_between_two_tangent_curves_…`; `no_onward_leaving` → `a_horn_of_the_arc_and_a_line_…`. All red by name, 641 rows otherwise green.
- `no_speed` at `leaves_curve` survives. The body's "only a plane reaches it" **holds on what I traced**: 223,786 order-two asks in `leaves_curve` across the barrel and `a_support_face_c1…`, every `metres_per_unit` in `[1.0, 1.000000000000003]`. So it is equivalent to about 3e−15 relative, not bit-equal (a plane's speed enclosure rounds up). By reading, a periodic chart reaches it only with the lean decided past the band while the rate's enclosure still holds zero (`reading_in`, `injective.rs:11276`), which needs an enclosure wider than the band; a spline chart is non-periodic and passes `runs_through`, but production gives it no harmonic row. I could not build a row that kills it without hand-stating harmonics on a spline sheet, a state the kernel does not build. The body's two sentences differ: **Reach** says "a plane or a cylinder", the mutant list says "only a plane".
- Item 4: held. Bend at `…_CORNER_BEND`, the straight angle and `line_away` at `…_CORNER_STRAIGHT`, `τ_a` at `…_COLUMN`, the rate's holding zero at `…_CORNER_DEPARTS`; each site's doc says the sign. No raw ladder is left in the delta.
- Item 5: held. `straight_angle` is the one test, each reader handing in its advance; `OverGraph::{rate, bend}` is the one η′/η″, the straight edge the `h″ = 0` case; `laps`/`derivative` fold the three copies; `present_wall` passes no `Jet`.
- Item 6: held. Barrel: 8,104 let-throughs, matching the body.
- **Item 7 — MINOR, DEMONSTRATED, test gap: the gap term's sign and size are pinned by nothing.** Mutant `gap_sign` (`at = slope_v − g″·gap`) is green on all 640 committed rows. `the_rate_at_the_vertex_is_read_at_the_other_edges_end` has the slope at the vertex exactly zero, so any non-zero multiple of `g″·gap`, either sign, makes the rim's rate exclude zero and the row pass. It pins that a term is there (`no_gap_term` red), not that it is the right one. Killed by `rv_the_gap_term_carries_the_slope_to_the_rims_end_with_its_sign`: the curve's slope at its own vertex parameter is `−A·tan(gap)` (excludes zero) and is zero at the rim's end, half a zero along `u`; head reads `alone`, `gap_sign` and `no_gap_term` read a run.
- **Item 7 — NOTE, BY-INSPECTION, doc/contract:** `OverGraph`'s doc says the mean value theorem holds with "both points in the columns" (`injective.rs:10575`). Nothing checks that the other edge's end column lies in the cell's columns, over which `g″` is enclosed; `on_vertex` only holds it within the band of the vertex, and a cell can hold the vertex at its column edge. `graph_read`'s fold-back arm checks exactly this hull (`within(vc, (a0, a1))`); the order-two arm does not. The miss is `g‴ × (≤ ε/speed) × gap`, third order.
- Item 8: held. `the_depth_is_conceded_below_…` pins 0.99 / 1.01 from both ends; `the_depth_is_not_summed_…` is red under `sum_gap`; the tight row compares per piece and asks exact `[0, 0]` (read only).

**2. Must-refuse gap — the filing's account is right; I built no body either.** Bounded attempt, by construction on paper: the partner across the read edge must have a reflex corner at the vertex on its own surface, so that its face holds the read edge's continuation at the face's level. With three faces at the vertex, the partner's third edge must then leave along the read edge's own ray or the two side faces are tangent there: a horn or a tangent pair at the same vertex (`likely`, not proved for four or more faces). So a valid body of that shape refuses whole on tier 3 grounds, and only a pair asked alone, as the witness is, could pin it. The filing could say that. P3 and EMBED are right.
`flip_side` on the head (mine replaces the accepted sign): all 16 named rows red, plus 8 bend-away rows. `no_depth`: exactly the five named. Reading off (`off_all`): exactly the 16 order-two rows.

**3. No verdict moves — held on what I ran.** Reading on (traced) against `off_all`, on the head:
- witness: PASS / FAIL (8 let-throughs);
- barrel: PASS / PASS (8,104);
- `a_support_face_c1…`: PASS / PASS (1,799);
- `the_rounded_octagon…` (4,330), `a_hole_a_millimetre…` (444), `an_l_plates_filleted_run…` (216), `one_uneven_plate…` (220): PASS / PASS;
- `a_twisted_loft_holds_along_its_seams_at_both_scalars`: PASS on and off, no let-through.
Largest conceded depth 5.8e−25 m.

**4. Mutant table — held.** Re-run as switches over topo `injective::` + `order_two` + geom-brep `rate_rows` (641 rows): `no_onward_both` → the cusp row and `a_horn_of_two_circles…`; `far_not_negated` → the slot; chart twin → the short rim; `no_gap_term` → `the_rate_at_the_vertex…`; `guard_rate` → the same; `sum_gap` → `the_depth_is_not_summed…`; `speed_nonneg` → `order_two::rows::the_depth_is_the_squared_rate…`. Survivors: `no_speed` at `leaves_curve` (above) and `guard_s_v`. `guard_s_v` is unreachable by reading: the vertex's parameter lies in `ts` (`graph_read` checks it) and a harmonic's rate box is exactly isotone, so `τ_a` one sign over the columns is that sign at the vertex. No row can kill it short of a non-isotone form with a second rate, and there is none. Neither survivor turns a body `Embedded`.

**5. Census — held.** 5/5 on the unmodified head: `injective.rs` 366/142, `order_two.rs` 2/2. The three reads are `bend.lo()` after the bend's sign is decided positive, and `second_rate`'s span ends. No end of an enclosure is compared without the ask in the delta: `bends_onto_face`'s rate goes through `enclosure_sign_as`, then `depth_within` asks before reading its ends.

**6. Docs — held, with one MINOR.**
- The three readers, `Leaves::Face`, `present_corner`'s step 1, `walk_from_vertex`: both orders, true.
- `bends_onto_face`: the Taylor bound, `r` at a point, `b` over the piece, units, the speed as an upper bound: all at the site.
- `order_two.rs`: the caller's contract and the positive-speed refusal, with its row.
- Body: **Reach** and **Halving** match my earlier traces; **Two defensive guards** matches the runs above; **The radius-2 case** read only, not re-traced.
- **MINOR, BY-INSPECTION, doc: the unit row's "Built and measured" (dated 2026-12-13) says "topo: 18 walks on 13 rows" and "19,400 walks on 14 rows"; the body, measured on `db7efda815`, says 48 on 23 and 19,409 on 14.** It also still opens "Stacked on `embed/widths-as-signs`", and the PR is on main.

**7. Merge resolutions — held.** `leaving`'s doc is widths' first-order paragraph followed by this unit's straight-angle paragraph; the re-export list is the union (`NoSecondRate`, `RowImage`, `RowCertificate`); a lens gets `line_away = None` (`_ if c.lens => None`) and goes to `lens_leaves`; the notch arm reads `Leaves::Reflex` only. The body's "Merge notes (main merged at `8d5e9679d4`)" heading names an old merge.

**8. Filings and sweep — held.** The arc rim at P4, the periodic-chart guard at P3 with its reason, the must-refuse gap at P3: each says what was measured, in the right program. The sweep's blind spot (a corner side decided at another site) is smaller now that the unit's own signs sit at named sites; I found no other.

**9. NOT TAKEN — reasons still hold.** The `graph_jet` tuple is gone with item 5. The tour was not re-run by me on this head.

## Style (delta only)

Exercised Q1, Q2, Q3, Q4, Q7 on every changed hunk of `injective.rs`, `order_two.rs`, the census and the row files; `rate_rows.rs`'s delta read for the tight row only.
- `injective.rs:12107` and `12122` — `leaves_curve` asks the straight angle twice, at the vertex (`…_CORNER_STRAIGHT`) and per piece (`on == Some(onward)`, `…_COLUMN`). The body says each alone survives because each guards the other. One of the two is redundant, and the fix brief's "one test" is two here. `likely`.
- `injective.rs:12491` and `14045` — `line_away` is minted from a `Sign` as `±1.0`, carried as `Option<f64>`, and turned back into a `Sign` (`if w > 0.0`) for `straight_angle`. Two encodings of one direction. `sure`.
- `injective.rs:10577–10611` — `OverGraph`'s field `at` shares its name with the free function `at(..)` used in the same `impl` (`at(side * sign)`), so `self.at * ha` and `at(0.0)` sit lines apart meaning different things. `likely`.
- `injective.rs:11919–11935` — `leaving`'s order-two arm is still a match guard, now two nested `is_some_and` closures deep. `unsure`.
- `injective.rs:9448–9492` — `laps(t, shifted: bool, read)`: a bare flag that changes what the function computes. `unsure`.
- `the_depth_off_a_curve_is_carried_into_metres_by_the_charts_speed`'s doc carries the claim that no chart slower than a metre a unit reaches the reading. That is a production invariant stated only in a test doc; nothing fails if a new chart kind gains a harmonic row. `likely`; same class as the `no_speed` equivalence in the body.
- PR body, **Cost**: "about 8% slower; the cause is not isolated". A disclosed cost with no follow-up named (Q6). `likely`.
- `rim_off_the_curve` is an 80-line fixture whose only varied input for the gap row is whether a gap exists (MINOR above as Q3). `sure`.

## Rubric
- Idiom and structure: 4 — one funnel, one straight-angle test, one graph jet, one lap fold; the leftovers are the doubled guard in `leaves_curve` and `line_away`'s two encodings.
- Test quality: 4 — every reviewer mutant now red by a named row and both sides of the depth threshold pinned; the gap term's sign is not, and there is still no must-refuse body (filed).
- Doc and comment honesty: 4 — the readers, the funnel and the shared module say what the code does; the unit row's reach figures and one unchecked premise in `OverGraph`'s doc do not.

## Executed, as against read
Executed (gate env, opt 1, `/home/user/review-target`): the census on the unmodified head; 17 mutants as switches over 641 rows each (`flip_side`, `no_depth`, `off_all`, `no_onward_both`, `far_not_negated`, its chart twin, `no_gap_term`, `gap_sign`, `guard_rate`, `sum_gap`, `speed_nonneg`, `no_speed` at each of three readers, `guard_s_v`, `no_onward_leaving`); my `rv_` row on the head and under two mutants; eight sweep rows on (traced) and off; hosted check-runs by SHA.
Read only: the two remerge diffs, the fix brief, the PR body, the row files, the rate rows, the radius-2 paragraph, the body's topo/sweep populations and the tour figure.
Not run: the tour, the ε = 1e−6 / 1e−12 sets, the slow sets whole.
Wall clock: about 48 min (00:52–01:40 UTC), of which about 30 min were builds.
