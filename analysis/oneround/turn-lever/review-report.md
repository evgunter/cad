# Review of PR 7262 (`oneround/turn-lever`), reviewer r2

Unit: PR 7262, frozen head `0c48bcead962d9c4b9359a988d6e3c202b9dd84c`, merge base
`82e3e4aff63d863e02570bf32cb3c7dc9cf30c63`. Brief: `analysis/oneround/turn-lever/review-brief.md`
at `c882d8a8` (branch `analysis/oneround/turn-lever-review-brief`). Probes, outputs and this
report are on `oneround/turn-lever-review-r2`, under `analysis/oneround/turn-lever/review-r2/`
and `crates/topo/examples/r2_strip_probe.rs`.

No other reviewer's branch, scratch file, artifact or comment was fetched or read. The sibling
branch `oneround/sector-departure` was fetched and read only as far as the names C10 asks about
(`geom_brep::EdgeReach`, `geom_brep::decide_at_lever`). No helper subagent was used.

## Verdict: APPROVE-WITH-FIXES

No MAJOR. The unit serves no verdict the merge base refused and serves none differently: its
bound from below is the merge base's one lever, value for value, at every door (same recipe,
`reach_over`; shown on the strip below, where both trees read 50.009999…), so every definite sign
it serves the merge base served at the same length, and every Zero it serves the merge base served
too. What it changes is refusals only: a Zero at the bound from below is now refused where the
bound from above reads a definite sign (the straddle) or where there is no bound from above. My
acceptance sample (geom-brep and topo, `ci` profile, 1e-9 and 1e-12, each tree in its own target)
moves no test, and a mutant that puts the merge base's single reading back into the door reddens
only the door's two synthetic unit tests: the unit's behaviour has no behavioural pin. The fixes
owed are MINORs: that missing pin; a wrong premise in the PR body (and so in the brief)
about what the merge base levered at; a roster violation the unit adds that the hosted red masks;
the rebased run's stale point missing from the row that should carry it; the backstop's failure
kind against `[loud-failure]`; the hand-written census of the door's bypassing readers, which is
incomplete; and the sym11 re-pin's accounts.

## What I executed, and what I only read

Executed (4-core container; every cargo call with its own `CARGO_TARGET_DIR`; build env as CI's
test job: opt-level 1, line tables, LTO off):

- `cargo nextest run --profile ci -p geom-brep -p topo` on head and on the merge base (a worktree
  with its own target), at `CAD_TOLERANCE_EPS` 1e-9 (= `DEFAULT_EPS`, so this is CI's default-eps
  pass too) and 1e-12. Outcomes compared by test name
  (`review-r2/outcomes-summary.txt`, `outcomes-diff-1e-*.tsv`).
- The geom-brep and topo recourse rosters (`--ignore-default-filter`), on both trees, with topo's
  first-violation `assert!` in `names_have_doors` turned into a print (`review-r2/patch_roster.py`,
  not committed to the test) so the whole violation list is read; lists compared as sets.
- sweep, head only: `contact_edge_must_carry*`, `review_contact_edge_must_carry_r{1,2}*`,
  `a_plane_through_a_pole_cuts_a_cap`, `a_finished_body_reads_no_cover_short_of_its_points`
  at 1e-9, 1e-12 and 1e-6 (19 tests, all pass at each).
- The strip probe and a tier-3 timing, both trees (`crates/topo/examples/r2_strip_probe.rs`;
  the merge-base copy is `review-r2/r2_strip_probe.merge-base.rs`, differing only in how it
  prints the reach).
