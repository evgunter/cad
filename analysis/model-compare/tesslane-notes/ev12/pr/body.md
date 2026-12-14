**Two decisions on `[mesh.sizing]`. Both designers recommend yes to both.**

1. **Add one paragraph: a face's rims and its lattice divide the turn about the face's axis as one.** A thin torus less a box refuses to mesh because the rim's chords and the lattice's lines are placed independently along the same axis, and a triangle between them then winds against the face. One shared division removes all three ways that happens. *Rejected:* widening the lattice-node removal (measured: it cures none of the three); dividing the rims together without making a rim's end a lattice line (65 of 100 control runs mesh; with the end lines all 100 do).
2. **Strike the lattice-node removal you approved on PR 8761 earlier today.** Built as signed, it meshes 2 of the 8 cells it was written for, and with the paragraph in, no measured face needs it. *Rejected:* keeping it beside the division (the same outcome on every cell measured, and one more correction round on 30 sphere faces).

The diff is the text: the new paragraph, the struck paragraph, and five small edits that follow from them (listed in the designers' text below). It costs 0.6% more triangles over the test set, and up to half again on small cut bodies.

![The three folds, and one division of the turn](https://raw.githubusercontent.com/evgunter/cad/4fdc14515bf81708c3a495ee615a1b8a94d17226/analysis/tesslane/one-division-diagram/division.png)

*A sketch, not a trace. Panels 1 to 3 are the three ways a triangle folds today; panel 4 is the same face with rims and lattice on one division.*

---

The text below is the two designers' own, one text from both. Each wrote a recommendation first without seeing the other's, and after reconciling they asked to send one; their first reports and every round, labelled A and B, are in the fork log's row and on the branch `analysis/tesslane/fork12-problem`.

@@FOR-EV@@

---

**Still being measured** (none of it changes a word of the diff; each says what it could change):
- The two counts in ⟦brackets⟧ above are from an earlier state of the probe and are being re-taken. They change those two figures only.
- Rim ends placed within rounding of a division point were run with the body scaled ×100 and moved +500 only; at ×1e3 and +1e6 the bodies are refused before meshing (`OutsideSessionBox`). Near-threshold cells are running now. A failure there would change the "no tolerance is read" bullet, and would come back to you.
- One ×100 cell takes one δ-correction round under the wider clearance box. Traced: the box no longer lays four nodes that stood 0.018° from a boundary point, and the four triangles beside them read 1.04 δ and are corrected. That is the correction doing its job; the unit pins the cell.

Every figure here is from a probe branch that never merges; the unit that builds this re-measures, and anything that moves is reported on its PR.

**On a yes:** the removal's code comes out of PR 9308 and the division is built there; this PR merges into `tesslane/ev-rim-chord-fold` and reaches main with PR 8761.

Evidence, corrected figures and the unit's row list: `work/tesslane/log.md`, the entry of 2026-12-14 headed "Fork 12".

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B1cF4p5C8uaoTcK91p
