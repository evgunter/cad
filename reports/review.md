# Review report: PR 10043 at frozen head `ca9bd9c3755` (base `35139514a20`)

**Verdict: NOT-MERGEABLE-AS-IS.** One MAJOR: loops of two arcs nowhere wider than ε, which main refuses as `SliverLoop`, validate at the head. The sign change itself held up under everything I threw at it.

Review row pushed: branch `scalar/review-profile-width`, commit `e2de4e969` (no trailers), `crates/profile/tests/two_arcs_beside_a_shallow_crossing.rs`, red at the head.

## Findings

**1. MAJOR, DEMONSTRATED (sure). Two arcs within ε of each other beside a shallow crossing validate.** `run_together` is asked only in `arc_arc`'s internal-clearance-`Zero` arm (`crates/profile/src/seg.rs`, the `Sign::Zero` arm, the call after `contacts = match chord`). Circles that read as a *proper secant* (internal clearance past Kε) but cross at a shallow angle also stay within ε for a long way: two unit circles `d` apart cross at an angle of `d` radians and stay within ε for `ε/d` either side of each crossing (0.04 m at d = 20ε, i.e. 4·10⁷ε). A two-arc loop with one corner at the crossing, or both corners on one side of it, reads only shared-vertex touches, which are discounted, and then the sign alone validates it.
- Row: 12, 20, 50, 200ε apart, widest 0.3ε and 0.8ε, over 1.5 mm to 67 mm: all `Ok` at `f64` and `Interval`.
- Differential fuzz, ε = 1e-9, 72,000 loops in six families, same seeds on main and head: **431 loops whose widest point (Hausdorff, sampled) is under ε go `SliverLoop` on main → valid at head** (312 equal-radius, 119 near-concentric with g ≈ d). Main validates none under ε.
- Downstream these are stopped only by accident: extrude refuses at a wall-join band or as "not a finished body: faces meet badly at an edge", revolve likewise. Nothing names the sliver.
- So the PR body's "3,000,000 thin loops… none under ε validates" is false for a family it did not draw, and the README/`validate.rs` sentences in finding 6 are untrue. The mean width was covering a second gap, not one.
- Class: any pair whose carriers stay within ε over a long stretch without being "internally tangent to within ε". I checked external tangency by algebra (the arcs' own bows fall under ε there, so they do not build) and did not find a line–arc instance; the secant arm is the open one.

**2. MINOR, DEMONSTRATED (sure). A definite `NonSimple` became an escalation.** 189 of 12,000 cusp loops (arc, arc back along a near-equal circle, line home): main `NonSimple Crossing` at pair (1,2); head `Escalated circle_side` at pair (0,1), because `run_together` reads the far end in band before the later pair's definite crossing is reached. Still refused, but the recourse now says to tighten the tolerance on a loop that crosses itself. Not in the body's "What moved".

**3. MINOR, DEMONSTRATED for the message, BY-INSPECTION for the ending (likely). Loops 10–15ε thin build, then every Boolean on them ends as a defect.** Lens gap 10.5/12/14.5ε, arc-and-chord bow 10.5/14ε and a 15ε square: extrude OK, revolve OK, then union and subtract against a block refuse "which way a ring run of the section winds is undecided: margin 7.0e-9 lies inside the ambiguity band", with no recourse. That is `SelfCheck::RingWinding`, which `crates/topo/src/boolean/refusal_routes.rs` (`BooleanDecision::SelfCheck(SelfCheck::RingWinding)`) maps to `Ending::Defect`. The margin is 2A/P again (the census's kind A, `ring_run_ccw`). Main gave these authors a profile-level escalation with a sized recourse; the head gives a kernel-defect ending two operations later. At 40ε all pass. Owes a scheduled follow-up naming this site as now reachable from valid input.

**4. MINOR, DEMONSTRATED (likely). The 15ε square, partially revolved, refuses as "the revolved body is not a finished body: which side of a solid's faces its material lies on cannot be read: 6 of the 6 rays aimed at its faces read nothing".** Full revolve and extrude are fine. Much worse to read than main's `loop_orientation` escalation.

**5. MINOR, BY-INSPECTION (likely). `SliverLoop`'s third recourse is false.** "…or loosen the tolerance": the PR's own row `a_loop_whose_coordinates_state_no_area_refuses` asserts that at a looser ε the same loop is `NonSimple`. A loop whose stored area is exactly zero validates at no tolerance; only redrawing helps. Keeping it a typed error rather than `unreachable!` is right.

**6. MINOR, BY-INSPECTION (sure). Prose that finding 1 makes untrue.** `crates/profile/README.md` new bullet ("Two segments that meet at two places and stay within ε of each other between them are an overlap, whether the two places are the loop's corners or not"; also "segments" where the code reads two arcs on near-tangent carriers only); `validate.rs` module doc ("How thin a loop may be is the simplicity pass's question alone. Two segments within ε of each other away from their shared vertex refuse there"); `arc_arc`'s doc paragraph on `run_together`.

**7. NOTE, BY-INSPECTION (likely). The quarter-turn step needs K > 5.** `run_together`'s doc: "The identity margin is past Kε, so d is past Kε/2 and those points stand less than a quarter turn either side". From identity > Kε and |g| ≤ ε, d ≥ (K−1)ε/2, and 1−cos φ ≤ 2ε/d < 1 only when K > 5. DESIGN admits K > 2 and the door any K > 1. At K = 2.5 (d = 1.98ε, g = 0.99ε) two corners sit past a quarter turn, `midway` projects to the far side, and a crescent 2.97ε wide there would read `Overlap`. True at the default K = 10; nothing pins the dependence. Not executed.

**8. NOTE, DEMONSTRATED (sure). Other unlisted moves, all refusal-to-refusal:** `path_junction_turn` escalation → `Overlap` (399 lenses under ε; an improvement), `TangentialContact` → `Overlap` (3), `Touch` → `Overlap` on three-segment loops (1,367), `line_span`/`carrier_line_circle` → `circle_side` (131).

## Claims

1. **Held at K = 10** (algebra checked: the gap is exactly monotone in |φ|; midway lands on the minor arc inside the zone); see finding 7 for K ≤ 5.
2. **Falsified.** Finding 1.
3. **Held in my sample.** 72,000 loops: no loop main validates refuses or escalates at head, including discs cut into a tiny arc and the rest on circles 3–60ε apart, near-full-turn arcs, near-concentric pairs of any way round, and smooth joints of near-equal radii.
4. **Held by inspection.** An answer needs both ends decided on both arcs and the midpoint strictly inside both, so no in-band rung can contradict it, and what it supersedes is another refusal. `Boundary`/`None` passing and a poisoned reading refusing are right. Mutants M1–M3 below are red.
5. **Held in my sample.** 30,000 loops at each of ε = 1e-12 and 1e-9, chords 0.1 m to 10³ m placed anywhere in ±10³ m, lens gaps 10–14ε with bulges 1e-5 to 1, and thin many-cornered strips started from a random vertex: 15,497 and 17,067 validate, **0 run the wrong way**, 0 disagree with `Interval` on orientation. By algebra the worst case (near-semicircles of radius 10³ m at 1e-12) leaves roughly 60 ulps of margin on the difference, so it holds at the box and not far past it, which matches the author's 10⁴ m.
6. **Held in my sample**: no loop valid at `f64` refused at `Interval` by `loop_orientation` (the `Interval` splits I saw are all at arc construction and are main's). Not settled: the `SliverLoop` row is asserted at `f64` only; at `Interval` an exactly-zero area cannot read `Zero` under `enclosure_sign`, so it should escalate there instead. I did not run it.
7. **Partly falsified.** No panic and no invalid body. Findings 3 and 4.
8. **Not falsified.** No line–arc instance found by fuzz families C and E or by algebra; I did not search three-segment chains beyond those.
9. **Doc true, message partly false** (finding 5). Typed error is right.
10. **Falsified in part.** Findings 1, 2, 8. `rejections.rs` rows are as described; no other row was loosened.
11. **Held.** Four new mutants, all red: same-arc pairs dropped (1 row), cross pairs dropped (2 rows), midpoint read on one span only (1 row, the disc), arc term dropped from the area (14+ rows).
12. **Falsified for the first bullet** (finding 6); the second says what the code does. Neither changes a ratified decision.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 partly (I read `arc_arc`, `candidates`, `end_in_stretch`, `end_touches`, `touches`, `loop_orientation` and their docs in full; not the rest of `validate.rs`).

- **★ Q1/Q4, `seg.rs` `arc_arc` secant closure and `run_together` (sure).** The comment in the neighbouring arm, "The carriers stay within ε between the crossings, so an end there is on both", states `run_together`'s premise for a branch that never asks it. "Within ε between two places" now lives in three partial forms (`end_in_stretch`, `end_touches`, `run_together`), each on its own arm. Finding 1 is what falls between them; I would expect one more such arm.
- **★ Q6, PR body fuzz tables (sure).** 2M, 3M and 2.7M-draw claims rest on uncommitted scratch code. The committed register is 4,000 draws of one family (lenses over a chord), in which internal clearance equals the gap by construction, so it cannot reach finding 1. Nothing goes red if the numbers stop being true.
- **★ Q2, `run_together` doc (likely).** About thirty lines of proof for forty of code, written with the code, and it carries an unenforced premise (K, finding 7). "Why the ends are enough" argues only for the arm it is called from.
- **Q4, `gate.rs` `LoopOrientation` (likely).** Still `Lever(COINCIDENCE_RECOURSE)`. `Band::enclosure_sign`'s doc says no recourse offers to tighten below a margin read against it, so an `Interval` escalation here would print a tolerance recourse that cannot help. Not executed.
- **Q5, `ProfileError::SliverLoop` (likely).** The name, the `sliver_loop` tag in `pncad-py/src/tags.rs` and the editor-core witness still say "sliver"; the meaning is now "coordinates cannot state an area".
- **Q7, `pair_contacts` (likely).** Takes `&[SharedEnds]` and immediately turns it back into an `Option` for `line_line` with `[one] => Some`. Two spellings of "which ends are shared" one call apart.
- **Q3, `a_loop_whose_coordinates_state_no_area_refuses` (likely).** Pins `SliverLoop` only when the run's ε is 1e-12; at the default it asserts a different refusal, so the variant is unpinned in the default run.
- **Q3, `no_two_arcs_within_eps_of_each_other_bound_a_loop` (sure).** Its name claims all two-arc loops; its draws are one family. See finding 1.
- **Q4, `validate.rs` module doc table row for `loop_orientation` (unsure).** "none: no length is claimed" sits in a column headed as levers; reads oddly beside the K-lint exclusions described just below, and I did not check the lint still agrees.
- **Q6, deviation (sure).** `SliverLoop` kept rather than removed: better than the brief. The Boolean site in finding 3 is disclosed only as "other sites wait"; it is on the census, but nothing says it is now reachable from valid profiles.

## Executed

- Built the head in `/home/user/review-target`; PR rows `a_thin_loop_*` 8/8 green; profile suite under each mutant 867 run, only the expected rows plus main's `raw_door_census` red.
- Probe 1: shallow-crossing two-arc loops (the pushed row).
- Differential fuzz, main vs head, 12,000 draws × 6 families at ε = 1e-9, each at `f64` and `Interval`, with a sampled-geometry oracle for width and far-end distance.
- Large-scale orientation fuzz at the head, 30,000 draws at 1e-12 and at 1e-9.
- Downstream: 13 loops through extrude, union and subtract with a block, full and partial revolve, under `catch_unwind`.
- Mutants M1–M4.
- **A hazard I hit:** sharing one target directory between a main worktree and the head let main's `profile` library be linked into the head's test binary once. I caught it because the PR's own rows went red, rebuilt, and re-ran the large-scale fuzz. Every head result above is from before main was built or after the forced rebuild.

**Not executed:** ε = 1e-6 and 1e-12 for the differential fuzz; the profile slow set unmutated; dependents' suites; fmt/clippy/gates; the author's seven mutants; K other than 10; `Interval` on the `SliverLoop` row; three-segment line–arc chains beyond families C and E.

## Deviations

- `SliverLoop` kept as a typed error: better than the brief.
- Silent: the guard covers one arm of `arc_arc`, while the README and module doc state it for all pairs. Owes the fix in finding 1 before the sign can stand alone.
- Silent: the Boolean ring-winding defect ending is newly reachable (finding 3). Owes a tracker row or a line on the unit's row.
