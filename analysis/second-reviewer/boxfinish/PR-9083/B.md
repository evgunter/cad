REVIEW B — PR 9083, frozen head 91d3c3707f, merge base fd29d721c3.

VERDICT: NOT-MERGEABLE-AS-IS. The PR breaks a valid profile that builds on the merge base, and the closure red is the PR's own.

## MAJOR
M1. DEMONSTRATED (both rows red on head; the sweep row is green on fd29d721). After a fillet resolved by `.angle(θ).at(p)`, a stated leg records a length that does not reach its end. `Core::set_leaving` (path.rs:3580-3591) keeps a stated stride unless `pen_off_head` is set. Only `PartialPath::director` sets it (path.rs:6029). `at_kernel` resolves the same fillet at path.rs:5990-5992 and does not set it. Example: `.at(0,-1).angle(0).fillet(.25).angle(π/2).at(1,0).line(1).line_to(0,1).line_to(Start)` records length 1.0 on a segment from the tangent point (1,-0.75) to (1,1), which is 1.75 long. Validation keeps the `Some` without checking it against the points, and `extrude` then refuses: `Op{DescriptionUncertified{edge: Minted, ResidualExceeded{check: EndpointEnd, margin: Value(0.75)}}}`. The same shape spelled `.at(p).angle(θ)` builds. A second spelling of the line costs a refused valid input here. Class: a stated stride is trusted at every site, and nothing between the path layer and the carrier checks `end_from(start)` against the end. Look at every resolve-then-state-a-side order (RadiusArrivalDir.at, the arc-fillet family), not only this one.
M2. DEMONSTRATED (hosted). closure.yml run 49054484311 is red on this PR's own change: `pncad::all every_profile_layer_root_export_is_carried_or_listed` — "the profile layer exports 1 name(s) the façade neither carries nor lists …: Stride". The PR body and the report say nothing about closure. Per implementer-discipline §2 the author has to fix it before merging.

## MINOR
m1. DEMONSTRATED. The PR's rows miss three of its own stride sites. A profile mutant battery (profile `--profile ci`, 792 rows) gave:
 - P5, `pen_off_head` never set: red only in `hairpin_fillet_radius::the_pinned_hairpins_round_the_corner_the_reals_give` and my rows.
 - P6, a trimmed hop stores the hop's stride (a length too long by the setback): red only in my row.
 - P7, the seam retrim does not re-mint: red only in my row.
 - Caught by the author's rows: P1 axis length = chord norm and P2 drop the sense (`a_stride_reaches_its_end_as_a_form`); P3 re-mint a stated side at validation (`a_stated_side_holds…` plus 5 `recorded_directions` rows); P4 the leg records none and P8 a rectangle length off by 1e-9 (`a_stated_side_holds…`).
m2. BY-INSPECTION, sure. Two README sentences the PR says it "made true" are false on the head (Q4/Q5):
 - "the mint is the one place that divides the difference of two vertices by its length": `seg::ChordFrame::of` (seg.rs:217-220) divides `chord/len` for every validated segment, and validation's junction and tangency checks read that `Seg::unit` (`heading_at`, `chord_line`), not the stride. `hop_stride`'s fallback `chord_director` (`UnitVec2::normalized`, path.rs:5622) is a third quotient.
 - "a hop … is given its director by the one mint, which that hop's junction checks read too": a trimmed hop's fillet and junction read `hop.director()`, while its segment records the trimmed chord's mint (path.rs:6452-6467, 6493-6504). This was true on main.
m3. sure. `Stride`'s doc says "a director without its length, or a length beside another segment's director, cannot be written". That is false, because `continued` and `part` are `pub` (stride.rs:84-95): `s1.part(0.0).continued(s2)` gives s1's director at s2's length, from any crate. (Q7: a type whose two compile_fail pins hold while the claim around them does not.)
m4. DEMONSTRATED. The gate has blind spots it does not disclose. On revolve/axis.rs the gate stays green under the reversed chord `s.a - (s.a - s.b)*u`, under the component form `Vec2::new(s.b.x - s.a.x, …)`, and under `lerp` and rebound names (those two are disclosed). The tree already holds a component-form read on a line arm: axis.rs:681-682 `dr`/`dz`. From them the oblique cone's half-angle `atan(|dr|/|dz|)` (axis.rs:724) is a direction read off the two points, and `sstar = −r/dr` is a chord fraction fed to `stride.part`. The hit list's "stays: classifies by ends' positions" is true of `sr`/`sz` and not of the half-angle. (likely)
m5. sure. Ruling 2 was only half delivered. No row holds the carrier's end against `b` at f64, Interval, or Sym on the axis arm. The only one is the pre-existing `the_placed_lines_far_end_folds_…`: a quotient fixture at Sym, checked by sign within band. The PR body names the description as "a split edge's endpoint authority" but does not state the endpoint authority before and after. On "can the two spellings disagree today": yes. M1 is a door where they differ by 0.75 m. Certification catches it, so nothing builds on the wrong one there; the description lerp is acting as the safety net.
m6. DEMONSTRATED. The inherited red `each_arc_verbs_slab_over_a_box_reaches_its_pinned_stage` fails on fd29d721 with the same three mismatches (split circle ±1e-6 door, bulge cw ±1.6e-11 finishes, fillet ±1e-6 LineSpan). No row holds it: the pcert cylinder-ruling row only names the test as a reader, and nothing under work/green covers it. It owes a filing (§6).
m7. likely. Claim 4: the "a `Some` is kept" half is held (P3 is red in 6 rows). But `PlanarChain::of`'s refusal of a strideless line leg (open.rs:151-158) is a typed row-1 error for a state no input reaches: its only caller is path.rs:3864, fed by `set_leaving`, which always stores `Some`. It cannot be tested, and row 4 or row 0 would fit.

