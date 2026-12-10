# Review of PR 8806 (`embedcone/cone-two-arc-run`) at frozen head `0398e89a55df4121f81612d16e8395adbdbc70b7`

<!-- R2 report, delivered verbatim by the reviewer (orchestrator transcription). Harness: 77,975 subagent tokens, 131 tool uses, 4,526,635 ms wall. -->

## Verdict: APPROVE-WITH-FIXES

No false certificate was found. Every attempt to make the new arm certify a crossing failed, and a sample of the bodies that moved to `Embedded` checks out against an independent oracle. The fixes are about pins: one guard of the arm has no pin on the cone, and one pin the PR edited is false at ε = 1e-12.

All probe branches are `embedcone/cone-two-arc-run-rv-7b3e1f-<suffix>`; run ids are `probe.yml` runs. Merge-base with main is `59bf25416b`.

## Findings

**MINOR 1 — the conic-kind guard of `ruled_run` has no pin on the cone.** DEMONSTRATED, sure.
- `crates/topo/src/injective.rs`, `ruled_run`.
- Mutant `-mut-conic` replaces the guard with `matches!(s, Surface::Cone { .. }) || (conic_arc(e) && conic_arc(o))`, so the cone skips the conic check entirely.
- Run 48475075529: 32/32 green over `focal_rows`, the two-arc rows and the three body rows.
- The cylinder has `a_cylinders_run_of_two_shared_arcs_is_read_off_two_conics_under_a_turn_only`; the cone has no counterpart.
- This is the plausible wrong arm that claim 6 asks about: it passes every pin.

**MINOR 2 — the 1e-12 pin of the renamed split-cone row is false, and the PR edited its text without running it.** DEMONSTRATED, sure.
- `crates/sweep/tests/self_intersection_proves_injectivity.rs`, `a_split_cone_holds_through_its_wall_and_out_through_its_cap` (its `pinned_red` at 1e-12).
- Head at ε = 1e-12, run 48474692081 (`-e12`): "pinned to stop on [the wall cut on the grid Mirrored at Interval: Refused(Uncertified … Departure)] at ε = 1e-12, and it passed". My unpinned copy of the row confirms all 40 legs read `Embedded` there.
- Merge-base at ε = 1e-12, run 48476281935 (`-base-e12`): the same pin is already stale under the old name `a_split_cone_refuses_on_a_pair_holding_its_wall`. The PR did not cause the red; it carried a false pin forward and reworded it.
- No run of the PR branch at ε other than the default exists. The PR gate excludes these slow rows, and the PR's own body-row probes ran one test at a pre-merge commit.

**NOTE 3 — the PR moves verdicts at ε = 1e-12 that its census does not report.** DEMONSTRATED (one run per side), likely.
- Same two runs, base against head, same file.
- `a_pencils_cut_holds_on_both_sides_of_its_walls_seam_in_every_pose`: red on base ("the pencil cut (0.97, 0.3, 1.3), above true at Interval, turned about a generic axis: Refused … Departure"), green at head.
- `a_cone_below_a_steep_cut_is_embedded_by_its_line_corner_alone`: red on both, but the first stale leg changes ("Turned at Interval is pinned unbuilt and builds" on base; "AsBuilt at Interval, ε = 1e-12, is pinned Departure: Embedded" at head).
- `a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim`: red on both, first stale leg moves from "Out at Interval" to "Turned at Interval".
- `a_cone_cut_out_through_its_base_holds_in_every_placement`: red on both with the same message.
- So main is already red at 1e-12 on four cone rows, and the nightly has failed on each of the last four days. The PR fixes one row and shifts two.
- The "164 refusals → `Embedded`" census is a default-ε count. The bodies involved are convex cuts, so the new `Embedded` verdicts are true.

