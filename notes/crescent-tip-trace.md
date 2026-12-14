# Crescent-tip trace (P0 re-band check), verbatim lane report

Lane `session_018u3gVGa2y6JZMKL3YW12SF` (Opus 5.5), brief `briefs/trace-crescent-tip.md` @ `8a6b276e2e`, delivered 2026-12-14 23:41Z. Nothing committed on `embed/crescent-tip`.

crescent-tip lane (embed/crescent-tip, off main b88f36e7e5). RESULT: these bodies' tip IS stated by the topology, through a confirmed edge-edge contact record. The finding misreads a recorded tie as unbacked; this is no live wrong answer on main. Recommend: close or re-band the row, and hand the two rows to EMBEDGATE (PR 8650) as witnesses. Nothing committed; the branch has no commits and nothing was pushed. The probe diff, notes and logs are under the lane's scratchpad (/tmp/claude-0/s/217929381712/scratchpad/crescent-*). Probes were applied uncommitted and reverted.

1. REPRODUCTION ON MAIN (the row's command; records-free clearance::embedded over all 12 faces, DEFAULT_MAX_CELL_DEPTH, 65,536 pairs, f64, default eps; both rows PASS)
- 24 of 24 Built unions (12 crescent, 12 turned tip) read Refused(Budget(Pairs)): at (12v1,13v1) for A∪B and at (9v3,12v1) for B∪A. None read Crosses on main. 12v1 is the hole's long-arc wall and 13v1 its chord wall. They are adjacent across the vertical edge at the ±3s vertex, a wedge of about 3e-5 rad. That is the shallow-wedge budget class (the EMBED rows on a sine of 5e-5), not the tip.
- A gate dump (env-gated eprintln in AtRestBody::validate) shows the same structure in every Built union. In "both, s=1e-5" A∪B, four edges join vertices 5v1 and 6v1:
  - 1v1: Line; boss chord wall 3v1 | boss floor over the hole 6v1.
  - 24v1: Line; plate top 5v3 | hole chord wall 13v1. Its midpoint is 3e-11 from 1v1's.
  - 9v1 and 11v1: the boss's and the hole's long arcs (midpoints at x=-0.3 and x=0.1). Not coincident.
  This is a non-manifold edge: the boss wedge and the plate wedge touch along the tip segment.

2. HOW THE FINISH PASSES THEM: a record over the tip vouches for the pair, and the census confirms it.
- Tier 3 hands on the coincidence (tied_vertex.rs tied_vertex_errors, Settled::Coincident, about line 611). A∪B: Coincident{5v1,[1v1,24v1]}. B∪A: {13v1,[17v3,18v1]}.
- The body holds EdgeEdge(1v1,24v1), or EdgeEdge(17v3,18v1) in B∪A. census::unbacked (confirm_only.rs about line 102) therefore finds it backed. confirm_only reads its sides (Reading::Sides) and confirms: no_lane [], Bar::of_gate gives Tier3Prime (validate.rs about lines 11960-11993; run 5 on "both, s=1e-5", 4 of 4 gates).
- Turned tip φ=0.7/2: the tip vertices are two keys tied by VertexVertex records, plus EdgeEdge(18v1,19v1) or (1v1,24v1). Tier 3 hands on nothing there.
- Main's gate never asks clearance::embedded. A records-free re-read, by construction, reads every recorded tie as a meeting. That explains contact-depth's Crosses: each witness pair in the row (3v1/13v1, 8v1/9v3, the fold pairs 6v1/13v1 and 8v1/13v1) is two of the four faces around the recorded pair.

3. WHERE THE BOOLEAN MAKES TWO EDGES: deliberately, as ratified.
- The reduction reads the touch along a line at both vertex pairs in touch_rows (boolean/mod.rs, about line 8278: EeContact when both edges are lines). The result's carry records it in the "Records of two edges or faces" loop of boolean/ops.rs (about lines 6491-6503, record()).
- DESIGN.md [topology.tiers] tier 3′ says "touch through distinct entities"; a solid meets itself only at its ties, "any other touch is its contact record". [topology.conventions] says a piece that touches itself stays one solid. The edges are not joined because the half-edge model has no 4-face edge. The record is the representation the design chose; no tolerance, key or order goes wrong here.

4. OPTIONS
a) The boolean joins the two edges into one shared edge. That needs a non-manifold (4-use) edge, which the entity model lacks. It changes the tier 3′ clause ("distinct entities") and [topology.records]: ratified, needs Ev. It moves the 24 Built pins (topology changes) and every edge-edge record row. Owners: boolean/mod.rs and ops.rs belong to cleavetail, heldrecords, onedoor and others; the entity model is topo-wide. Not recommended.
b) The boolean refuses typed at the tip. The 24 Built pins go to a refusal, and the result is a regression: a valid self-touching solid that the design says to record. It contradicts the ratified rule that a touch an op decides is recorded. Same owners. Not recommended.
c) The finish refuses what no record backs. It does already: census::unbacked. Here a record backs the pair, so this moves no row and fixes nothing.
d) What the row actually wants is a gate that asks the embedding question and reads a confirmed EdgeEdge record as a tie. That is EMBEDGATE's work in flight: the-at-rest-gate-certifies-embedding (P0, embedgate/gate) and PR 8650, the-gate-reads-a-confirmed-contact-record-as-a-tie. PR 8650's census::self_ties reads "two line edges a record ties, whose ends are one vertex [or] two vertices a record ties" as one shared edge, which covers both shapes seen here. It changes no ratified clause; it implements Ev's ties rule from PR 8574.

RECOMMENDATION: close a-sound-crescent-tip-body-carries-two-coincident-unshared-edges as not a defect, or take it down from P0 to evidence. Its premise, that no record backs the edges, fails: confirmed record, Tier3Prime. Send both rows to EMBEDGATE as witnesses for PR 8650 and the gate: measure them on embedgate/record-ties merged with gate, where they should read the tip as a shared edge. The one thing left to watch is main's Budget(Pairs) at the 12v1/13v1 shallow wedge, which the gate would refuse until the shallow-wedge rows land. Check whether that class is already filed before filing it again. I filed nothing, as the brief says.
