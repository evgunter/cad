# Reconciliation rounds (rule 5). Labels only.

## Round 1 (dispatched 2026-12-12 21:23Z)
Each designer was shown the other two first reports (branch `embedcorner/design-line-arc-junction-reports`, `ebffef962c`). Each was asked about unit identity and build order, Ev-now versus after-trace, and whether row 1 being stale changes anything.

- **B (21:25Z).** Moved by A's measurement (row 3 is now sure) and by C's validity argument: the edge-into-corner case is a body's tangency, so the text question is Ev's. B withdraws "no ratified text changes". Positions: hold C's distance tightening (no witness); the Ev question waits for the trace; leans C1.
- **C (21:25Z).** Moved by A's measurement, by the 20 Plane/Cylinder Crosses (the vertex-alone case is reached), by A and B's "the region is the face's, the zero is the pair's", and by row 1 being stale (its Z becomes conditional). Disagrees with A on rebuilding the straight half (EMBED's branch has it) and on the fact carrying an arm (side only, per "tier 3 keeps no run"). Ev question after the trace; leans C1, with no arm.
- **A (21:48Z).** Moved by PR 8624's clause (fix 1 is not new design) and by EMBED's branch, which A then measured: `embed/corner-order-up` `9485774b7` plus main takes row 3's 44 Crosses to Embedded. 16 inflection-ruling asks are left for the horn unit. Agrees: land 1a, then the horn, then the sharing-independent reading; hold C's Z. Ev question after a cheap trace; leans C1, with an arm.

**Outcome:** agreement on every dispatchable unit and its order. On the Ev question, all three lean to a tier 3 fact, to go after the trace. The one live split is whether the fact carries an arm (A) or the side only (C). That question goes in the `[ev]` PR after the trace, so no second round now.

**Tokens, round 1:**
- B: missing; the delivered message had no usage. Its session total is recorded at the end.
- C: output 5,180 (thinking 1,861).
- A: missing at this time. Its session total is recorded at the end.

## Round 2 (2026-12-13, after the crosses trace)
Each designer was shown `embedcorner/crosses-trace`'s finding. It is not live: PR 8930 exposed a first-order touching classification, which the ratified but unbuilt three distances fix (PR 8408).
- A moved to no arm.
- All three: the 20 Plane/Cylinder `Crosses` are evidence for PR 8408 only, and the case is the body's tangency, a tier 3 fact holding the side.
- Timing: B and C ask Ev now; A after the re-measure.

**Outcome:** agreed but for timing. `[ev]` PR 9070 opened with the agreed recommendation.

## Round 3 (2026-12-13, Ev's wording)
Ev approved the fact, side only (Q2). On Q1, Ev said to fix the wording if it was unclear. Ev then asked twice for a unifying principle in place of case lists:
- first, "what's the unifying principle we could state instead of these separate cases?";
- then, "ideally the first one would say what tier 3 is for, and the second one can still be bullets as long as it's clear why those and only those".

The orchestrator's first try (b070e71c15) still read as cases. Round 3 asked each designer for item 3 stated as tier 3's job and for bullets with an exhaustiveness criterion checked against the code.
- **A (15:58Z).** Item 3: tier 3 settles, once for every reader, what first order leaves open about the body's own shape. Bullets by the kinds of the two cells (face–face at an edge, edge–edge, edge–face, face–face at a vertex). Found that "two edges" is any two edges in the code (`tied_vertex::tied`), and that two faces at a vertex tangent along a sector are admitted and read by nothing.
- **B (15:58Z).** The same criterion and the same two findings, reached independently. B would name the face–face sector case as a known unread case and file a row.
- **C.** Did not answer: its session hit the Fable usage limit (resets 2026-12-19).

Reconciled by the orchestrator into ff72690c3d. A P3 row was filed for the sector case: `two-faces-at-a-vertex-tangent-along-a-sector-are-read-by-no-tier-3-fact`.

**Tokens, round 3:** not separately recorded; the session totals below include it.

## Outcome
Ev approved the round-3 text on PR 9070 (2026-12-14, "looks good!").

**Session totals (output tokens):** A 86,919; B 69,582; C 54,682.
