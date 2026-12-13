REVIEW A — PR 9083, frozen head 91d3c3707f, reviewed against merge base fd29d721c3 (the author's report names 751c8bd47b as its base).

VERDICT: NOT-MERGEABLE-AS-IS. One demonstrated regression in the unit's own subject (a recorded length that is not its segment's), and the closure red is this PR's. The type, the mint and the sweep readers are otherwise sound and the bisection holds.

## MAJOR
M1 DEMONSTRATED (sure). A stated side keeps its stride when the chain's head is not the pen. `.fillet(r).angle(θ).at(p).line(len)` (arrival bound direction first): `path.rs` `at_kernel` (l.5984) resolves the fillet and leaves the head on the far tangent point without setting `pen_off_head`; only `director` (l.6029) sets it. `set_leaving` (l.3580-3590) then stores `(ang, len)` on the segment tangent-point → end. Measured: constructed segment (1, -0.75) → (1, 0.5) records length 0.5, miss 0.75. Validation keeps it (`seg.rs:824`, a `Some` is never read against its points), and `extrude` refuses: `DescriptionUncertified { EndpointEnd, margin 0.75 }`. The same program extrudes on the merge base (my sweep row: green there, red on head). Position-first order is fine (flag set). This is claim 1's "length beside a segment it is not the length of", reached through the public verbs; the README's "consistency conditions are never trusted: checked at validate or read back by the door that built it" does not hold for a stride.
M2 DEMONSTRATED on the hosted run (sure). `closure.yml` run 49054484311 is red at one row and it is this PR's: `pncad::all every_profile_layer_root_export_is_carried_or_listed` — "the profile layer exports 1 name(s) the façade neither carries nor lists: Stride". The author's report and PR body do not mention closure.

## MINOR
m1 DEMONSTRATED (sure). Two re-cut pins state a cause the tree contradicts. Arm: only `placed_segment_spec_about`'s line carrier back on ONE chord read (`UnitVec2::chord`), walls and everything else as on head.
 - `sym_9` proves 1510, numeric 1843 under it: the author's bisection holds on this arm. `retried` stays 2 and `frozen` reads 58 there, so "retried 11 → 2" is not the carrier's.
 - `m10_5` L-face receipt returns to main's (1, 644, 643, 244) under it. The pin's comment and the PR body say the walls' charts moved it ("the line walls are turned onto their sides' recorded directors"); the walls were untouched in the arm. The edge carrier is the cause.
 - `m10_p_fence` interval digest: the comment says "an axis side's edge and wall carry the exact axis". That test mints 0 lines on the axis arm (1171 quotient, 12 stated legs), and the digest holds at the new value with the edge carrier back on the chord read. Its cause is unchecked.
 - `sym_9`'s "twenty identities … the fillet arcs' radials" is a hypothesis; the fillet row is open with the evidence on it (a schedule), the cure is unmeasured.
m2 DEMONSTRATED (sure on what ran). Ruling 2's row is absent. Mutant "carrier span = ‖b − a‖" in `placed_segment_spec_about` is seen by none of the 23 sweep rows I ran (both existing far-end rows, the run row, the width-box slab, mine); only the gate's literal pattern sees it. The existing far-end rows build their line with `Stride::fixture_chord`, the quotient arm only: nothing holds the carrier's end against `b` on the axis arm at Sym, or at Interval. Not run against the editor-core slow pins. Endpoint authority before/after is stated nowhere but one clause of the new row.
m3 DEMONSTRATED (sure). Mutants no author row sees, whole `profile` suite (804 tests): the y-axis arm's length taken from the chord's norm; the y arm's sense dropped; the seam retrim keeping the stale stride; a fillet-trimmed hop keeping the whole hop's stride; the same on the closing hop. `a_stride_reaches_its_end_as_a_form` exercises only −x̂. My rows see each.
m4 BY-INSPECTION (sure of the code, likely of the reading). Readers still on the two points: (a) `revolve/axis.rs:681-682` `dr`, `dz` are the chord in the axis frame; parallel/perpendicular and the cone's half-angle `atan(|dr|/|dz|)` (l.723) are direction reads, so "stays: positions, not direction" is wrong, and the gate cannot see `frame.axial(s.b) - frame.axial(s.a)`. (b) `path.rs:3536-3539` `first_leg_arm`: the seam junction's arm for a LINE first leg is `(b.at − a.at).norm_squared().sqrt()`; it matches the author's own second-pass pattern and is not in the hit list.
m5 Tracker (sure). The description row is filed P2 (ruled P1), lists readers without derives / only-interpolates marks, and does not quote the final-state sentence it leaves untrue. The unit's Closed section says "every sweep door … read it" (m4a) and "the closing tests … are in the PR" (the third is not; it should say unrepresentable there). The inherited slow-set red is filed nowhere (`work/green/` has no row; the pcert row names the test and holds no red).
m6 Coverage on this head (sure). The hosted run SKIPPED `demos (tour + wild)`; the tour ran 62/115 locally by the author. The row's 2026-11-22 failing set is slow-set rows outside edited files: hosted ran none of them, and the report's "1e-6/1e-12 rows: the gate's kernel shards ran them" is the fast set only (the slow-set step is skipped in those jobs). The row's 1e-12 list ran nowhere on this head; I did not run it either.

