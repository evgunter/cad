# PR 11855: the same reviewer's report on the fix pass (026f4af058f to a43f3ccad56)

Verdict: APPROVE-WITH-FIXES. MAJOR 1 is cured, MINOR 3 is closed, and I found no f64 answer that moves. What is left is a false sentence on the changed door with one reader behind it (main has that reading too), and one new row that never calls the function it is named for.

MINOR
1. `Span::end_gap` and `Period::copies_from` promise more than they hold. DEMONSTRATED, sure.
- `end_gap`'s doc now says "no side of an end is decided for a member that stands on the other's". `copies_from`'s says "decided for every member or for none". Both fail for a box astride the span's START.
- Such a box keeps the copy at the start. Its members just before the start are named a turn on, past the Stop. `copies_from` adds the copy below and never the one above, so the Stop gap reads "inside".
- In 200,000 draws of the door, 9,023 boxes (`Clear` meter) read "inside" the Stop over a member past it. Every one was astride the start, and they occur at every width drawn, zero included. No "past" was wrong, and neither was any side of the Start.
- Main's doc had the missing premise ("the start itself, which the caller reads as an end first"). This delta removed it.
- `nearest_on_edge` is safe, because it reads the Start too and that stays open.
2. One more reader has the hole: `CarriedComponent::within_span` where the foot has no reach. DEMONSTRATED at the function, sure. Reachable from a document: unsure.
- With `along` = `None` it asks the Stop alone. On the unit arc (0, 1), for a site box ±w about the start, with w from 1e-9 to 0.5, the box answers "inside" with nothing open, and the member at −w/2 answers "not on it". With a reach of 1e-10 the box stays open.
- Main has the same reading, since the new copy does not touch it.
- `place_leaving` asks the nodes first, which likely guards an arc that starts at a node. I found no document that reaches it.
- The body's "`pair_section` … none wrong" does not cover this case. It deserves a tracker row, or a cure at the door if `copies_from` also holds the copy above.
3. `a_point_at_any_vertex_is_on_the_walked_loop_and_nothing_is_open` never calls `walk_loop`. DEMONSTRATED, sure.
- It asks `place_on_boundary` only, though its name and its "Red where the walk asks an edge that arrives at the vertex" are about the walk.
- With `walk_loop` put back to its old way of asking, all 19 `chart_singularity` rows stay green. So MINOR 3 of the first review is cured in the code and held by no row.
4. A walk that takes an `Err` for "off the loop" also passes every row. DEMONSTRATED, sure. That is the rule that item 4 of your brief asks about.

NOTE
- The new row `a-part-turn-of-a-profile-on-its-axis-…` says that a whole turn of each shape certifies at 1e-7 and 1e-4. Not for my lemon: with its top height as the box, the whole turn is undecided at 48 leaves at both widths, upright and turned. I ran that on 026f4af058f. The lane may have moved another length. Likely.
- An `EndOpen` that drops its escalations passes every row (DEMONSTRATED, sure). Its name still reads `Unread`, so the box is still split.
- At a point, `at_or_above` can name one subnormal below the start: −5e-324 for a start of 0. It is older than this PR, and I saw no answer turn on it.

What you asked
1. Wide and thin boxes: clean. 60,000 boxes about a unit arc through both readers, half widths 0 to 1.2, spans up to a whole turn, starts out to ±60, each closed box against 60 members. None that is closed parts from a member, including the 77 closed ones whose foot reads a whole turn. A second seed on the merge also gives none. My case from the first review is open in both readers.
2. `copies_from` at a point: no copy ever comes back. 4,000,000 draws: periods 1e-12 to 1e12, starts up to 1e18 periods out, points at `a + P` and up to 3 ulps either side. `end_gap` at f64 is bit for bit the old gap in all draws. A box of no width at the window's top does hold both copies, so it can stay open where its point answers. Both readers here ask the vertices first.
3. Callers and readers, every use in `crates/*/src`: `nearest_on_edge` safe, by the hunts. `within_span`, `clear_of`: MINOR 2. `end_root.rs` read only: its place is found inside the span, so I expect nothing. `on_turn` through `place_param`, `place_root` and `place`: 150,000 boxes each, none wrong; `span_margins` already reads both copies. `span_gap_from_below`: 60,000 boxes, none wrong. `curve_face.rs`, `cross.rs`, `chord_join.rs`, `shell.rs`, `seat`, `periodic_nurbs.rs`: read only. In `shell.rs` a wall's split angle, named by `at_or_above` over a half turn, is then read by its side. It has the old shape only for a box wider than 90° (unsure, not drawn).
4. `walk_loop` through `place_on_boundary`: the record is the same at a box and its members. 12,000 drawn loops at 7 half widths on the head, and 24,000 on the merge. Only 2 loops part, for both readers at widths 0 and 1e-12, the same signature as the far sampled edge that has its row. All 1,026 thin boxes at a vertex are closed and record as f64 does, against 676 open before. An `Err` at a box always leaves an escalation or an unread name, so none passes in silence. The digest of 12,000 f64 answers is the one of main and of 026f4af058f.
5. Mutants. Red: `end_gap` on one copy; `copies_from` returns `t` (two rows); `extent` on one copy; an open end answers off; `On` read as `Clear`. GREEN: `EndOpen` without its escalations; the walk asks as before; the walk takes `Err` for off.
6. The merge with main b69cd6fd1ee is clean. `geom-core` and `geom-brep` compile with their unit tests. `topo`, `sweep`, `step-import` and `editor-core` pass `cargo check` (libraries only). Rows at 1e-9, 1e-6 and 1.37e-12: 161 in `geom-brep` (`chart_singularity`, `span_rows`, `extent`, `pair_section::tests`) and 41 for `period`, no red at any.

Style
- Q1, sure (matters most). `Period` now has two homes for "a name's other copy": `span_margins`, whose doc calls the rule its own, and `copies_from`. They answer by different means, and `end_gap` and `past_side` in one file use one each. MINOR 1 is the difference between them.
- Q3, sure. MINOR 3 above is a row whose words name a failure that it cannot see.
- Q2, better. The doc of `nearest_on_edge` is shorter than its code and says what holds. `EndOpen` as a value makes the tail readable.

Ran and read
- Ran: `geom-brep` and `geom-core` unit binaries at opt level 1, on the head and on the merge, with the probes and mutants in.
- Read only: the new tracker rows, the PR body, the nextest change, and the readers marked so above.
- Not run: `sweep`'s new row, any driven document on this head, clippy, the gates, the slow sets.
- Probes, not pushed, on a detached head in /home/user/rv-11855: 7fb8b8636be (the head) and c3edcbfb818 (the merge): modules `rv_hunt`, `rv_span` and the test `rv_a_site_astride_its_arcs_start`. `RV_MUT` picks a mutant. They print and do not assert.

# Decisions of the orchestrator (2026-12-27 17:47Z)

- MINOR 1 TAKEN: the premise goes back into both docs (the start is an end that the caller reads itself).
- MINOR 2: a tracker row, P2 M, and no cure here. Main has the same reading, no document is known to reach it, and a
  cure at the door leaves a box on an arc's start open, at a cost nobody has measured.
- MINOR 3, MINOR 4 and the note on `EndOpen` TAKEN: the row asks `walk_loop`, and the three green mutants turn red.
- The note on the part turn TAKEN: whole turns only for the shapes that were seen to certify; the lemon is named.
- The subnormal below the start: no change.
- Style Q1: in this PR if it is 20 lines or fewer and moves no f64 answer; else each doc names the other.
- No further review: the orchestrator reads the delta.
