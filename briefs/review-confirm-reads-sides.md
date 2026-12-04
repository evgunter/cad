# EMBEDCORNER: review of confirm-reads-sides (PR 8222), single FULL

**What you review:** PR 8222, `embedcorner/confirm-reads-sides`, at the **frozen head named in your dispatch message**. Its base is `main`.
- The unit implements the first step of Ev's ruling on PR 8208 (DESIGN `[topology.tiers]` item 3): **the at-rest gate reads a coincidence's sides, backed by a record and nothing else, lines and arcs alike.** Read the ruling there, and the finished-body paragraph of `crates/topo/README.md`.
- The implementer brief is `briefs/confirm-reads-sides.md` on `origin/embedcorner/briefs`. Read it to see what was asked, and treat it as a hypothesis about the tree.
- The PR body states what the change makes true, the rows, the mutant table, the moves, the sweep and the measurements. Every claim below is drawn from it.

**Discipline:**
- `docs/prompts/reviewer-style-lane.md`, BY PATH. Read it in full; it is the standing second half of this review.
- **Foreground rule, both halves:** never arm waiters or background chains for your own builds or tests; launch any job over 600 s `setsid`-detached, then poll it in the foreground.
- Use a private `CARGO_TARGET_DIR` outside the worktree, and a private scratch directory. The session scratchpad is shared.
- Your commits use `git -c user.name=evgunter -c user.email=evgunter@gmail.com` and carry no Co-Authored-By trailer. No other email or personal identifier goes anywhere.
- Write the report to `review/confirm-reads-sides.md` on a branch `embedcorner/review-confirm-reads-sides`, push it, and send the orchestrator the commit via send_message. End your turn there. Do not poll on.

**Tier: single FULL review, on Opus 5.5** (Fable is out for this sitting, per Ev). The change tightens the gate. A wrong reading either refuses valid bodies or keeps passing wrong-side ones.

## Claims to falsify

Each claim needs a verdict of HOLDS or FALSIFIED, the evidence, and a confidence. Execute where you can: probes, mutants, rows. Reading alone is weaker evidence than a red row.

1. **It adds refusals only.** A record that confirmed before still confirms, unless its wedges overlap or do not read. No path to `Ok` is new. Read `census::confirm_edge_edge`, `confirm_only` and `confirm_records` against main.
2. **One wedge test, one span.** The gate reads with the census's own test, over the span `ee_meeting` gives on `ea`'s axis, exactly as pass 5 calls it. So the gate and tier 3′ cannot disagree on a recorded line pair. Look for a pair where they could disagree: span orientation, which edge is `ea`, a reversed record, an overlap whose ends are vertices. Build it as a probe if you can.
3. **`Sides::Unread` is sound where it is passed.**
   - The full census passes `Unread` because passes 5 and 5′ already read every certified overlap's sides, recorded ones included. Find a recorded overlap the census confirms but neither pass reads.
   - `RecordConfirm::meets` passes `Unread` because its callers ask about presence only. Check that every caller of `meets` and `faces_touch`, and any door that acts on their answer, relies on nothing about sides.
4. **"`Tier3Prime` on a body with a recorded wrong-side pair is impossible."** Try to break it:
   - a recorded crossing at a point, which the PR says is confirmed for the meeting only;
   - a curved run whose meeting and ends would read differently;
   - vertex records (`confirm_vertex_*`), which the sweep says read no material;
   - an overlap recorded on one edge pair while the wrong side is on another.

   If the claim is true only for some record kinds, say which, and say whether the PR's wording overclaims.
5. **The removals are clean.** `curved::curved_interiors_meet` and `reads_meet` had no other caller. Check benches, demos/tour, demos/wild, tools/* and python/ as well as the workspace.
6. **The 15 moves and the ruling.** The orchestrator ruled (a), re-pin, with conditions:
   - `LineWedges{Overlap}` stays live on an *unrecorded* overlap, with a pinned row showing it fires;
   - the PR names the pair for each moved row;
   - a "public error moves" heading lists the editor-core rows and any pncad-py error tag or message change;
   - each re-pinned row carries a one-line invariant note.

   Check each condition on the head. Then check the class claim: every one of the 15 is refusal to refusal and none came from finished or `Embedded`. Read the CI run on the head at step level, not job level.
7. **M6–M9 survive every gate row.** The PR argues that no reachable curved run reads differently at its meeting and ends, because every face at the circle is a surface of revolution about it. Try to falsify that. Look for a door that builds a face turning along a circle, or a band case where one point reads unread while another decides. If you find one, it is a missing row, and possibly a wrong verdict. If you do not, say whether the M6–M9 issue the lane was asked to file exists and says this.
8. **The measurement means what it says.** `TMPSIDES 0` on the 90-test census set and the tour walk is offered as "no verdict moved". Check on `embedcorner/confirm-reads-sides-measure` that the print sits on every path where the new reading can refuse. Check also that the set is the census door's set, so that 0 could have been non-zero.
9. **The sweep (§5).** Every `confirm_*` and every `ContactKind::EdgeEdge` match is dispositioned, and the vertex-record hits are on the censusread row. Run your own sweep, shaped differently, and name its blind spot.
10. **The README sentence** in "Where the code stands" says what the gate now reads and no more.

## Style

Read the whole of the largest file the diff touches (Q8). Check whether this fix mints a fresh instance of what it closes: a second wedge reader, or a second spelling of "which caller reads sides".

## Report

Lead with a verdict (LAND or FIX) and MAJOR/MINOR/NOTE counts. Then give one section per claim, then `## Style`. Mark each MAJOR as DEMONSTRATED or BY-INSPECTION. Keep the report to 150 lines or fewer.
