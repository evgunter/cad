# Delta review: wedge-clears (PR 8359), the fix pass

You reviewed PR 8359 at the frozen head `82b76ba8de`. The fix pass ran off the
adjudicated union of two independent reviews. This is its delta review. The
rules of your first brief hold (`briefs/review-wedge-clears.md`: work alone,
message no session but the orchestrator, never name your model, no trailer on
a commit), and `docs/prompts/reviewer-style-lane.md` still binds.

**The frozen head is `87c90e8e5e6ca8e78d088137906077fe61f9a905`**
(`git fetch origin embed/wedge-clears && git checkout --detach 87c90e8e5e`).
`origin/main` is merged into it (at `9d479e7bc7` and later text-only
commits), so `git diff 82b76ba8de...87c90e8e5e` carries main's commits too.
Read the fix pass as the unit's own files against the first head
(`git diff 82b76ba8de 87c90e8e5e -- crates/topo/src/clearance.rs
crates/topo/src/injective.rs crates/topo/src/tongue_rows crates/topo/tests
crates/sweep/tests crates/editor-core docs/ERROR-DESIGN.md .config work`),
and the unit as it now stands as
`git diff $(git merge-base origin/main 87c90e8e5e)...87c90e8e5e`.

The PR body is the author's account of the head; read it once, as a
hypothesis. The fix brief is `briefs/fix-wedge-clears.md` on
`origin/embed/w3-briefs` (lettered A to M, then Style): it is the
adjudication, and it says what was not taken.

## Claims to falsify

1. **Your first report, finding by finding** (a table): fixed, fixed in part
   (what is left), not fixed, or not taken (and whether the reason given
   holds). A fix that mints a fresh instance of the defect it closes is the
   finding this round exists for.
