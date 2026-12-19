# Review: lens-one-vertex (PR 9520), first review

Frozen head reviewed: `40b7b03c4d6a93fca7b499e48ade2fe0f0b1de70` (base main, merge-base `8bb750d9d5`).

Verdict: **APPROVE-WITH-FIXES**. No wrong verdict found; no MAJOR. Five MINORs, all about what holds the
change in place (pins, and two builds that break on merge), and notes.

## How it was checked

- Read the whole diff and every function it routes through (`corner_of` and its six callers, `through_of`,
  `reading_in`, `present_line_corner`, `present_plane_corner`, `chord_on`, `lens_leaves`, `lens_runs`,
  `lens_graph`, `leaves_line`, `walk_from_vertex`, `curve_onward`, `tied_apart`, `on_its_tie`, `Facts::of`,
  `tied_vertex.rs`, and on the gate branch `clearance::PointTies`/`Named`, `Tier3Facts::grafted_into`).
- A switch-per-guard measurement build (19 switches, numbered 1–20 with no 10, one at a time; measurement only, on my probe branches):
  - on **main + head**, locally: `injective::` (684 unit rows) and the new body row suite
    `a_sliver_whose_wall_closes_a_lens_at_one_vertex` (2 rows), under each switch;
  - on **gate + head** (head merged with `origin/embedgate/main-into-gate-1217` `a666bdfbe3`; a direct merge
    with `origin/embedgate/gate` conflicts in 8 files this PR does not touch), hosted `probe.yml`: the
    witness's split under both normals, under each switch (runs 50490787881, 50495636608).
- Hosted `probe.yml` on main at the merge-base and at the head for the three tests claim 6 names and the
  censuses, slow set included (runs 50491318255, 50491320441).
- Hosted `probe.yml`, `topo sweep editor-core`, on the gate merge without the PR (run 50490815415) and with
  it (run 50494728054), to diff the failing sets.
- Trial merges of the head with PR 9515 (`a9ec510863`) and PR 9516 (`3292b18592`), `cargo check`.

Probe branches (mine, measurement only): `embedcorner/review-lens-one-vertex-probe-r2-{base,head,gate,gate-base,gate-full,gate-full2,gate-sliver,gate-w2,gate-clean}`. The switch build is the tip of `…-probe-r2-gate-w2` (`crate::lov_mut(n)` sites in `injective.rs` and `tied_vertex.rs`).

### Switch table

`unit` = the 684 `injective::` rows on main + head; `body` = the sliver suite on main + head;
`witness` = the seam split under both normals on gate + head. RED means some row fails / the split refuses.

| # | Switch | unit | body | witness |
|---|---|---|---|---|
| 1 | `closed_lens` → `None` | RED (`a_closed_edge_makes_a_corner…`) | green | RED |
| 2 | `closed_beside` → `None` | RED (same row) | green | RED |
| 3 | `LensVertex::tied` ignores the asked ends | RED (`a_lens_closed_at_one_vertex_reads_each_end…`) | green | RED |
| 4 | `lens_leaves` takes `End::Start` | RED (3 plane-lens rows) | green | RED |
| 5 | `chord_on` refuses `F == V` | RED (`a_plane_lens_closed_at_one_vertex…`) | green | RED |
| 6 | `through_of` refuses the closed lens | **green** | green | RED |
| 7 | `closed_lens` drops `rf.ends[0] != vertex` | RED | green | green |
| 8 | `lens_graph` far end `End::of(e, far)`, not the flip | **green** | green | RED |
| 9 | `present_line_corner` far end not flipped | **green** | green | RED |
| 11 | `through_of` closed lens with `conic: true` | **green** | green | RED |
| 12 | `closed_beside` admits a shared loop | RED | green | green |
| 13 | `closed_lens` drops `at.contains(&vertex)` | RED | green | green |
| 14 | `End::leaving` inverted | **green** | green | RED |
| 15 | `from_start: [y.plus, x.plus]` (slots swapped, both constructions) | **green** | green | **green** |
| 16 | `End::leaving` always `Start` | **green** | green | RED |
| 17 | `lens_graph` asks its ties by edges alone | **green** | green | RED |
| 18 | `present_line_corner` asks its ties by edges alone | **green** | green | RED |
| 19 | `closed_beside` only where the open edge is a line | **green** | n/r | **green** |
| 20 | `through_of` closed lens without `whole_turn` | **green** | n/r | **green** |