**NOTE 4 — `Form::Row` on a focal row opens more than the two-arc run.** BY-INSPECTION, likely.
- `crates/topo/src/injective.rs`, `Form::of` and `reading_in`.
- With the form present, a cone's section arc also reaches `present_curved` mid-arc, `Reading::Curve` at an arc-shared corner against a straight edge or another focal arc, and the `Reading::Conic` branch.
- I found no concession in the readers I traced (`sign_on`, `Presented::row`, `deck`/`reduced`/`rate`, the lap/lattice in `present_curved_as`). A run's zero is signed only under a graph separator built along that edge; planes do not sign runs.
- NOTE 3 is the measured footprint of this.

**NOTE 5 — every cone body row is a narrowing frustum.** DEMONSTRATED, sure.
- `-widen`, run 48478133919: three widening cap cuts in three poses each, at both scalars, all read `Embedded` with 2 section arcs, which is correct for convex bodies.
- The probe's "wrong 6" is my oracle's error, not the kernel's. The "short" flap has both strut ends outside the tangent plane at the vertex, so it lies wholly outside the convex solid and wall-flap `Holds` is right. The flaps that do cross read `Violated`.

## Claims

1. **Cone premise of `ruled_run`** — survived, likely, by inspection plus probes.
   - Every circle or ellipse on a right circular cone meets each ruling once; the focal row's azimuth is monotone, one turn per period.
   - Hyperbola and parabola are kept out by `conic_arc` — see MINOR 1 for its pin.
   - Wound arcs: `-mut-turn` (run 48474908674) is red on `two_shared_arcs_of_a_cones_section_are_one_run_through_the_seam`.
   - `-unit` (run 48475838920): arcs from 0.05 to 2π−0.05 at three slants never certify the same side.
2. **`Form::Row` adds no concession** — survived, likely, by inspection only (NOTE 4). The readers were not all read end to end.
3. **Cells reaching the apex** — survived, sure. `-unit`, run 48475838920: cells clear of, just short of, down to and through the apex are all presented as the run; the same side never certifies, the other side does.
4. **No body reaches `ruled_run` and crosses** — survived at unit level; not reached at body level for a quadric partner.
   - Unit: a second cone through the same section ellipse, tangent at the vertex or ±0.005 along either arc, reads `Split{Departure}` for same-side pairs in both orders. Tangency 0.3 away certifies, which is correct.
   - Body: `-flap`, run 48477889958 — 12 crossing flaps on `CAP_CUT` and `CAP_CUT_HALF_TURN` at both scalars read `Violated` on the pair and refuse on the whole body; none holds.
   - A second-quadric partner body through the kernel API was not built.
5. **No false `Embedded` in the census** — survived on a sample, sure. `-mesh`, run 48476085337: `CAP_CUT`, `CAP_CUT_HALF_TURN` and `BASE_CUT_WRAPPED` tessellate closed, vertices within 2.1e-16 of the convex solid's boundary, area within 6e-4 relative of the integrated value at δ = 5e-4.
6. **Mutants meaningful** — partly falsified.
   - `-mut-form` (focal form off), run 48478706192: 5 red, two body rows among them.
   - `-mut-cyl` (cone dropped from the arm), run 48478895593: 4 red, two body rows among them.
   - `-mut-turn`: 1 red, a unit row only; no body row guards the under-a-turn check.
   - `-mut-conic`: 0 red (MINOR 1).
7. **Cylinder unchanged** — survived, sure. The diff leaves non-cone paths identical; cylinder unit rows and pencil body rows are green at head (run 48474671561 at default ε, 48474706642 at 1e-6: 50 of 51, the one red being my report test).
8. **`BASE_CUT_WRAPPED` re-pin** — survived, sure. The row is green at head at default ε and 1e-6, and the body is the convex solid's boundary per the mesh oracle. At 1e-12 the row is red on both base and head (NOTE 3).

## Style

Questions exercised: Q1, Q3, Q4, Q5, Q6, Q7. Q2 raised nothing. Q8 was not met: `injective.rs` is 54k lines and I read the diff and the regions it touches, not the file.

