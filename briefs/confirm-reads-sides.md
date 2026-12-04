# EMBEDCORNER: confirm-reads-sides (implementer brief)

**Ruled** (Ev, PR 8208, 2026-12-04; DESIGN `[topology.tiers]` item 3): where two edges leave a vertex along one carrier, the at-rest gate reads their sides, backed by a record and nothing else, lines and arcs alike. Your unit is the ruling's first step: **the gate's edge–edge record confirmation reads the two material wedges of the overlap it confirms.**

**Row:** `work/censusread/the-edge-edge-and-point-record-confirms-read-no-material-sides.md`, P1, dispatched. Read its 2026-12-04 section.
- Your scope is the edge–edge confirm only (`census::confirm_only` → `confirm_edge_edge`), for line and curved pairs.
- The point lane and the edge–face lane stay on the row. Narrow its title and body to them when you finish.

**Branch:** `embedcorner/confirm-reads-sides`, off `origin/embedcorner/arc-overlap-tie` (PR 8189).
- 8189 brings the one wedge test (`census::wedges_overlap_at`, `sides_finding`, `curved_overlap_sides`).
- 8189 is about to change: its lane is dropping tier 3's side reading from `settle`. Bring 8189 in by merging whenever it moves, and retarget to main once it lands. Never rebase.

**Discipline:**
- `docs/prompts/implementer-discipline.md`, BY PATH. Read it in full; it is binding.
- `briefs/wave2-common.md` on `origin/embedcorner/briefs`.
- **Foreground rule, both halves:** never arm waiters or background chains for your own builds or tests; launch any job over 600 s `setsid`-detached, then poll it in the foreground.
- Commits use `git -c user.name=evgunter -c user.email=evgunter@gmail.com`. No other email or personal identifier goes anywhere.

**Review tier: single, FULL.** It tightens the gate. A wrong reading either refuses valid bodies or keeps passing wrong-side ones.

**Read first:**
- PR 8208's body: the decision, and both designers' sections.
- The designers' probes: `crates/topo/tests/a_doubled_line_does_not_revert.rs` on `origin/embedcorner/design-tied-arc-sides-tier-a` @ cccfd7b008:
  - `probe_finish_gate_on_the_recorded_unequal_pinch`: `finish` returns `Ok(Tier3Prime)` where the census refuses `CoincidentWedgesOverlap`, at all 5 poses;
  - `probe_finish_gate_reads_no_sides_of_a_recorded_pair`.
- B's probe of which tests reach a coincidence: `origin/embedcorner/design-tied-arc-sides-tier-b` @ 329511dc5e.
- `crates/topo/README.md`, the finished-body paragraph (about lines 904–950): what the bar promises.
- The 2026-12-04 class entries in `work/embedcorner/log.md`, especially false cover disclosures (four this sitting) and a relaxed refusal guarding a downstream door.

## The unit

1. **The confirm reads the sides.** Where `confirm_edge_edge` confirms an overlap of two edges, it reads their two material wedges with the census's one test, the same one pass 5 and pass 5′ use.
   - Lines: `ee_overlap_sides`.
   - Curves: `curved_overlap_sides`, at the run's meeting and at both of its ends.
   - Overlapping wedges refuse `CoincidentWedgesOverlap`. Unread wedges refuse its undecided twin.
   - Keep one spelling. Do not write a third wedge reader.
2. **The bar tells the truth.** After this, `Tier3Prime` on a body with a recorded wrong-side pair is impossible. Bring A's two probes in as rows at every pose. They must red before your change and pass, as refusals, after it.
3. **Right sides still pass.** Every recorded right-side overlap the suite finishes must still finish, at its bar, including:
   - the split's slits;
   - the Boolean's pinch and slit outputs;
   - the keel's halves, where they reach the gate.
4. **Crossings at a point.** A recorded edge–edge *crossing* is not an overlap; say what the confirm reads there. If sides at a point crossing are a separate question, leave it on the row, but say so.

**Guards, each with a mutant at its real use site and a row it reds:**
- the confirm reads the sides at all;
- for curves, at the meeting and at each end;
- refuses on overlap;
- refuses on unread.

Run the mutants singly and in pairs. For any cover you disclose, build the input that reds the covered guard with the cover intact.

**Measure:**
- the census door's 90-test set (`TMP_GATE`), before and after;
- topo, sweep and editor-core's at-rest rows;
- the tour walk.

List every move. A move from `Embedded`/finished to a refusal must each be a wrong-side pair. Name its body and show its wedges overlap. Any other move is a finding: stop and report it, and do not re-pin it.

**Out of scope:**
- The tier-3 hand-off (`work/embedcorner/tier-3-hands-a-coincident-tie-to-the-gate.md`, parked on PR 7481 and on this row).
- The shared-bounds exemption's retirement.
- The point and edge–face lanes.

**If a genuine design question surfaces**, finish what is unambiguous and report it. Do not decide it.

**Report:** the frozen head, the PR number, the moves, the mutant table, CI, and the open items. Open the PR yourself, titled `embedcorner/confirm-reads-sides: …`. Its body follows the record format of the other EMBEDCORNER PRs, including main's known reds:
- cone-legs;
- `offer_rows::every_offered_tolerance_passes_just_below_it`;
- `square_search` (intermittent);
- the rounded-pocket slow row.