## NOTE
n1. The gate goes red on main's tree at exactly the 5 sweep sites the author names. Caveat: the script scans the repo it lives in, so it has to be copied into the other tree.
n2. `sym_9` arm re-taken: with the carrier read from one chord read (`UnitVec2::chord(b−a)` → dir and span in `placed_segment_spec_about`), the leaf proves 1510 again, with numeric 1843, retried 2 and frozen 58. That is not main's receipt (retried 11). The movement is scheduled: the fillet row is opened (P1), and the sym_9 evidence and the trimmed-hop evidence are on it. Main's trimmed hop recorded the hop's director; the head records the trimmed chord's mint. That is a narrowing, and it is scheduled.
n3. Arm counts: `expression()` is `None` at f64, Interval, Dual and Probe, so the axis arm mints nothing at the differential's scalar, and every chord-minted line there is the quotient arm. Instrumented M2 corpus at Probe, ε=1e-9: 34 mints, all quotient, 0 axis, 0 stated, 0 kept. M2 differential: 33,225 decisions each, row-aligned, 0 flips, 0 margins moved. I did not re-take the editor-core corpus or the tour: each needs a `--features probe` editor-core build per tree.
n4. Claim 5: the near-collinear run row passes on the head at offsets up to 0.99ε. Opposite-sense or zero-length members are not reachable, because validation refuses overlap and zero separation. `Stride::continued` would get them wrong (it sums lengths), but no input reaches that.
n5. `Stride`'s doc has a sentence for f64, Interval, Sym and Dual. `Probe` (k_stats.rs:2316) is a fifth `Real` with no sentence, and no bound excludes it.
n6. The quotient row of `a_driven_leaf_holds_its_members_wall_normals` says it "was written against an axis minted for an escalated component". The author re-ran only the "+1 whatever the sign" mutant. The row's own named mutant was not re-run, by them or by me.
n7. CI at step level: the kernel job ran the 1e-6 and 1e-12 rows (step 15, green). Demos were skipped on the gate, and the author says tour and wild clippy are clean locally. The slow set ran 21 rows, and 1 is red (the inherited one, m6).
n8. Tracker: the unit's Closed section is true apart from m2's sentences. Each residue it names is a file. The description row is filed, P2, and its text is accurate. The fillet row was re-opened with evidence. The switch row's blocker was pruned and logged.

## Rubric
- Idiom/structure 3/5: the one-value type is the right move, but `Option<Stride>` is held by `unreachable!`, and the pen bookkeeping is one flag set at 1 of 2 sites.
- Test quality 3/5: the rows the author wrote do go red under their named mutants, but none drives the path layer's re-mint sites (P5–P7) and none extrudes a stated side after a fillet.
- Doc/comment honesty 2/5: two README "made true" sentences and the type's headline claim are false, and closure is unreported.

## Style (exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7; Q8 partly, as noted)
- path.rs:3591-3598 and 4550-4555. `Leaving::Line{stride: Option}` is always `Some` once stored, and two `unreachable!` re-assert a value built ten lines above. Row 0 is not answered; the `None` exists only for the unset last vertex. (likely)
- path.rs:5649-5657. `hop_stride` spells the quotient twice (`UnitVec2::chord`, and `chord_director` when the witness is zero or non-finite). (likely, Q1)
- seg.rs:849-851. `mint_stride` computes `UnitVec2::chord` even when the axis wins, which at Sym mints a √ node per axis side into the session. I could not tell whether any receipt counts it. (unsure)
- seg.rs:729-731. `axis_or` is now a thin twin of `axis_of`, keeping two entry points to one question. (unsure, Q1)
- swept.rs:463-484. `Traversed::part` is `unreachable!` for lines and `line_part` is `unreachable!` for arcs: two half-functions keyed on kind. (likely, Q7)
- path.rs:4544-4556. `emit_straight_leg_at` re-derives `k` from `verts.len()` and reads back the stride it was just handed. (unsure, Q7)
- validate.rs:1328-1337. The value channel re-mints the whole stride from points when any component is NaN: a second spelling at the channel. (unsure)
- path.rs:3343. `pen_off_head` is a mode flag that a later verb consumes, and it is set by one of the two verbs that need it (M1). This is the PR minting a fresh instance of the defect it closes: a second spelling of where a side starts. (sure)
- Q2: `sym_9`'s re-pin comment explains the 20 as "a sign the tier cannot use", and the bisection (n2) supports the location but not the mechanism. (unsure)
- Q8: seg.rs (4785 lines) was read for structure and every touched region, not end to end. stride.rs was read whole.

## Executed
- Base and head builds (CI profile).
- My probe rows on head, and the sweep row on base.
- Inherited red on base.
- Gate on base, plus 4 gate mutants.
- 8 profile mutants × the full profile set, plus a baseline.
- The `sym_9` carrier arm on head.
- Instrumented M2 k-probe differential at Probe, both trees.
- CI runs read at step level.

## Rows pushed — boxfinish/review-line-pair-B (5bb869a920), 3 files
- `profile a_recorded_stride_reaches_its_segments_end` (3 rows): angle-then-at is red on head (M1); at-then-angle is red under P5; the trimmed hop plus seam row is red under P6 and P7.
- `sweep a_fillet_resolved_at_its_anchor_extrudes_as_at_its_direction`: red on head and green on base (M1).
- `sweep …::a_near_collinear_run_extrudes_at_every_offset_the_cosurface_verdict_joins`: green, and asserts that an offset run built.

Holding for a delta read.
