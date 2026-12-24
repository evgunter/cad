# Review of PR 10418, head 5ee4f9933 (frozen), base 85c5af9bd

## Verdict: APPROVE-WITH-FIXES
The arc is what the PR says it is, and no probe found a wrong volume in
about 330 Booleans at poses the unit did not try. One thing has to be said
or fixed before merge (M1): the bodies of a cut near the axis, the PR's own
fixture among them, do not pass tier 3′, and no row asks.

## MAJOR
**M1. A near-axis cut's body fails `validate_pseudomanifold`, on the PR's
own fixture, and nothing says so.** `crates/sweep/tests/cone_join_lane.rs:1020`
(`a_cut_near_a_cones_axis_builds_as_one_far_from_it_does`) asserts volume only.
- Input: the unit 45° cone, a box face at distance d from the axis, d = 3e-2,
  1e-2, 1e-3, 1e-4, 1e-5; identity and a generic rigid pose; ∩, ∪ (both
  orders), both ∖. Also at 0.1 mm scale (d = 1e-2·s).
- DEMONSTRATED (`crates/sweep/tests/probe_probe_boolean.rs`, `probe_near_axis`,
  `probe_a_near_axis_body_is_used`): every volume is right, `validate_closed`,
  `validate_geometric_certificate` and `validate_geometric` pass, and
  `topo::validate_pseudomanifold(&bb.body, bb.contacts(), tol)` returns
  `CensusUnsupported { Edge, Meeting(MeetUnread(Unsettled(Exhausted))) }`
  ("the meeting reading of two edges did not settle: the walk ran past its
  piece budget"). d = 0.1 passes. At ε = 1e-12 d = 1e-2 still fails. At
  ε = 1e-6 an ordinary cut (45°, d = 0.3 and 0.1) fails the same way.
- Why it matters: `differential::judged_within` (`common/differential.rs:492`)
  counts tier 3′ in every `outcome_of` row and `cone_operand_rows.rs:612`
  asserts it, so by the suite's own measure these bodies are not valid
  results; the near-axis row passes because it does not use that harness. A
  body cut again from one inherits the finding. It is a validator that
  cannot read the body, not a proven defect in it. The known sibling is
  `work/cpair/the-census-meeting-read-exhausts-on-an-imported-spiric-rim-at-a-coarse-band.md`
  (imported, coarse band); this is a kernel-built body at the default band.
  The PR body's "What still refuses" does not list it and no row is filed.
- Confidence: sure of the behaviour; likely that it is MAJOR and not MINOR.

## MINOR
**m1. In the band of the generator the section is a parabola that is up to
0.7 ε off the surfaces, and is carried as exact with pad 0.**
`conic_arc.rs` `arc_over` / `pair_section/plane_cone.rs` `open_arc`. Input:
α = 0.5 rad, plane tilted δ from a generator, |δ| ≲ 3e-10 (h = 1, r = 2):
both signs of δ read as a parabola; the arc sits 6.05e-10 off the true
cone (5.5e-10 at h = 100, r = 150, δ = 1e-10). DEMONSTRATED
(`probe_probe_arc_over.rs`, the handover table). It is inside ε, so no reader
is wrong today; "`certificate: None` means exact" is then true of the conic
of the snapped pose, not of the surfaces. Booleans at ±2e-10 build with
consistent volumes. Confidence: sure of the numbers, unsure it needs more
than a sentence.
**m2. A hyperbola a hair from the parabola loses digits.** Same functions.
Input: δ = 1e-5 … 3e-9 on the hyperbola side: one span, residual on the
cone 1e3–6e3 ulp of scale (1.4e-12 at scale 1, δ = 3e-9, r = 30).
DEMONSTRATED. Under ε at 1e-9; at ε = 1e-12 it is over the band's zero, where
"on both surfaces to rounding" (`plane_cone_arc.rs:3`) is not true. I did
not build a Boolean at 1e-12 there. Confidence: sure / unsure of consequence.
**m3. `ring_in_run` returns the first decided vertex and never notices a
ring whose vertices disagree.** `crates/topo/src/chord_join.rs:6322`. Input:
a ring with one vertex inside the new face and one outside (topo probe,
`review/topo-ring-disagreement-probe.patch`): `Ok(Some(true))` or
`Ok(Some(false))` by vertex order. DEMONSTRATED. The doc takes the premise
(a ring crosses no run) from the parity it stands in for and does not
check it. I found no Boolean that reaches it (all volumes right), so the
claim "or refuses" fell only at the function. Confidence: sure.
**m4. A STEP file the kernel writes from these bodies is refused by its own
reader.** `crates/step-import/tests/probe_probe_readback.rs`. Input: α = 30°,
d = 0.3 ∩ and ∖; d = 0.01 and 0.1 ∖. Export is Ok (6 spline curves);
read-back gives `Topology("a sphere or cone face whose boundary's winding
about the surface axis its own geometry cannot state through the chart
inverse …")` (three files) and, for the ∩ body, "a sphere or cone face
holding its pole or apex, bounded by an edge on a carrier other than a line
or a circle", though that body's cone face does not hold the apex.
DEMONSTRATED. Loud, but not in "What still refuses", and one of the two
sentences reads untrue of its input. Confidence: sure of the refusals,
likely on the sentence.
**m5. Two of the PR's stated behaviours have no row.** (a) "In band, it
lists the branch": the mutant `gb_drop_band` (drop unless decided positive)
passes all 47 rows of `plane_cone_arc` and `a_plane_against_a_cone…`
and 98 sweep rows. (b) The region's pad of 3·pad in `arc_over`: `gb_no_pad`
(reach shrunk by 3e5 pads) passes the same rows; the region has slack
elsewhere, so this half is weak. (c) The Interval behaviour of claim 9
(hyperbola unminted, parabola with weights 1) is true
(`probe_the_open_conic_at_interval`) and nothing pins it.
DEMONSTRATED. Confidence: sure.
**m6. An escalated or failed mint is renamed as the limit.**
`crates/geom-brep/src/pair_section/plane_cone.rs:308`, `arc.ok()`. Every
`ConicArcError` (`Escalated`, `NotFinite`, `SpansUnsettled`) becomes
"no carrier", and the Boolean then says `GermSectionOpenConic`, a "not
built yet" text, for what is an escalation. BY-INSPECTION; the α = 1°
refusal I met was a different one (`DescriptionUncertified … Tube`).
Confidence: likely.

## NOTE
- n1. α = 1° cone: every op refuses loudly (`Euler(DescriptionUncertified
  { edge: Minted, AnalyticRung3(Tube…) })`). A corner on the vertex and a
  face at the vertex's height refuse `CurvedPierceUnsupported`. A plane
  1e-6 / 1e-8 on the ellipse side of a generator escalates
  (`Coincidence(Section, Moot)`). All loud; none is in "What still refuses".
- n2. "It changes nothing at 1e-9" (`outcome_of`): `finest_pad` is
  max(1e-7, ε·area/2), and the two 6³ bricks have area 216, so the ceiling
  at 1e-9 is 1.08e-7. Slightly untrue; harmless.
- n3. `SplineArc::of_section` (`ring_path.rs:1198`) infers "closed form"
  from two empty public vectors. Mutants on it are caught, but any builder
  of a `CarriedComponent` with neither is read as exact.

## The claims
1. **Held, with m1 and m2.** 400 random cases (α 0.02–1.55, d 1e-7–10,
   region radius 1e-3–1e3): residual ≤ 64 ulp of scale, every traced
   section point in the region covered, weight ratios past 2e4, span
   weights ≤ 5/4. Simple knots cost nothing I could measure: tier 3 reads
   every edge; the cost showed up only as M1.
2. **Held at the section** (gap +1e-6, +1e-3 dropped; ≤ +1e-8 listed).
   The in-band half has no row (m5a).
3. **Held, by inspection.** `listed`, `section_closed`, the offset doors
   (`offset_derive::closed_candidates`, `replace_face.rs`) and the split
   (`JoinError::OpenConicChord`) were read; the last three refuse on the
   pose before they read the value. No silent reader found. n3 stands.
4. **Held inside the domain.** Fuzz of 48,000 stretches and 2,400 Interval
   cases: never looser than the whole curve; 0 violations for weights 1,
   0.5–1.5 and 4^i; weights 1e-6…1e6 at f64 exceed by 1e-7–1e-5 relative
   (rounding, as `speed_range`'s doc already says). A raw `over` on one
   side of a C0 crease leaves the neighbour out, and `speed_between` pads
   into it. Outside the knot range neither the old nor the new bound
   holds (the doc concedes it). Not fuzzed: `piece_walk`, a periodic wrap.
5. **Not falsified through the Boolean; fell at the function** (m3).
6. **Volumes held; validity fell near the axis (M1).** Clean under six
   runs each (∩, ∪ both orders, both ∖) against slice quadrature and the
   sum rule: α = 5, 20, 45, 70, 85°; frusta (both rims, one, widening);
   edge through the vertex; a slab's two cuts; square bar, also about the
   axis; pocket; 0.1 mm and 100 m; 300 m from the origin; generator exact,
   ±2e-10, −1e-3, −1e-6, −1e-8; box over the apex; 12 turns about the
   axis; five bites in a row then a half-space; six three-op chains; a hex
   nut at three generic poses. Not reached: a two-nappe body, ε ≠ 1e-9
   beyond the spot checks above.
7. **Held but for STEP read-back (m4).** Tessellate and `check_mesh` Ok,
   mass Ok, export Ok, `transform_rigid` then tiers and volume Ok, three
   further Booleans right, also on a near-axis body.
8. **Held.** The 15/16 extent bound bites (`gb_short` → `every_plane_cone_
   pose_lists_its_components`; a chord-stopping arc gives < 1/5).
   `assert_body_is` and `outcome_of`: Style S5, n2. The skipped case is a bare
   `continue` (S12). The deleted row's fixture is built by `operand_gate_pose`.
9. **Held.** Both rows are red at this head and on main 85c5af9bd, at the
   same lines (`a_cone_apex_meets_a_vertex.rs:160`, `:759`), 9 of 11 pass on
   each. Interval: confirmed, safe (unminted is a refusal), unpinned (m5c).
10. **Mutants** (`review/apply.py`; one at a time, in a second worktree):

| mutant | change | caught by |
|---|---|---|
| `gb_weight`, `gb_weight_small` (inner weight ×1.000001) | 1, 2 | six rows of `plane_cone_arc` / `a_plane_against_a_cone…` |
| `gb_short` (window cut 10 %) | 2 | `every_plane_cone_pose_lists_its_components` |
| `gb_never_drop2` (never drop) | 3 | `each_pose_carries…`, `every_plane_cone_pose_lists…` |
| `gb_drop_band` (drop in band) | 3 | **none**: 47 geom-brep rows, 98 sweep rows |
| `gb_no_pad` | 3 | **none**: 47 geom-brep rows, 98 sweep rows |
| `g_whole` (whole carrier again), `g_floor_sup` | 4 | `stretch_speed::a_stretch_is_read_at_its_own_spans_speed` |
| `g_first_span`, `g_walk_half` | 4 | `on_carrier::rows::a_closed_splines_point_reads_on_from_any_seed` |
| `t_first_vertex` | 5 | `a_joined_ring_on_a_curved_face_is_read_past_its_vertex_on_the_run` |
| `t_flip` | 5 | that row and `a_strut_ring_on_a_curved_face_is_read_by_its_point_in_the_new_face` |
| `t_no_fallback` (no door after an escalation) | 5 | none in topo, none of 98 sweep cone rows at 1e-9; **the bar row at 1e-6** (`Escalated`; green unmutated), as the PR says |
| `t_any_spline`, `t_cert_only` | claim 3 | `spline_fuzz::a_spline_arc_is_made_only_on_its_evidence` |

## Deviations
- Reported in the PR body: the test changes of claim 8, the two red rows,
  five refusals. All true as far as I checked, n2 apart.
- Silent: M1; m4; the refusals of n1; three of the five "What still
  refuses" items have no `work/` row (the two-branch desync, `f64` knots
  and weights at other scalars, the 1e-6 escalations near the axis).
- The PR body's "13 poses and three scales" is 13 runs in all, one op and
  one scale a pose, and `assert_builds` asks no tier 3′; the row's doc says so.

## Rubric
- Idiom and structure: 4. The arc's construction is small and closed-form;
  the `certificate: None` convention and `arc.ok()` are the weak joints.
- Test quality: 3. The arc's rows bite hard; the Boolean rows that carry
  the headline assert volume alone, and two behaviours have no row.
- Doc and comment honesty: 3. The module docs are careful, but a stale
  error doc, a stale test header and an incomplete refusal list remain.

## Style
Questions exercised: Q1–Q8. The three that matter most are marked ★.
- ★ **S1 (Q3).** `crates/sweep/tests/cone_join_lane.rs:1020-1069`. The row
  that carries "builds as one far from it does" reads `mass_properties`
  only, where the file's other rows go through `outcome_of` and its tiers.
  It cannot go red on M1. The class: a new row that hand-rolls its checks
  beside a shared harness; `operand_gate_pose.rs:110` (`assert_builds`, no
  tier 3′) is a second. sure.
- ★ **S2 (Q4, Q5).** `crates/geom-brep/src/intersect/conic_arc.rs:266-299`.
  `SpansUnsettled`'s doc and message still speak of halvings and a `cosh`
  that the new span rule (`spans_to_settle`, `MAX_SPANS`, ratio 4) no
  longer has. The text went stale; the code is right. sure.
- ★ **S3 (Q6).** PR body, "What still refuses". Three disclosed limits
  have no tracker row, and the refusals of n1, M1 and m4 are not in the
  list at all. "I found no fixture that reaches it" is not a schedule.
  sure.
- **S4 (Q5).** `crates/geom-brep/tests/plane_cone_arc.rs:1-6`. The header
  says weights `(1, w, 1)` per span; the arc is now one spline whose
  weights run geometrically. sure.
- **S5 (Q3).** `crates/sweep/tests/common/solid_truth.rs:226-229`.
  `tolerance + pad` with no ceiling on the pad gets easier as the
  enclosure gets worse; `outcome_of` at least caps it by `finest_pad`.
  Every `assert_body_is` row is loosened, not the apex pin's alone. likely.
- **S6 (Q2, Q7).** `crates/topo/src/ring_path.rs:1198-1199`. "Closed
  form" is `runs.is_empty() && boxes.is_empty()`: an invariant held by a
  convention on public fields where a variant would say it. likely.
- **S7 (Q2).** `crates/topo/src/chord_join.rs:6300-6304`. The premise that
  a ring crosses no run is stated and not checked, and the loop returns
  at the first decided vertex, so the later vertices are never asked
  (m3). likely.
- **S8 (Q7).** `crates/geom-brep/src/pair_section/plane_cone.rs:308`.
  `arc.ok()` throws away a typed error two lines after it was built with
  care (m6). likely.
- **S9 (Q1).** `crates/geom/src/curves/nurbs.rs:2924-2945`. The test
  fixture `hyperbola` rebuilds the powers-of-four knot rule by hand; the
  rule's home is `conic_arc.rs` (`SPAN_RATIO`, private), in a crate above.
  If the ratio moves, this row tests another curve. unsure.
- **S10 (Q4).** `crates/topo/src/chord_join.rs:3487-3503`. The invariant
  texts say a component "holds no certificate of lying on its surfaces";
  after this PR the arc is made without one, so the sentence names the
  wrong absence. likely.
- **S11 (Q5).** `crates/geom-brep/src/pair_section.rs:4272`
  (`CarriedComponent::witness`). For a NURBS component the read is a local
  foot seeded at a span's start, which the comment beside it calls closed
  form (reported by a helper run; I did not re-read it). unsure.
- **S12 (Q3).** `cone_join_lane.rs:1033` prints "SKIPPED" and goes on, and
  `chord_join/sphere_island_rows.rs:743-747` now `continue`s past the case
  where no path errs, with nothing that asserts the door's answer there.
  The tree has a `stood_down` idiom (in `crates/profile/tests`) for a row
  that stands down; 15 files of `crates/sweep/tests` print instead. likely.
- **S13 (Q6).** `.config/nextest.toml`: 15 more rows in the slow set, the
  bite rows up to 9 minutes at 1e-12. A measurement with nothing that goes
  red when it grows. unsure.
- **S14 (Q7).** `conic_arc.rs:737` `MAX_SPANS = 500`: a ceiling no row
  reaches (a ratio of 4^500), guarding the error whose text is the stale
  one of S2. unsure.

## What I ran, and did not
- Ran: the three probe files (`cargo test -p geom-brep|sweep|step-import
  --test all probe_probe…`), about 330 Booleans; 15 mutants at geom, geom-brep
  and topo and 3 at sweep (`review/sweepmut.sh`; the sweep rows were
  `cone_join_lane`, `cone_operand_rows`, `operand_gate_pose`,
  `verbs_germarms` and my probes); the two apex rows here and on main; a
  fuzz of claim 4 (`review/claim4-geom-probe.patch`); spot runs at ε = 1e-6 and
  1e-12. Baselines green before mutation.
- Did not: the full suite, CI's profile, the slow set; `pncad-py`,
  `editor-core`; a two-nappe body; a Boolean at ε = 1e-12 near the
  generator; `piece_walk` under fuzz; a fix of any kind.
- Isolation: I fetched and read no other `shell/review-*` branch, nothing
  under `analysis/` or the review logs, and no other session's transcript.
- Changed, not created: three `tests/all.rs`, one `mod` line each, my branch.
- Time: start 06:39 UTC, end 08:35 UTC, 2026-12-24.
- Tokens, main transcript at 08:29 UTC, each message id once: input 345,
  output 156,440, cache write 571,609, cache read 39,259,878. Two helper
  runs of mine (claims 3 and 4) are not in that file: 230,087 and 214,158
  tokens in total as reported to me, split missing.
