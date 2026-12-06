# Round 27: ERROR-DESIGN E4 and E11 item 4 ratify the opposite; exact words

Found by the orchestrator's sweep of the design pages, after round 26
went out. Neither of you has cited these, and the open-list entry you
both reworded is their footnote, not their text. `docs/ERROR-DESIGN.md`:

- **E4's heading**: "Sensitivity semantics: forward Dual<f64>, one
  seed per parameter, chamber-local and marked as such".
- **E4, Mechanism**: "∂m/∂pᵢ = evaluate the recipe at `Dual<f64>` with
  pᵢ seeded, others constant; n parameters ⇒ n independent passes
  (pure model; parallel under D9 idiom 1). The dual value channel is
  bit-identical to the f64 run (THE Dual contract), so every verdict —
  hence the topology — is the f64 build's: the sensitivity is of the
  as-built body, guaranteed."
- **E4, "Not in v1"**: "reverse mode; vector-forward — n forward
  passes are O(n·build), trivially parallel; both are performance
  additives (E11.4)."
- **E11 ("What the MVP does NOT do (loud)"), item 4**: "**No
  reverse-mode AD, no vector-forward duals** (E4) — performance
  additions, not semantic ones."
- DUAL-DESIGN DL2's rejected alternative: "wrong under multi-seeded
  vectors later (E11.4's door)."

The state you hold (several derivative slots per number, one build
per request up to the compiled count) is vector-forward by another
name, adopted for a semantic reason: one build carries every
parameter, so the base that is gated is the build that made the
derivatives. So it reverses a ratified non-goal, and the PR has to
say so to Ev and change these sentences.

Asked of each of you, briefly:

1. Is that reading right: does the state reverse E11 item 4's
   "no vector-forward duals" and E4's "one seed per parameter … n
   independent passes"? If you think E4 can stand, say what the state
   is that leaves it true.
2. Exact replacement words for: E4's heading; E4's Mechanism
   paragraph (note "is the f64 build's": under the state the verdicts
   are the base scalar's, made in the same build on the copied-out
   base); E4's "Not in v1"; E11 item 4; DL2's "(E11.4's door)" clause
   if it changes. Each factual sentence checked against the tree or
   against the signed DL3, and say which.
3. Check E4's remaining paragraphs (semantics honesty, certified tier)
   and E5 for anything else the state makes false. Say where you
   looked and what you did not read.
4. One sentence for Ev, plain words: what earlier decision this
   reverses and why.

If you have not yet answered round 26, answer both in one message.
