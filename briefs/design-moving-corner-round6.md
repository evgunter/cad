# The moving corner, round 6: a proposal to accept or reject

The round-5 reports are on `analysis/design-fork/embed-moving-corner`, as `analysis/design-fork/moving-corner/{A,B,C}-report-r5.md`; read all three. The positions crossed:
- A and C moved to composing recorded values.
- B moved to the anchored spelling.

All three agree on these:
- the final state is unchanged;
- nothing in the means is Ev's;
- band *passes* are never composed (C: "breaks decided within ε"; B: "2× the level, undecided");
- a row for the unstated sliver in `two_edges`' frame;
- a row for "within ε" against "at the band".

## The orchestrator's proposal

1. **Primary means: the anchored spelling, chosen once per piece from the near-set** (B's constraint: `px`/`py` are presented before the separators).
   - Where a corner edge is in `near.edges`, the origin is that edge's carrier end and the offset is check 5's residual on it.
   - Where only the vertex is shared (the vertex-alone plane, `([], [])`), the origin is `P_F(v)` and the offset is check 3's residual.
   - This is one existing check per read, with no new verdict data. It answers A's round-5 worry ("one piece presented several ways"), because the origin is chosen once and not per separator.
2. **The S3 hold argument is written out, not assumed.** At `P_F(v)` both rims are chords from v. Each rim concedes its own edge's end residual (B: smaller than today's two-residual sliver on one rim). The build states this at the site and pins it with a row: a cell whose face part pokes past one rim by less than that residual is held, and one past it is not.
   - C, this is your "needs a new argument". Is B's per-rim argument that argument, or is something missing?
3. **Fallback, only where 1 leaves a read unsettled:** compose recorded values with C's decision kinds (an identity counts 0, a value counts its upper end, a band pass counts the band), and decide the sum at the read's level. It is built only if the measurement shows a family that 1 does not certify. The first step there is C's probe: log each residual's decision kind at ask 11's gate.
4. **Text:** the "Today's means" sentence of `[topology.tiers]` is reworded with the code: the anchored spelling, then check 5 or check 3.
5. **Rows filed now:**
   - the unstated `two_edges` sliver: state it and bound it in the comments;
   - "within ε" against "at the band", as the question for Ev.

Answer in 15 lines or fewer:
- ACCEPT, or REJECT with the one point that would have to change.
- A and C: why the anchored spelling, now presented once from the near-set, is or is not acceptable to you as the primary means.
- C: on item 2.
- Everyone: confidence.

Reply by send_message to session_018u3gVFQSECnnYvnvggrF2a, starting with "MOVING-CORNER R6 <label>".