## NOTE
n1 DEMONSTRATED. The quotient arm's `end_from` proves zero with `SymRules::none()` (a table with a sloped side, all four sides, both components). "Through `√X² = X` on the chord's quotient" (`stride.rs:25-27`, the new row, ruling 4's premise) is not what happens: it folds with no rule.
n2 Arm counts (ruling 4), slice = three editor-core tests, counted at the mint: f64 corpus (`the_corpus_geometry_is_bit_identical_with_ids_masked`): axis 0, quotient 877, stated legs 6, rectangle 0; validation kept 879 recorded strides and minted 0. Interval corpus: axis 0, quotient 1171, stated 12. `sym_9` leaf: axis 12, quotient 52, stated 8. The axis arm needs `T::expression()`, so it never fires at f64 or Interval.
n3 Differential re-taken, corpus half (Probe, ε 1e-9, merge base vs head, row-aligned): 1,672,566 rows each, 0 misaligned, 0 outcome flips, 1 margin moved (`reshaped_rod` `side_planes_cosurface`). Agrees with the author (their count 1,672,670 is against another base). Tour half not re-taken. `Line2::side` normalizes, so the cosurface respelling is the same quantity to rounding (read).
n4 Claim 12: `each_arc_verbs_slab…` is red on the merge base with the same three lines (ran, 164 s): inherited. Hosted steps read: kernel, app, lint, mesh green; slow set 21 run, 1 red; nine jobs skipped by the change filter.
n5 Gate: red on the merge base's tree at exactly the five sites (ran); rule-shaped, no table; selftest green. Green under my mutants: points rebound (disclosed), `seg.a().distance(seg.b())`, reversed operands `a − b`, placed points `place(b) − q_from` (three undisclosed). Gate over type: true as read, the doors take `a()`/`b()` for vertex placement, the description and the cosurface offset.
n6 Claim 4: `None` is made only by `ConstructedLoop::fixture` (cfg test-support) and in-chain placeholders. `PlanarChain::of`'s refusal has no reachable caller (its one caller's lines all went through `set_leaving`): a dead typed refusal guarding an `unreachable!`. Ruling 3 holds by rows: re-minting at validation, or keeping the director and re-minting the length, reds `a_stated_side_holds_the_length_it_was_given` (and six `recorded_directions` rows).
n7 Claim 5: first director, summed length: the author's row and mine red when the run keeps its first stride. `continued` sums whatever the senses; an opposite-sense pair reads l1 + l2. I believe validation never hands one over; read, not executed. Zero-length member: not executed.
n8 Claim 11: sentences for f64, Interval, Sym, Dual. `Probe` is `Real + Decide` (`k_stats.rs:2316`, `:2573`), admitted, has no sentence and no bound excludes it.
n9 Deviations. Trimmed hop stores its chord's mint: sound, scheduled on the fillet row; no row held it. Seam retrim re-mints: necessary; no row held it. Third closing test unrepresentable: agreed by the types (read). `right_normal`: see Style. Two rows to the slow set: pre-existing rows in edited files, by the timing rule.

## Spec deviations
Reported: the five above, and the description split (ruled). Silent: revolve's wall classification left on the points under a "stays" label; `first_leg_arm`; the closure red; the tour job skipped; the description row's priority and marks.

## Rubric
Idiom/structure 3: `Stride` is small and closed, but whether a stated stride is valid lives in a `bool` on `Core` set at one of two sites (M1).
Test quality 3: the rows the author names do go red under M1, M3 (x arm), M4, the run mutant (re-run); five mutants and the carrier-span mutant pass every row.
Doc/comment honesty 2: two pin comments state causes the tree contradicts, the `√X² = X` sentence, the Closed section.