Unswitched: unit 684/684, body 2/2, witness `ok` under both normals (and
`a_plane_touching_a_bore_rim_at_its_seam_splits_alike_under_either_normal` passes on gate + head).

## Claims

1. **Every new corner refuses without a tie at the asked ends — HOLDS** (sure, by inspection; switches 3, 17,
   18 show the ends are load-bearing on the witness). A `Corner { lens: true }` is read only by
   `lens_reading` → `present_line_corner`'s lens arm (`LensVertex::tied(..)?` twice) or `present_curved` →
   `lens_graph` (two `tied`, `None` → not read); the plane arm goes through `chord_on` and the `lens`
   closure, both ties required; the horn asks `[End::of(e, vertex), None]` and falls to `leaves_line`
   without one. I found no path that presents a closed pair with no tie or with a tie at other ends.
2. **Two ends read separately, each from its own tie — HOLDS** (likely). The two asks differ in the asked
   end (`at_vertex` / `at_vertex.flip()`; `End::of(e, c.vertex)` / `End::of(W, f)`; `th.end` /
   `th.end.flip()`), `tied` matches edge **and** end, and `lens_runs` returns `None` where two legs share
   one (end, copy), a run is empty, or an unrun piece meets `R`. `from_start` is `Leaving::plus`
   (`record.he_plus == he`): the half-edge leaving the edge's own start, which for a loop closed on `V`
   separates its two ends by the edge's own orientation, independent of the face's `Use::plus`, so a
   mirrored chart or a reversed use does not move it; on the gate, `Named` leaves edge keys raw and
   `grafted_into` copies `from_start` slot for slot. **But the slot order of `from_start` is pinned by
   nothing** (MINOR 1), so "its own tie" rests on inspection where a tie's two sides leave from unlike ends.
3. **`through_of` over the whole turn — HOLDS** (likely, by inspection; pinned by the witness only). The arm
   is the pre-existing whole-turn lens reading (`span = t0 ± half`, read from `t0`, `stops` refused,
   `whole_turn` required) with `conic: false`, so the loop's own continuation is not taken for the other
   edge's conic; `conic: true` reds the witness (switch 11). See NOTE 3 for the one combination that is new.
4. **`chord_on` with `F == V` — HOLDS** (likely). With `F == V` the edges at `V` other than `O` and the read
   edge must be exactly one, `W`, a line on the read edge's line; anything else at `V` makes `at_f` not a
   single edge and the reading refuses, and `corner_beside(.., [E, O, W], [V, F])` must still be empty. I
   could not construct a wall at `V` that is dropped and still read.
5. **Naming by vertex key — HOLDS** (sure). `closed_lens` and `closed_beside` compare `ends[0]` and
   `ends.contains`, `far_end` is by key; the only distance test left in `chord_on` is the pre-existing open
   case. Switches 7 and 13 red a unit row.
6. **No verdict moves outside the witness family — HOLDS** (sure for what ran, DEMONSTRATED). On the gate,
   `topo sweep editor-core` under the default filter: 72 failures without the PR (run 50490815415, 11,745
   tests), 72 with it (run 50494728054, 11,749 tests); the two sets differ in exactly one test, the witness
   `a_plane_touching_a_bore_rim_at_its_seam_splits_alike_under_either_normal`, which goes from FAIL to PASS
   (the 72nd with the PR is my own harness, which fails by design). `verbs_germarms::a_bar_tangent_to_the_wall…`
   fails in both, as the PR says. Not covered: the slow set on the gate, other than the new body row
   (MINOR 3). On main the PR's CI is green and the hosted
   probe's failing set is the same four tests at the merge-base and at the head. The three failures the
   brief names are **not local artefacts**: see the correction below.
7. **Nothing left equally unpinned — FALSIFIED** (sure, DEMONSTRATED). Switches 15, 19 and 20 survive every unit row
   and the witness under both normals (MINORs 1, 2, 5). On main alone eleven of the nineteen survive (MINOR 2).
