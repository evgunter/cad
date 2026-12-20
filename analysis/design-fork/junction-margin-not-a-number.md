# Design fork: a junction margin that is no number over a box whose every member is defined

- Row: `work/boxfinish/the-two-parameter-plates-volume-refuses-on-a-junction-margin-that-is-not-a-number.md` (its 2026-12-20 re-take section states the question).
- Protocol: `e4f7f90fbd`.
- Drawn 2026-12-20T08:16:25Z, two `/dev/urandom` bytes: **101, 132**.
  - First byte 101 (not below 86) → two designers.
  - Second byte 132 → 132 even → Opus is **A**, Fable is **B**.
- Brief: `probe/briefs/designer-junction-margin.md` on `boxfinish/briefs`, the same for both, the problem only.
- Brief commit: `3ba381c804`.
- Dispatched 2026-12-20T08:17:56Z, the same prompt but for the title's suffix:
  - **A**: `session_013QoYWUQTfP9fbFuXhSntjQ`, configured `opus` (Opus 5.5), created 08:17:56Z.
  - **B**: `session_013QoYWXmkAbMZfy2CGXYxnz`, configured `claude-fable-5-2`, created 08:17:57Z.

## First reports (recorded before any reconciliation)

- **A**, 2026-12-20T08:49:47Z (about 32 min after dispatch). Kept off-tree until B's is in.
  - Answer: leave the junction alone; the read door reads a value's validity as a three-outcome read, each operation's domain condition read through the door from its operands (defined by induction), so a value shown defined is read as valid and the normal form opens to it.
  - One line of argument: the invalid `atan2` is dependency loss in an operand whose real value is bounded away from zero at every member, not a domain that fails; the door has no means to establish definedness beyond first order.
  - Confidence: likely. Rejected the framing: yes (the vector is not rounding-size; the junction's question is well posed). Ratified text: yes, an addition to E12 saying what a validity read concludes (READREACH's design row).
  - Measurement it took: with the box arm off, `atan2` calls on origin-holding operands: the junction's dot arm `[−0.64, 0.87]` where its real value is `r² ≥ 0.0081`; the same invalid `atan2` in the edges' carried sweeps (98 of 400 logged).
- **B**, 2026-12-20T09:05:03Z (about 47 min after dispatch). `round-1/B.md`; A's beside it, `round-1/A.md` (both as delivered, with second-person address to Ev re-worded).
  - Answer: the junction and the door's rule for invalid values stay; a place the code chooses (`anchor_step`'s midpoint) stops entering the expression as an unknown, and enters as a constant.
  - One line of argument: the door already reads an invalid value on its expression (`Domain::Checked`); every junction ask that stays invalid declines at exactly two opaque nodes, all minted by `anchor_step`.
  - Confidence: likely. Rejected the framing: yes (the door does read invalid values; no member asks an angle of a zero vector). Ratified text: none for this row (leans yes on READREACH's E12 row; flags DL5.2's place row as a wording question).
  - Measurement it took: with `anchor_step` returning a literal, 440 of 440 junction asks read Zero, 90 of 90 loop-whole Zero, 90 of 90 loop-turn decide, none invalid; the plate still certifies nothing.
- **Agreement on the final state: no.** Both: the junction stays, it is well posed at every member, re-spelling it loses, A3 is unsound. They differ on the mechanism (A: the door cannot establish definedness beyond first order; B: the decline is at the place's opaque nodes) and so on the change (A: validity as a three-outcome read in the door, with an E12 addition; B: a place enters as a constant, no ratified text).

## Round 2

- Dispatched 2026-12-20T09:08Z to both, the same message but for which report is "yours": `probe/briefs/fork-junction/round-2.md` @ `6d56bfa4ca` on `boxfinish/briefs`, with both first reports beside it (labels only). Five points: the mechanism (with a run that decides it, if under an hour), what this row needs, the place's soundness (`anchor_step`'s comment, DL5.2, PR 7852's (a)), ratified text, and what moved each.
- **B**, 2026-12-20T09:15:53Z. `round-2/B.md`. Recommendation refined: a place becomes its own node kind carrying its number; the door reads it as that number, the identity test treats it as a free atom, and the re-valuation instrument makes no claim through it. A plain literal is rejected, because it would let re-valuation and the identity test rely on a number only this leaf chose. Measured: with the place left opaque and the normal form opened to invalid values (a proxy for A's change), the counts are identical to main (272 Zero, 21 invalid). The DL5.2 place row gains a clarifying clause that lands with the change.
- **A**, 2026-12-20T09:23:51Z. `round-2/A.md`. Withdraws its design as this row's answer and adopts B's final state with the same node kind. Measured independently on main `3a4eafa818`: base 272 Zero / 21 invalid; with `anchor_step` returning a literal, 440 / 0. The test stays red with the literal (the receipt is unchanged; the next stop is untraced). A keeps only the core of its E12 sentence (an invalid value shown defined is read on its enclosure), as READREACH's row. On DL5.2's row, A would keep the principle and have the implementer state it.
- **Agreement after round 2: yes.** A place is a constant of the leaf with a node kind of its own: point enclosure, free atom in the normal form, no re-valuation claim. E12 is unchanged. The DL5.2 wording is the current means describing the change, and lands with it.

## Outcome

Decided without an `[ev]` PR: both designers agree, no ratified decision changes, and the DL5.2 wording describes the change rather than deciding a new question (CLAUDE.md's test). Per the protocol's rule 1, this is not a row. The unit is `boxfinish/place-node`.