- Mutant M-a (below), geom-brep + topo `ci` + the sweep selection above.
- The lint job's steps one by one: `work.py lint` (ok), the six self-tests (ok), ruff at the
  pinned 0.16.1 in a venv (`check-python-lint.py` with `REQUIRE_RUFF=1`: 134 files, clean; the
  box's own ruff is 0.16.9 and the script refuses it, as the author found),
  `scripts/run-gates.sh` with `GATE_BASE` = the merge base (70 gates OK, rc 0),
  `payload-rung-sweep.py --check` (ok). `scripts/ci-filter.py --base <merge base>` on the head.
- NOT executed: rustfmt and clippy (the author's claim stands unchecked by me), the doc gate,
  actionlint/shellcheck (not installed), editor-core (sym11, m10_9), step-import, the rest of
  sweep, the slow set beyond the rosters, mesh budget, python, viewer, the analysis directory's
  decision recorder (none of its patches applies to the merge base: `git apply --check` fails on
  `dihedral.rs:914` for all five), and any curved-edge body (see C5/C8).

Read: CLAUDE.md, `docs/prompts/reviewer-style-lane.md`, the PR body, the row, the geom-core
README's float-rounding text as PR 7948 changes it (the diff), `reach.rs`, `wedge_reach.rs` in
full, the unit's diff in `dihedral.rs`, `certify.rs`, `edge_wedge.rs`, `join.rs`, `reduce.rs`,
`slit.rs`, `pcurves/decision.rs`, `pcurves/site.rs`, `cover.rs`, `euler.rs`, `attach.rs`,
`combine.rs`, `validate.rs`, `rules.rs`, the four rows, the gate pin files, and
`attribution.md`, `m-a.md`, `recount.md`'s head in the analysis directory.

## The nine decisions: what each claims, what each bound bounds, what moved

What the two bounds bound, at every door. **Below**: the farthest of the two faces' stored
boundary vertices and the carrier's two ends from the carrier's middle point over the span
(`wedge_reach::reach_over`, `wedge_reach.rs:126`). It is a lower bound on the faces' far distance
**from that point**, and only where those points lie on the faces as the door leaves them. It is
not a bound on any point's distance from the line a turn is about. **Above**: the farthest of the
faces' covers and the edge's own cover over the span, from the same middle point
(`EdgeReach::above`, `wedge_reach.rs:397`), capped by the curvature arms where the reading folds
(`ReachBounds::folded`). It is an upper bound on the same far distance where the covers hold the
faces. Neither is a stand-off lever in PR 7948's sense. On the merge base the lever was the
**below** value alone (`git show 82e3e4aff6:crates/topo/src/wedge_reach.rs`: "the reach is not yet
read off the faces' covers"), so head's bound from below equals the merge base's lever.

| decision | margin | definite sign acted on as | Zero acted on as | unit vs merge base |
|---|---|---|---|---|
| dihedral wedge (`dihedral.rs:1110`) | `sin θ · l` | Transverse: apart (the faces leave each other past the band) | Smooth: every point within the band | signs identical; Zero refused where above reads a sign or is missing |
| second order (`dihedral.rs:1314`) | `κ_rel · l²/2` | jet-determinate: apart | under-determined (osculating): every point | same |
| tube margin (`dihedral.rs:1466`) | `(κ_min − drift) · l²/2` | separated over the span: apart | not separated | same |
| material pairing (`dihedral.rs:2458`) | `cos · l` | aligned / opposed | Perpendicular, which `pairing()` refuses: a Zero is never served | only the refusal's row changes |
| rim face opposed (`join.rs:1234`) | `cos · l` | Negative: opposed; Positive: not | **not opposed**, as Positive | same as dihedral |
| touching sheets part (`reduce.rs:4510`) | `into_x·into_y · l` at the farther reach | Negative: part; Positive: not | **do not part**, as Positive | same |
| rider wall side (`slit.rs:2546`) | `into·floor · l` | inside / outside | tangent: read the bend across | same |
| rider wall bend across (`slit.rs:2536`) | `Δκ · l²/2` | Negative: not inside; Positive: inside (flat floor) | coplanar gate at below (`decide_nonzero`) | same |
| singular-set turn, its mark (`decision.rs:390`) | branch at `gap · l`; mark `(gap − mark) · l` | the branch k | OnMark stop, read downstream | same |

**Newly served: none, by construction and by sample.** A definite sign at below is the merge
base's (same length, same margin); a Zero is served only where below already read Zero, which the
merge base served. Every difference is a refusal the merge base did not make. **False verdicts
the merge base served alike**: every definite sign in the table is levered at a far distance from
the edge's middle, which counts a face's run along the edge; by PR 7948's text a definite sign
(apart) needs the point's distance from the line. That is NOTE N1 below, demonstrated on the
strip, on `work/oneround/a-definite-sign-over-a-face-is-levered-past-its-displacement-arm.md`.

## Findings

### MINOR

**m1. The PR body's (and the brief's) premise about the merge base is wrong: the merge base levered
at the points alone, not at "a fold of the faces' points and their covers".** DEMONSTRATED, sure.
The PR body: "That length was `wedge_reach`'s single `Lever`, a fold of the faces' points and their
covers." At `82e3e4aff6`, `wedge_reach` returns `reach_over(carrier, span, face vertices)` and its
module doc says the reach "is not yet read off the faces' covers". The fold of points into covers
was the unit's own intermediate state (`57b605a8c` "the points bound the reach from above too",
`5aa4c79b7`). Consequences: (a) the bound from below is the merge base's lever exactly, so the
unit can only refuse more, which is the most useful fact about it and the body does not say it;
(b) "the two classes that refused only for a missing bound from above" (pole cap, contact-edge
corpus) refused on the unit's earlier commits, not on main: on main both were served at the points
lever, so "fixed" means "no longer refused by this unit's own earlier step"; (c) the acceptance's
question "does any verdict move" reduces to "which Zeros does the unit now refuse", which a cheaper
instrument than the chain answers.

**m2. The topo recourse roster's violation list is not identical on head and merge base: the unit
adds one, masked by the earlier red.** DEMONSTRATED, sure. With the first-violation panic in
`names_have_doors` turned into a print, `roster_violations` on head reports
`a site names the const NAME, not declared a carrier: pcurves/decision.rs: NAME`
(`turn_at_reach`'s `const NAME: &str = "pcurve_singular_turn"`, `pcurves/decision.rs:393`), absent
on the merge base. Every other line is the same set on both (`review-r2/roster-violations-*.txt`;
17 lines merge base, 18 head; the geom-brep list identical). On the hosted run the test panicked
at `edge_join_far_a_turn_on` before reaching this check, so "identical lists" compared two first
lines. The decision's name is then read by no roster.

**m3. The rebased run's stale point is on no row, and the row the body points at says the
opposite.** BY-INSPECTION, sure. The body: "The rebased run's moving vertex is the same shape at a
third door." `work/oneround/two-doors-read-a-bound-from-below-off-a-boundary-that-is-not-yet-on-its-face.md`
(not touched by the unit) says of the rebased run that "the points are what the door holds, and the
bound from below is good". At `euler.rs:4034` the door reads `wedge_reach_unfinished` over the body
before the move: in a fan `mev` (`euler.rs:2518`) a face strictly inside the fan loses the old
vertex, yet the old point is still read into that face's bound from below. A disclosed gap with no
schedule (style Q6). `certify_edge_spec` (`euler.rs:3778`) has the same shape for a chord or strut
dividing a face: the undivided face's vertices are read for faces the door is about to cut. Not
built through a public door: I found no public op that reaches `certify_rebased_run` with a
definite reading whose lever the stale point alone sets. Head and merge base decide alike there
(the same below).

**m4. The backstop absorbs what its own test calls a kernel defect.** BY-INSPECTION, likely.
`checked_above` (`reach.rs:191`) drops a cover read short of the points and counts it; the Zero is
then refused on the decision's own row as `SizedPass::NonZero`, the refusal an input in band gets.
`a_finished_body_reads_no_cover_short_of_its_points` says a count "is a cover that does not hold its
face, a defect at that cover's source". `docs/DESIGN.md` `[loud-failure]`: "a bug panics, as early
as it is detectable". At rest the drop is a kernel bug reported as an input refusal naming the
wrong check; mid-construction the doors that know their faces are stale already read
`below_only` and never reach the check. The process-wide `AtomicU64` exists only for tests to read
(`[simple.checks]`), and it goes red only on the three bodies that one sweep test finishes; no
other test reads it. The direction is safe (a sign is unaffected, a Zero refused); the kind is not.

**m5. The body's two lists of readers outside the door are hand-written and incomplete; one listed
"definite-only gate" acts on its Zero.** BY-INSPECTION, sure. Not in either list, each reading a
reach's bound from below with no door: `MATERIAL_CUSP_SIDE` at `station.arm`
(`edge_wedge.rs:558`, a nonzero gate); `GRADIENT_ALIGNMENT_LEVER` (`dihedral.rs:2469`);
`tangent_normal_parallel` in `named_by_parallelism` (`certify.rs:4436`, a definite sign at below
renames the certificate's refusal); the seam's `dihedral_arm` on the folded `lo`
(`dihedral.rs:976`); the quoting in `pairing_at_wedge` (`dihedral.rs:2502`); and `SecondOrder.arm`,
`JetStation.arm` handed out as the bound from below (`dihedral.rs:1305`, `1527`). Listed but not
definite-only: `splitting::rules::enters_material` (`rules.rs:572-579`) takes
`EntersMaterial::Tangent`, a Zero at the bound from below, as `Ok(None)` ("it reads as smooth"),
with no bound from above read. Its comment says only rounding lands there, which may be true; the
claim "a Zero is refused whichever bound reads it" is not. Nothing enforces "every reading levered
at a reach goes through the door": `ReachBounds::below()` is `pub` and returns a bare `Lever`. This
is the style lane's trap: a unit closing an unguarded-reader class whose census is hand-written.

**m6. The sym11 re-pin carries main's red, and its account is not traced.** BY-INSPECTION, likely.
`PAST_THE_CEILING` (`sym11_exact_channel_rows.rs:94-96`) re-pins the link's frozen ceiling at 987,
absorbing main's own +13 overrun (669 against 656) whose row,
`work/green/main-red-sym11s-link-freezes-669-forms-against-a-ceiling-of-656.md`, is left with
nothing to red on: once this lands, main's red is gone without its account. Separately, the
attribution "the rises are the Zeros asked again at the bound from above" is partly wrong by
inspection: `turn_at_reach` (`decision.rs:396` then `410`) decides a mark's Zero at the bound from
below twice, once in `period.decide` and again inside `decide_at_reach`, so part of the symbolic
rise is a second reading at the bound from below, not at the bound from above. The frozen ceiling
nearly doubles on the bracket (374 to 687) for +14 proved decisions. That fits cover reads
freezing forms better than "walks of those Zeros", and was not traced. Same for `m10_9`: the 16
added decisions are column arithmetic (which checks: 1318−1262 = 56), not a trace; I did not run
editor-core, so this is unverified, not refuted.

**m7. Nothing but the door's own unit tests sees what the unit changes.** DEMONSTRATED, sure.
Mutant M-a (C14) reverts the door to one reading for every Zero, so a Zero at the bound from
below stands whatever the bound from above reads or whether there is one. That is the whole of the
unit's behavioural change against the merge base (m1). On geom-brep and topo (`ci`, 1e-9, 7086
tests) and the sweep selection (19 tests) it reddens exactly the two synthetic rows in
`reach.rs`'s tests, which call the door with `fixture_lever`s and a counting `ReadAbove`. No test
builds a body whose reading straddles the band between the bounds, or whose door refuses a Zero
for want of a bound from above. The new pole-cap test and the corpus pass under M-a. The row
`the-unfinished-reach-doors-…` owns the three doors' share of this. The straddle on a real body,
and the missing-above refusal at the uncovered doors (`certify_edge_spec` on a seed, m-a.md's 1.4M
reads), have no row.

### NOTE

**N1. The strip: a definite sign levered at 50·θ on a face that stands θ·1 off, served alike by
head and merge base.** DEMONSTRATED, sure. A prism over A(0,0) B(1,0) C(2,θ) D(2,3) E(0,3),
extruded 100 along z (`r2_strip_probe`). The hinge is the vertical edge at B; each strip face is
100 × 1, turned by θ, and no point of either stands more than θ·1 off the other's plane. With θ =
4·escalate/50: at ε = 1e-9, θ = 8e-10, under the zero band; at 1e-12, θ = 8e-13. Both trees read
the reach 50.009999… (head: below = above = 50.009999…). `topo::edge_wedge` returns
`Crease { Convex, margin 4.0008e-8 }` (1e-9) and `4.0008e-11` (1e-12) on both, and the finish
passes on both. By PR 7948's text that definite sign is false of the faces. It belongs to
`a-definite-sign-over-a-face-is-levered-past-its-displacement-arm`; it is step 2's, not this
unit's. The curved edge was not built (see C8).

**N2. A refusal of the pole turn that the cut builds around.** BY-INSPECTION, unsure. The new test
`the_turn_at_the_pole_is_served_on_the_mark_at_both_bounds` reads the refusal off the escalation
log "because the cut builds either way". A refused decision that something else answers past is
the `[loud-failure]` "fallback that answers where a method declined" shape. It predates the unit,
and the test is right to read the log. Worth a look by whoever owns the pole cap.

**N3. The analysis directory forces every CI run of this PR to the `all` tier.**
DEMONSTRATED, sure. `ci-filter.py --base <merge base>`: "falling back to TIER=all: workspace-level
or unrecognised path: analysis/oneround/turn-lever/door-interior.patch", so every push runs both
shards of the whole workspace plus 1e-6 and 1e-12 everywhere (`EPS_EXTRA=all()`). The five
`.patch` files (≈330 KB) are what trips it.

**N4. The Zero's lever is from the middle while its datum is read at each station.** BY-INSPECTION,
unsure. The dihedral's normals are read at stations `p` along the edge, and the reach at the
carrier's middle. For a straight edge the distance from the line is at most the distance from any
point on it, so the bound from above still bounds it. For a curved edge the middle is off the tangent
line at `p`. This is the parked curved-edge row's, and the unit tightens it (a Zero now needs the
cover), so no new exposure.

## The claims

**C1. One door.** Holds for the nine, with no caller picking a bound and no fold across the two
bounds (`least`, `Farther`, `Nearer` combine like bounds of two reaches, not a below into an
above). Readings levered at a wedge's reach outside the door: m5's list. `ReachBounds::exact` via
`From<Lever>` (`reach.rs:70`) lets any caller hand the door a one-reading reach; on this head only
fixtures, `decide_plain_joint` (`decision.rs:1945`, a test-only plain joint at an arbitrary unit arm) and
`normals_alignment`'s non-reach callers use it (BY-INSPECTION, likely).

**C2. Monotonicity.** Holds for all nine by their forms: `x·l` (dihedral, pairing, rim, sheets,
rider side, mark), `x·l²/2` (second order, tube, bend across); the fold `min(l, arm)` is monotone;
the branch decision at the mark is a set of `(gap − mark_k)·l` margins. No reading exists that is
definite at below and other at a length between; I built none. The precondition is unguarded
(`reach.rs:210`, a doc sentence), so a tenth caller with a non-monotone margin would get a wrong
definite sign silently.

**C3.** Convexity, the arm gate, `coplanar_wall_inside`, `gap_orientation` and `arm_of` refuse
a Zero or pass only a sign used for its side. `enters_material` does not (m5).

**C4. The typed missing bound from above.** For `certify_edge_spec`: both lanes (`face_cover` and
`face_cover_unlifted`) go through `face_cover_in`, whose first act refuses a pending slot
(`cover.rs:370`), so the removed check was redundant on every path (BY-INSPECTION, sure). But
`m-a.md` measures the door's real case as a placeholder NURBS seed (1.4M reads), not a pending
slot: its cover refuses for that reason, and that is a different reason from the one the body
gives. The three unfinished doors: the type is observed by no behaviour (the row says so). The case it
guards exists in principle: at `set_face_surfaces_certifying` an offset that grows the face leaves
the stale boundary's hull short of the new face, and the backstop cannot see it because below is
read off the same stale boundary. Not built.

**C5.** See m3 and N1. Head and merge base decide alike at every stale door, since below is the
merge base's lever.

**C6.** See m4.

**C7. `minted_face_cover`.** Sound for each kind by the ruling argument: a compact face on a plane,
a cylinder or a cone lies on ruling segments whose ends are on its boundary, or at a cone's apex
(`cover.rs:1364`). That covers a plane face with a hole, a cylinder face that is not two full rims,
and a cone face with or without its apex. The sphere and torus covers are the whole surface: for a
cap of chord c on a sphere of radius R the bound from above is about 2R against a bound from below
of about c, so it refuses every Zero that is not on the mark at 2R. The pole cap's gap is exactly
on the mark, so it holds. The new test can go red (the author's mutant kills it). Passes on head at
1e-6, 1e-9, 1e-12 (executed).

**C8. The contact-edge corpus.** On head all 19 selected sweep tests pass at three ε (executed).
`attribution.md` §4 (the unit's own earlier analysis) attributes 12 of
`every_contact_edge_on_the_corpus_is_jet_determinate`'s must-carry reads to "a placeholder NURBS
face, uncovered". The final report says that was the G2 instrument keying two readings together.
The analysis directory carries no write-up of the correction, so the record still says the
opposite of the body. Since the merge base served those reads at the points lever and the head's
bound from below is the same, "served at both bounds" is not a fix against main (m1).

**C9. Cost.** A 2048-sided prism's finish (tier 3 included), both trees, under load: head 0.72 /
0.72 s, merge base 0.72 / 0.65 s (`review-r2/timing.log`). Every edge is a definite corner, so no
cover is read: this measures the eager points, not a first ask. I have no Zero-heavy body timed.
"Once per face per reader" is true per reader. Many doors make a fresh reader per call
(`wedge_reach`, `edge_wedge_reach`: join, reduce ×2, slit, `rules.rs:547`, attach's re-description
paths, `edge_wedge`, `edge_wedge_read`), and the pcurves walks make one per walk. `TurnReach::of`
(`decision.rs:232`) reads the bound from above eagerly, contrary to "covers on first ask".

**C10.** On head, `validate::decide_at_lever` reads both bounds always and serves only agreement.
`geom_brep::decide_at_reach` reads above only on a Zero below. For a margin monotone in the lever
they serve the same verdicts and the second is the first with a lazy second read. They differ
(a) in the escalation log, since the eager door records a reading at above for every definite
sign, and (b) on a non-monotone margin, where the eager door refuses a disagreement and the lazy
door serves the sign at below. `decide_at_lever`'s doc says "a margin that grows with the length
… is never read from one end alone" (`validate.rs:557-562`); the new door's says it is.
Callers: `validate` (departures, `validate.rs:9412`) and `boolean/fate.rs` use the eager door;
the nine use the lazy one. Once PR 7942 lands too, `geom_brep` holds `decide_at_lever` (eager, with
a gap) over `LeverBounds` and `decide_at_reach` (lazy) over `ReachBounds`, and two types named
`EdgeReach` (`geom_brep::EdgeReach<T>`, a reach from a point with its gap;
`topo::wedge_reach::EdgeReach`, a wedge's reach). That is one concept spelled twice in one crate.

**C11.** `one_record::dihedral_across` goes through the door (`edge_wedge_read`). The census's
line-wedge reads (`census.rs:4879`, `Lever::unsourced(w.arm)`; `census.rs:5618`) and the operand
gate (`reduce.rs:755`, the edge's own cover) read their levers from other sources, beside the door,
unchanged by the unit. `contact_verify` (`contact_verify.rs:341`, `613`) levers at the edge's own
extent and acts on a Zero as normal independence. None of them is a tenth decision levered at a
wedge's reach.

**C12.** See m6. Not executed.

**C13. Acceptance sample.** geom-brep + topo, `ci` profile: 1e-9 head 7086 tests and merge base
7077, both 1 FAIL (`solid_contain::partial_rows::a_trimmable_cones_generator_rung_…`, fixed on main
since by PR 7968). 1e-12: the same. Compared by name, the only differences are the unit's 9 new
tests, all passing. No test moves. Not per decision (no recorder applied). The first pair of runs left `CAD_FUZZ_SEED` unset (a per-process seed);
on the orchestrator's note I re-ran all four with `CAD_FUZZ_SEED=0x5eed` on both sides: the same
result at both ε (head 7085/7086 pass, merge base 7076/7077, the same one red, only the 9 new tests
differ). Outcomes only, so the seed matters less here than for decision counts, but the seeded pair
is the one to cite.

**C14. Mutants.** I re-planted none of the author's; I planted one of my own, M-a: in
`decide_at_reach_read`, a Zero at the bound from below returns at once with the bound from below as
its bound from above. That puts the merge base's semantics back for every Zero, the
missing-above doors included (patch: four lines after `reach.rs:234`). It was run on geom-brep +
topo (`ci`, 1e-9) and on the sweep selection of C8 (contact-edge corpus, pole cap, backstop).
Killed only by `reach::tests::a_zero_stands_only_where_the_bound_from_above_reads_zero_too` and
`reach::tests::with_no_bound_from_above_a_definite_sign_stands_and_a_zero_is_refused`, and nothing
else: 7083 of 7086 pass, the third failure being the pre-existing `solid_contain` red, and all 19
sweep tests pass (m7). It subsumes the author's "Zero served from below only" and the three
unfinished doors' mutants, and it agrees with m1: the pole cap and the corpus pass on the merge
base's semantics. I did not get to mutants on C2 (no non-monotone margin exists among the nine to
plant against) or C5 (no public door reaches a stale point alone).

**C15.** Pins: `lever-doors` 1→0 and `from-f64` checked against the code; the four readers'
`refuses` is right, since the cover is read only on a Zero and a looser cover only straddles. The
`the-unfinished-reach-doors…` row says what its text says; it lacks `priority`, `cost` and `refs`
front matter, which the lint does not require. Left without a row: m3's third door; the
`cone_pair_search` hang (disclosed, no seed).

**C16.** See "What I executed". The filter selects the `all` tier (N3), so hosted CI runs the
whole workspace; my sample covers geom-brep and topo only.

## Style

Questions exercised: Q1 (C10's two doors and two `EdgeReach`es; `TurnReach` beside `ReachBounds`),
Q2 (comments defending the door), Q3 (can the tests go red), Q4 (premises cited: the row of m3,
`decide_at_lever`'s doc), Q5 (`wedge_reach.rs` module doc against its contents), Q6 (m3, m6), Q7,
Q8 (`wedge_reach.rs` and `reach.rs` read end to end).

- **S1** `pcurves/decision.rs:216-262`: `TurnReach` is a second bounds type (below, `Option`
  above) beside `ReachBounds`, read eagerly, with `Nearer` re-implementing `ReadAbove`. A third
  spelling of "a reach between two bounds" in two crates. likely.
- **S2** `pcurves/decision.rs:396-417`: `turn_at_reach` decides the mark's Zero at the bound from
  below twice (once in `period.decide`, once in `decide_at_reach`), so the log holds two readings
  of one decision. sure.
- **S3** `reach.rs:70`: `From<Lever<T>> for ReachBounds` makes an exact one-reading reach the
  silent default of `.into()`; about forty test sites and `normals_alignment` use it. A caller
  holding a wedge's bound from below can hand it to the door as exact, and nothing distinguishes
  that call. likely.
- **S4** `reach.rs:143-155`: `least` keeps `self`'s way of reading above and drops `other`'s. If
  `self` is `Exact` the result answers a Zero from below for both. No caller on this head mixes kinds,
  so it is unexercised. unsure.
- **S5** `wedge_reach.rs:1-48`: the module doc defends the two-sided rule at length, cites the
  README text that is not on this branch (it is on PR 7619), and still says "Tier 3's check 4,
  certification … pass it to `folded_lever_arm`" from before the door. It postdates the code it
  explains. likely.
- **S6** `reach.rs:210`: "`margin` grows with the length it is levered at" is a sentence that
  makes the door correct, with nothing to enforce it. Q2's "asserts an invariant nothing
  enforces". sure.
- **S7** `wedge_reach.rs:563`: `the_unfinished_doors_read_their_reaches_unfinished` is a source
  grep that stands in for behaviour (the row admits it). A test that reads spelling. sure.
- **S8** `reach.rs` tests use `DIHEDRAL_WEDGE` as the row for every case. The door's straddle and
  missing-above rows are pinned only through that one name, so a door that mixed up `names.0` and
  `names.1` for another decision passes. unsure.
- **S9** `rules.rs:570-579`: the comment says "Entering passes only a definite sign" two lines above a
  match that serves its Zero (m5). sure.
- **S10** The PR body is long and argues each step; by the stance, mild evidence. The correction
  of C8 lives only in the body, and the analysis directory still records the earlier reading.

Ratings:
- idiom/structure **3**: one clean door with a lazy read, at the cost of a second bounds type
  (`TurnReach`), a third once the sibling lands, an `Exact` default via `From`, and an unguarded
  `below()`.
- test quality **2**: the door's unit tests pin its rule, but they are the only thing M-a
  reddens (m7); the unfinished doors are pinned by a source grep, the backstop by a three-body
  counter, and the new pole-cap test passes on the merge base's semantics.
- doc/comment honesty **2**: the body's premise about main (m1), "identical lists" (m2), the row
  that contradicts the body (m3), "a Zero is refused whichever bound reads it" (m5), the frozen
  ceiling's account (m6).

Counts and what each is judged against: test counts against the other tree's run of the same
profile and ε; roster lists against the merge base's list; the strip's margins against the band
the run reports; timings against the other tree's same probe on the same box, in the same minute.