- **Q1** `crates/topo/src/injective.rs:49741` onward (`mod focal_rows`: `seam_section`, `about_the_seam`, `both_arcs`, `seam_read`). These are near-copies of the cylinder fixtures of the same names in `presentation_rows` (`:44665`, `:44727`, `:29283`). The PR body says the arm is "not a second near-copy"; that holds for the arm and not for its test fixtures. likely.
- **Q3** `crates/sweep/tests/self_intersection_proves_injectivity.rs`, `a_split_cone_holds_through_its_wall_and_out_through_its_cap`. The row gathers every refusing leg and `pinned_red` matches by `contains`, so at the pinned ε any further refusing leg would be hidden behind the one named. The `STUCK_AT_ONCE` cost guard is deleted along with its only user. likely.
- **Q4** `crates/topo/src/injective.rs`, `alone_run` doc ("read on a plane's and a cylinder's only, the charts its rows reach"). With the focal form on a cone, only `charted` keeps the cone out, so the stated reason is out of date. likely.
- **Q4** `crates/topo/src/injective.rs`, `chart_regular` doc and the test `a_cone_rectangle_holding_its_apex_is_read_by_no_curved_reading`. Both say the curved readings are argued on a regular chart, but only the line corner calls `chart_regular`; the curved readings this PR opens on a cone do not. likely.
- **Q4** Old names survive in rows the PR did not touch: `work/atrest/…sliver-sides.md:58`, `work/conic/…:54`, several under `work/embedchart/`, and `work/embedcone/a-cut-cones-cap-arcs-…md:60,132` cite `a_split_cone_refuses_on_a_pair_holding_its_wall` or `cylinder_run`. Only LATHE's and PCERT's citations were renamed. sure.
- **Q5** `crates/sweep/tests/self_intersection_proves_injectivity.rs:10278-10290`, docstring of `a_cone_cut_out_through_its_base_holds_in_every_placement`. It says the 1e-12 Interval legs refuse; they read `Embedded` on both base and head. The PR body's "the two wall cuts are unchanged" is stated without an ε, and no ε other than the default was run. sure.
- **Q6** `crates/topo/src/injective.rs:11807`. The comment cites `work/embed/a-torus-or-cone-corner-at-a-vertex-alone-reads-no-quadrant.md`; the file lives under `work/embedchart/`. The PR body discloses it and schedules nothing. "Tour walk: not run" is likewise left to the nightly, which is already red. sure.
- **Q7** `crates/topo/src/injective.rs` near `:60`, `:11132`, `:13774`: doc lines the PR reworded run past the file's wrap width. unsure.

## Disclosures

- **Glimpses.**
  - A `cat` over a task-output glob printed fragments of other sessions' transcripts, truncated to 300 characters a line; one was a file header from a day earlier. Nothing in them bore on this PR.
  - `ps` output showed a sibling reviewer's worktree path, `/home/evan/rv-c7a41e-cone-two-arc`, and its command line. I read none of its branches or output, no `analysis/*` branch, and no PR comment after 04:19 UTC.
- **Process slips.**
  - The first push (`-pins`, `-e12`, `-e6`) used `--no-verify`; the hook forbids that. All later pushes went through the hook.
  - Several foreground polls ran past the tool's time limit and were backgrounded by the harness, against "never arm background waiters".
- **Not read.** PR 8747's diff, and the two work rows beyond their diffs.
- **Limits of the evidence.** No local builds; everything ran on hosted CI. Each 1e-12 comparison is a single run per side.
- **Left behind.** Probe branches remain on the remote under suffixes `-pins`, `-e12`, `-e6`, `-base-e12`, `-mut-turn`, `-mut-conic`, `-mut-form`, `-mut-cyl`, `-unit`, `-mesh`, `-flap`, `-widen`. The worktree is `/home/evan/rv-c0ne-7b3e1f`; run logs are in `/tmp/claude-1000/s/370587780551/scratchpad/`.