## Style (exercised: Q1 Q2 Q3 Q4 Q5 Q6 Q7 Q8; Q8 on `stride.rs` and `seg.rs` whole, `path.rs` only in its diff and the sites above)
- `path.rs:3343`, `:3580`, `:6029` `pen_off_head`: a fact about one emission kept in chain state and consumed by whichever `set_leaving` comes next. The stated stride could carry the point it was measured from. This is the fix minting the defect it closes (a length beside a segment it does not belong to). sure.
- `path.rs:3591-3596`, `:4552-4555`, `open.rs:63-66`: `Option<Stride>` that is always `Some` once stored, held by three `unreachable!`s; a stored line could hold a `Stride`. likely.
- `validate.rs:872-878`: `ValidatedSegment`'s fields are public and `SegmentKind` is `Copy`, so a stride beside another segment's points can be written outside the crate; the type doc says it cannot. unsure (whether any maker of a validated loop accepts one).
- `stride.rs:31-33` against `:113-133`: "its one constructor is crate-private" beside `fixture_chord` (public under test-support, a second spelling of the quotient arm that cannot make an axis stride) and `lifted`. likely.
- `unit_vec2.rs:192-199` `right_normal` beside `quarter_turn`: the same map negated, apart for a signed zero "as a difference of two placed points would" give; kept for the old bits. likely.
- `sym_9_retry_interval.rs:491-498`, `m10_5_r1_probes_interval.rs:393-397`, `m10_p_fence.rs:428-435`: causal stories in pin comments (m1). sure.
- `a_driven_leaf_holds_its_members_wall_normals.rs:25-33`: both rows die under the named mutant at their first assertion (no leaf certified); the containment assertions were shown red only under a mutant that no longer exists. Not re-run by me. likely.
- `swept.rs:423-427`: the run's end is documented to miss the stored last endpoint by about the margin; nothing says which of the two a reader should take. unsure.
- Class: "a stored value beside points that later move". I would look at every site that moves a vertex after its segment is stored (`retrim_first` is the one I found) and every verb that resolves a fillet before a stated leg.

## Executed
Head and merge-base builds in my own target dirs. Probes: profile and sweep rows (pushed). Mutants: 14 on `profile` against the whole suite, 3 on `sweep` against 23 named rows, 5 gate spellings, the gate on the merge base's tree. The `sym_9` arm with `m10_5` and both `m10_p_fence` rows. Arm counters over three tests. The corpus Probe dump on both trees. `each_arc_verbs…` on the merge base. Hosted runs 49054484307 and 49054484311 read at step level, head sha checked. NOT run: the author's "axis takes +1" mutant against the driven-leaf rows, the chord-reading `side_surface` mutant, the tour, any 1e-6/1e-12 row. Local only: `raw_door_census::no_production_source_writes_a_vertex_table` is red in my worktree on the unmutated head and green on hosted; I did not chase it.

## Rows pushed: `boxfinish/review-line-pair-A` @ 905a235d29 (on the frozen head; fmt and clippy clean)
profile `a_stored_line_reaches_its_end`:
- `a_stated_leg_after_a_fillet_bound_direction_first_reaches_its_end` — RED ON THE HEAD (M1).
- `…_bound_position_first_…` — red when `pen_off_head` is never set.
- `a_hop_a_fillet_trimmed_reaches_its_end`, `a_closing_hop_a_fillet_trimmed_reaches_its_end` — red when a trimmed hop keeps the hop's stride.
- `a_first_side_a_seam_fillet_retrimmed_reaches_its_end` — red when the retrim keeps the stale stride.
- `a_tables_side_along_each_axis_sense_reaches_its_end_as_a_form` — red under the y arm's length from the norm, and under its sense dropped.
- `a_minted_stride_encloses_its_end_at_interval` — no mutant run against it.
sweep `a_line_edges_carrier_ends_at_its_vertices`:
- `a_stated_leg_after_a_fillet_bound_direction_first` — RED ON THE HEAD, green on the merge base.
- `a_stated_leg_after_a_fillet_bound_position_first`.
- `a_run_of_collinear_sides_through_the_seam` — red when a run keeps its first member's stride whole.

Holding for a delta read.