8. **Coupling with 9515 / 9516 — one break.** Head + 9515 merges and type-checks (lib and tests); its new
   `OnShared::Alone` arm in `present_plane_corner` is not reached by the new corners, which are all
   `OnShared::Read`. Head + 9516 merges with no textual conflict and **does not compile** (MINOR 4).
9. **Filed rows — honest, with one wrong mechanism.** The germ row names a pinned exit
   (`split_ring_path_turn`) and is outside the fence. The P3 row is a real remainder, but its "fails safe
   through `on_its_tie`" is not what the code does (NOTE 2).

## Correction to the dispatch

The brief frames `face_normal::no_source_file_folds_the_bit_by_hand`,
`every_withdrawn_tolerance_stays_withdrawn` and `square_wall_arm_agrees_with_the_traced_section` as local
failures "not in CI". All three **fail on hosted CI on main at the merge-base `8bb750d9d5` and identically at
the head** (runs 50491318255 and 50491320441, `slow=true`). They are in the nextest slow set, which the PR
workflow's default filter leaves out; that is why CI does not show them. They are real reds on main, not
caused by this PR: the by-hand fold is in `crates/topo/src/offset_axial.rs`, which the PR does not touch;
the withdrawn-tolerance row is `transverse_frame_reach_past_tangency` at `4.95e-10`; the square-wall fuzz
mismatches twice. A fourth test fails the same way on both:
`geom-core::all certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
(the census is already moved on main; the head adds no difference to its message that I could see in the
truncated log lines, and the failing set is identical). (sure, DEMONSTRATED)

## Findings

### MINOR 1 — which slot of `from_start` is which edge's is pinned by no row (DEMONSTRATED)

`crates/topo/src/tied_vertex.rs:375` and `:393` write `from_start: [x.plus, y.plus]` beside
`edges: [x.edge, y.edge]`. Swapped to `[y.plus, x.plus]` at both (switch 15), all 684 unit rows pass, the body
row passes, and the witness splits `ok` under both normals on the gate. On the witness the two sides of each
tie evidently leave from like ends, so the swap is inert there; the unit rows build `Tie { ends, .. }` by hand
and never pass through `from_start`. Where a tie's sides leave from unlike ends (the shape the unit row
`a_lens_closed_at_one_vertex_reads_each_end_from_its_own_tie` draws: `[Start, Finish]`), the swap hands each
asked end the *other* tie's ray, parting and `past`. The implementer brief asks a mutant and a red row for
every guard the argument rests on; claim 2 rests on this one. Confidence: sure it is unpinned; unsure whether
the swapped reading can certify wrongly or only refuses.

### MINOR 2 — on main, where CI runs, half the change is held by no row; the body row holds none of it (DEMONSTRATED)

The witness is gate-only, so on main the change is held by the three new unit rows and the new body row.
Under the switch table the body row (`crates/topo/tests/a_sliver_whose_wall_closes_a_lens_at_one_vertex.rs`)
is green under **every** switch it was run under (1–18), including `closed_lens → None` and `End::leaving` inverted. Its own doc and
the PR body say so ("neither crescent pair is red without the lens reading"), so this is disclosed, but the
row costs 9.1 s + 5.1 s of the slow set and pins nothing of this PR. The unit rows hold `corner_of`'s two new
constructors, `LensVertex::tied`, `lens_leaves`' end and the **plane** lens (switches 1–5, 7, 12, 13). They do
not hold: `through_of`'s closed-lens arm at all (6, 11, 20), the far-end flip and the by-end ask in
`present_line_corner` (9, 18) and in `lens_graph` (8, 17), or `End::leaving` (14, 16). The witness reds all
of those except 15 and 20, but no test that main's CI runs does. Switch 20 (`whole_turn` dropped for the
closed lens) is green everywhere; it may be unreachable for a closed conic edge, in which case the guard is
decoration, and I could not tell which. Confidence: sure.

### MINOR 3 — the new body row neither compiles nor passes on the gate (DEMONSTRATED)

`crates/topo/tests/a_sliver_whose_wall_closes_a_lens_at_one_vertex.rs:160` builds `Budgets { max_cell_depth,
max_cell_pairs }` in full. On `origin/embedgate/gate`, `Budgets` has a third field `max_decisions`
(`crates/topo/src/clearance.rs:302` there), so head merged with the gate's own main merge fails
`topo` (test "all") with `E0063: missing field max_decisions` (runs 50490813692 retried as 50493334069). The
merge is textually clean, so nothing flags it. The PR's own measurement branch (`e5231418ca`, main + gate +
the branch at `055d7e8d1d`) predates the body row, and its probe built `sweep` only, so the row has never
been built where the reading it is about actually runs. With the field added on my probe branch
(`…-probe-r2-gate-sliver`, run 50494796764) both rows **fail on the gate**, at their first pose:
`the sliver as built, at f64: splits: Finish(ResultNotAtRest { side: Above, … EmbeddingUncertified { refusal:
Uncertified { a: 3v1, b: 5v1, shared: Vertex(2v1), arm: Departure } … })` (`:123`), and the same at
`Interval`. The row first asserts that the drum *splits*; with the gate in the split, the split is refused on
a pair sharing a vertex alone with `Departure`, which is the shape of the cap-against-section pair the row
itself pins as refused (`a-closed-curve-touching-a-face-at-a-vertex-shared-alone-is-read-by-no-corner`). So
the row holds only where the gate does not run, and turns red when the gate reaches main; the filed row
does not say that it also takes this body row with it. The 24 `lens_reading_rows` pass on the gate. Confidence: sure.

### MINOR 4 — head + PR 9516 merges clean and does not compile; the call needs a decision, not a rename (DEMONSTRATED)

PR 9516 (`3292b18592`) adds `horn_graph`, which calls `LensVertex::tied(b, th.corner.vertex, vertex, o.key,
e.key)`; this PR changes that signature to `(b, vertex, point, (line, curve), at)`. `git merge` of the two is
clean; `cargo check -p topo --lib` on the result fails `E0308` at that call. The PR body does say siblings
"may meet" the new argument. What it does not say is that the second lander has to choose the `at` it asks
(`[None, Some(th.end)]`, as `lens_graph` does, or by the line's end as the plane horn does), which is a
soundness choice at a vertex with two ties, with no row waiting to red a wrong one (MINOR 2 shows the
by-end ask in `lens_graph` has none on main). Separately, 9515 and 9516 conflict with each other in
`lens_reading_rows` (not this PR's). Confidence: sure on the break; likely on the hazard.

### MINOR 5 — `closed_beside` is wider than it is described, and the width is unpinned and outside the sweep (BY-INSPECTION; unpinned part DEMONSTRATED)

`closed_beside` (`crates/topo/src/injective.rs:12136`) makes a corner of a closed edge with **any** open
edge ending at its vertex. The PR body and its table call the open edge "a shared line" and the corner "read
from the line"; the code has no `line_edge` test, and `corner_of`'s callers include the curved readers
(`curved_walls` :9238, `beside_wall`, `corner_read`, `far_read`, `present_notch`, `unsigned_against`).
Restricting it to a line (switch 19) leaves every unit row and the witness green, so no row anywhere
exercises an open *curve* beside a loop. Such a corner reaches readers that take the closed other edge's end as
`End::of(o, V)`, which for a loop is always `Start`, not the tie's: `leaves_line`, `leaves_curve`,
`curve_onward`. By reading they fail safe (`walk_from_vertex` refuses a piece that comes back into `R`,
`straight()` is `None` for a full turn, `continues` refuses closed edges, `through_of` refuses a closed read
on `Run`), and I found no wrong reading. But the PR's sweep hit-list names only `far_corner` and
`leaves_line`/horn "with a closed other"; `leaves_curve` and `curve_onward` take the same end the same way
and are not on it, and the doc on `closed_beside` says the loop's end at `V` "is the tie's
([`LensVertex::tied`])", which is true of the lens and horn arms only. Confidence: likely.

### NOTE 1 — the PR's mutant table understates two rows

`chord_on` refusing `F == V` is listed "witness" only; the unit row
`a_plane_lens_closed_at_one_vertex_is_read_from_its_two_ties` reds too. `closed_lens → None` is listed
witness only; `a_closed_edge_makes_a_corner_at_its_vertex_with_a_shared_wall` reds too. Both errors are in
the safe direction. (DEMONSTRATED, sure)

### NOTE 2 — the P3 row's stated fail-safe is not the mechanism (BY-INSPECTION)

`work/embedcorner/a-tied-pair-at-a-named-vertex-with-several-ties-is-read-at-the-first.md` (and the PR's
sweep) say `tied_apart` taking the first tie "fails safe through `on_its_tie`". `on_its_tie`
(`injective.rs:2203`) compares edge keys (or one conic) only. The shape this PR introduces is exactly two
ties at one vertex between the **same** two edges, at opposite ends; `on_its_tie` answers the same for both,
so it cannot be what keeps the first-found tie safe there. What does is `tied_parted`'s own checks on the
tie's ray and parting (and, for two smooth loops, that the second-order parting is the same at both ends).
The remainder is real; the row's reason should not be relied on. Confidence: likely.

### NOTE 3 — closed lens + `continued` is a new combination in `through_of`, held only by the witness (BY-INSPECTION)

Before this PR a whole-turn lens was an open edge (`continued == false`) and a closed edge was a join
(`conic: true`). The new arm reads a closed edge (`continued` true at `injective.rs:10142`) as a lens over
`t0 ± half`, a span a little over a turn wide, the same span the join arm already uses. I followed
`Pieces::of` with that span and found nothing wrong, and the doc comment at `:9783-9800` on the half-turn cap
is about the open arm. Switches 6, 11 and 20 are green on main. Confidence: unsure; recorded because nothing
on main would notice.

### NOTE 4 — two hosted builds were killed by the runner, not by the tree

Runs 50490813692 and 50504478137 ended in the build step with exit 143 and no compiler error; the same
commits built on a retry. Recorded so that nobody reads those two red runs on my probe branches as findings.
The gate + PR full run carries the switch build with every switch off, and its sweep binary carries my
harness test; a clean rerun without either (`…-probe-r2-gate-clean`) was dispatched as a cross-check and
cancelled once the first run finished with the result above.

## Style

Questions exercised: Q1 (near-parallel roles), Q2 (comments doing code's work), Q3 (can this test fail),
Q4 (invalidated premises), Q5 (promises vs. does), Q6 (disclosed deviations scheduled), Q7 (taste).
Q8 (whole-file read) **not exercised in full**: `injective.rs` is 66,571 lines; I read the functions listed
under "How it was checked" and grepped the rest for the patterns below.

- **Q1 — `closed()` is the ninth spelling of one test.** `crates/topo/src/injective.rs:12091` adds
  `fn closed(r: &Rim) -> bool`, used at two sites (`:12194` and the test-only `Tie::at`, `:834`). The same `ends[0] == ends[1]` is written inline
  at `:1458`, `:6547`, `:9164`, `:9821`, `:10142`, `:11226`, `:12915`, `:21858`, `:22064` (and negated at
  `:9501`, `:14709`, `:20501`), including in `through_of`, which this PR edits. A helper that the PR's own
  other edit does not use reads as a new copy, not a consolidation. (sure)
- **Q1 — `LensVertex::tied` and `tie_between` are two loops over one table.**
  `injective.rs:15690` now walks `facts.ties[vertex]` itself, matching edges in either stored order and
  returning a sign, which is what `tie_between` (`:15650`) does; the only difference is the end test.
  `tie_between` is left with one caller (`tied_apart`, `:2187`), the one the P3 row says reads the wrong tie
  where there are several. Two readers of "the tie between these two edges at V", one end-aware and one not,
  is the pattern the PR's own sweep calls its blind spot. (likely)
- **Q1/Q4 — `from_start` restates what `sides` holds, kept in step by hand.**
  `crates/topo/src/rest_facts.rs:76` adds `from_start: [bool; 2]` beside `sides: [HalfEdgeKey; 2]` and
  `edges`; whether a half-edge leaves its edge's start is a function of the half-edge. The field must be
  written in slot order at two constructions (`tied_vertex.rs:375`, `:393`) and survive the gate's
  `grafted_into` re-keying by `..*tie`. MINOR 1 is this: the slot order is free to drift and nothing notices.
  (likely)
- **Q3 — the body row cannot fail for this change.**
  `crates/topo/tests/a_sliver_whose_wall_closes_a_lens_at_one_vertex.rs` is green under all seventeen switches it was run under
  (MINOR 2). Its doc says the reading is pinned elsewhere, which is honest, but a 229-line row plus four
  `nextest.toml` lines (`.config/nextest.toml:39-41`, `:1421`) that hold verdicts the change does not move is
  weight without a hold. (sure)
- **Q3 — five fixtures default `ends: [End::Start; 2]`.** `injective.rs:1065`, `:62267`, `:63671`, `:63908`,
  `:64540` give every hand-built tie both sides at `Start`, and `#[cfg(test)] impl Tie { fn at }` (`:825-830`)
  patches them from the rims afterwards where a row remembers to call it. A row that forgets reads a tie at
  ends that may not be the fixture's, and the by-end match then either refuses (a row asserting a refusal
  passes for the wrong reason) or matches by accident. I did not find such a row; I did not check every user
  of the five fixtures. (unsure)