2. **Plane bodies that must refuse where the strip is live (B).** Three rows
   in `crates/topo/src/tongue_rows/rows.rs`:
   `a_face_through_its_neighbour_past_their_edge_is_never_embedded`,
   `a_far_corner_back_within_the_band_is_refused_and_one_past_it_is_embedded`
   (0.5ε and 9ε refused, 11ε and 50ε `Embedded`, asserted both ways),
   `a_dip_through_a_neighbour_past_their_edge_is_never_embedded`. The lane
   says turned poses are skipped at `Interval` below 1e-10 and small slopes
   only at ε ≥ 1e-7, because the fixtures escalate there. Is each skip an
   escalation of the fixture and nothing else, and is a control pose ASSERTED
   at every setting, never skipped? Re-run the two mutants ("a routed pair
   certified unasked", "the grown rectangle is the edge's box alone") and
   name the rows that go red, both scalars.
3. **The fast gate's guard (C).**
   `the_far_corner_a_band_short_is_refused_and_a_band_past_is_embedded`
   (0.023 s `f64`, 0.048 s `Interval`, alone, gate env). Is it in the fast
   set as the gate selects it, under 0.25 s alone, and red under "a routed
   pair certified unasked"? Is there another edit to the routing or the
   strip that turns a crossing `Embedded` and leaves the whole fast set
   green? Try two of your own.
4. **`as_near` names the shared edges and no vertex (J).** On the first head
   it named both; "without the vertices" survived every row. The lane
   measured, on a tree whose main is before PR 8450 (`ee389c9ed5`, main
   `d073f65e13`): the barrel, octagon and support-face rows pass with the
   vertices and without. So they came out. Its argument is at the routed
   arm's call in `clearance.rs`: a near feature a piece does not hold is read
   as no zero by any arm. **Break that**: is there an arm that reads a near
   VERTEX the cells do not hold (a corner of two local lines "at a near
   vertex", `stuck`, the lens, `extent_of`'s least run), so that dropping
   the vertices changes a verdict in either direction? A body where a routed
   pair certifies without the vertices and should not is a MAJOR; one that
   refuses without them and certified with them is a finding with the body.
5. **The argument at the call site (I).** The lane read `present_plane`,
   `present_chart`, the curved presentations, `planes_through`, `graph_of`,
   the pencil and the lens "by structure, not every line". Pick the two you
   trust least and read every line for an arm that takes a near feature the
   cell does not hold as a zero.
6. **The carvetail's arms are tied to ε (D); the sliver row catches only the
   two named escalations and pins which poses build (E).** For E: is a pose
   that fails to build for another reason now a red, and are the pinned pose
   sets what builds on the head (spot-check two settings)?
7. **Two valid bodies pinned at a refusal are tracked (G); the filings are
   banded right (M).** `work/embedcorner/the-control-tongues-needle-face-is-never-presented-beside-its-corners.md`
   and `work/embed/a-turned-flat-cone-on-its-base-is-refused-by-budget-where-as-built-it-holds.md`:
   each says what was read and what was not traced, and no more. The closing
   flat-cone row is P0 and gives no causal account that was not traced.
8. **The sentences (H).** `docs/ERROR-DESIGN.md` E7, old and new:
   - "(2) is the interval distance test." → "(2) is the interval distance
     test, except between two faces that share an edge: there distance only
     clears, and a pair of their cells it does not clear is read by a
     certificate of (1), which puts their images apart off the cells the
     faces share."
   - "A non-touching pair at distance 0 is a violation, with a witness." →
     "A non-touching pair at distance 0 is a violation, with a witness,
     unless its faces share an edge: that pair is refused."
   Is each the smallest change that is true of the head, and is anything
   else in E7 now false? Then `clearance.rs` (the walk's doc, `Sweep::run`'s,
   the `unreachable!`), editor-core's `self_intersection`, `strip`'s doc,
   `Near`'s doc in one place: each true of the head after J.
9. **Cost (L).** `every_drum_of_the_ring_family_holds_in_every_pose`
   24.4 → 34.0 s and `a_two_arc_lunes_hollow_holds_turned_six_ways`
   40.5 → 44.9 s (alone, gate env), reported as the routed pairs'
   certificate on their own cells and not the strip. The lane did not cut
   it. Is the account right (the strip switched off leaves the time), and is
   there a cheap cut it missed?
10. **The mutant table** on the head. Re-run by definition: "a routed pair
    certified unasked", "the strip takes any answer", "a routed pair the
    strip does not certify goes back to distance", and two of your choosing.
    Each survivor is a finding with the row that should have caught it.
11. **Nothing moved unsaid.** The lane: topo whole at three ε against main
    `d073f65e13`, the same reds plus random-seed fuzz rows; sweep
    injectivity rows at 1e-6 and 1e-12, head equals base; sweep whole at
    1e-9 and the tour restarted on this head, result to follow. The hosted
    run on `87c90e8e5e` is the orchestrator's to read. Three slow rows
    (`a_four_arc_barrel_holds_at_both_scalars_in_every_pose`,
    `the_rounded_octagon_holds_at_both_scalars_in_every_pose`,
    `a_support_face_c1_through_a_vertex_is_embedded_at_its_tangent_joints`)
    are red on main alone since `f2a1206ec5` and are not this PR's
    (`work/embedchart/main-red-three-embedding-rows-refuse-plane-against-torus-turned-since-the-square-run-reading.md`).
    Yours: confirm that on the head those three refuse at the same pair and
    reading as on main, and spot-check four tour bodies of your choosing
    against the merge base.

## Emphasis for the style lane

- The routing at the call in `clearance.rs`: legible without the PR body
  (the `routed` flag travels with `near`; the comment that the pair is asked
  twice).
- `tongue_rows/rows.rs`: `Pose` as a function with three values; the rows
  compiled twice through `#[path]` (kept, with a reason: is the reason
  good?); rows ported from probes that restate each other.
- One ball (`chart_ball`); the two P3 rows filed for the plane chart image
  written at five sites and the polyhedron builder.
- Comments that argue for the fix rather than state the invariant.

## Runs

As before: unique signal only. One `CARGO_TARGET_DIR` outside the checkout;
gate-profile builds with `CARGO_BUILD_JOBS=3`, one heavy build at a time;
long jobs `setsid`-detached and polled in the foreground. Continue your probe
branch or start `-delta` beside it; say which.

## The report

To the orchestrator by `send_message` (`session_018u3gVFQSECnnYvnvggrF2a`),
at most 120 lines, then end your turn. Never name your model. A verdict on
the ladder (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT);
MAJOR / MINOR / NOTE findings with each claim answered, each MAJOR marked
DEMONSTRATED or BY-INSPECTION with its defect class; claim 1 as a table; a
`## Style` section in the style lane's form; the rubric; what you executed
against what you only read; wall-clock time and tokens if your harness
reports them.