- **Q2/Q4 — stale doc on `through_of`.** `injective.rs:9785` still says "a closed edge has no end to read
  through", directly above the arm (`:9821`) that now reads one for a join and for a lens. `far_end_of`'s doc
  (`:9483`) lists "not closed" among what it keeps off, which the closed lens now relies on in a new way
  without the doc saying why. (sure on the first, unsure on the second)
- **Q5 — `closed_beside` promises a line and a tie.** Its doc (`injective.rs:12128-12135`) says the loop's
  "end at `V` is the tie's ([`LensVertex::tied`])"; the function decides nothing about ties and admits any
  open edge, and most readers of the corner it makes take `End::of(o, V)` (MINOR 5). (likely)
- **Q5 — PR table vs. tree.** NOTE 1; also the table's "naming from the vertex key" row cites a unit row
  only, and the witness is green under it (switch 7), which the table does not say. (sure)
- **Q6 — disclosed and scheduled.** The Interval refusal of the turned/mirrored drum is filed
  (`work/germ/a-turned-seamless-drum-refuses-its-tangent-split-at-interval.md`, P2) and the multi-tie
  first-match is filed (P3); the existing `lens-graphs-far-vertex-check-compares-the-curve-with-itself` row
  stays open and this PR's `lens_graph` edit (`far_at = th.end.flip()`, `:15859ff`) works right beside the
  vacuous check that row describes without touching it. `python3 scripts/work.py lint`: 0 problems. (sure)
- **Q7 — `LensVertex::tied`'s shape.** A tuple `(line, curve)` plus a parallel `[Option<End>; 2]`, re-zipped
  inside under shadowed names, a closure `is` taking a nested tuple, and `past` as an `f64` `±1.0` standing
  for a stored-order bit (`injective.rs:15690-15720`). Every call site passes exactly one `Some`; the type
  admits zero or two, and "zero" silently restores the first-match behaviour the PR exists to remove
  (switches 17, 18 are that, and are green on main). (likely)
- **Q7 — `End::leaving(bool)`** (`injective.rs:635`) turns a bool whose meaning lives in another file's doc
  into an `End`; inverting it is green on main (switch 14). A bool crossing three files to become a two-case
  enum at the far end is where I would expect the enum to start. (unsure)

## Wall clock

- Waiting on the build slot: ~0 (free each time).
- Building locally: ~6 min (topo lib + `all` tests once, topo lib tests once more, three `cargo check`s).
- Running locally: ~23 min (the switches × unit rows and body row; the claim-6 tests).
- Waiting on hosted CI: first dispatch 13:04 UTC, last result 15:57 UTC; about 55 min of that overlapped with
  reading and local runs, about 2 h was idle waiting, most of it on the gate + PR full suite (22 min build,
  109 min of tests, long because my 38-split harness ran inside it) after its first attempt failed to compile
  (MINOR 3) and one retry's build was killed by the runner.
