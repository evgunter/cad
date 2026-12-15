# Design question: the second-order arm of a face pair whose meet is only the touch locus

You are a designer lane. Read `docs/prompts/designer.md` IN FULL first, by path; it binds you. Then:
- `CLAUDE.md`;
- `crates/topo/README.md`: the census/verdict paragraph ending "A coincidence makes the two cells one over all of both, so it is read over their union." (the sentence "A touch is used only on its locus, so a face–face tangency is read over the two faces' meet (the region both can occupy), at the door that records it and at rest alike.");
- `crates/geom-core/README.md`: the lever paragraph ("A lever is never shorter than the region its verdict governs...") and "The consumed extent" (`geom_brep::Reach`) whole;
- PR 9314, branch `origin/heldrecords/at-rest-table-reach` (head b99e2b6130): its diff against main, its PR body, and the row `work/heldrecords/the-at-rest-tangent-table-levers-at-the-overlap-alone.md` read whole on that branch. Its earlier head d281d2192d (`across` = `Cover::range_about` of `Cover::meet`) and its current head (the box-capped arm) are two built attempts, not constraints;
- `briefs/review-at-rest-table-reach-delta.md` on `origin/heldrecords/briefs`, for what the delta review found at d281d2192d;
- the code under `contact_tangent_second_order` and the at-rest table it serves; `circle_split` and its seam phase in the fixtures.

Use `git log --all -S'<short phrase>' -- <file>` to find who wrote ratified text and whether Ev asked for it.

**The problem.** A face–face tangency is read over the two faces' meet. The second-order verdict needs an arm across the locus: how far the two faces run beside each other off the touch line, which is where their separation grows quadratically and is held against the band.

1. **Reading the meet as a range is too long.** At d281d2192d, `across` was the range of `Cover::meet` about the locus. The delta review showed that the cover of each face reaches past what the pair shares. On an offset-window bore, this gave a definite `CuspEdgesMissing` that the geometry does not support (MAJOR-1).
2. **Capping it at the meet's box breaks kissing pairs.** The current head caps the arm at the box of the meet measured across the locus. Take two cylinders kissing along a ruling, each with its seam on that ruling (`circle_split(..., phase 0)`, the default in many fixtures). Each wall splits into half-walls, and the pair "A-upper × B-lower" shares only the ruling. The box has zero width across the locus, so `across` = 0. The margin then reads 0.0, and the door refuses `Escalated(Coincidence(Contact))`. Measured built→refused:
   - sweep `a_*` at the default ε went from 17 to 33 red, including `a_line_contact_band_is_minted_whatever_its_seams::a_seam_on_the_line_and_one_in_the_crescent_build_alike` and `a_line_contact_carves_alike_whatever_its_seams::*`;
   - at 1e-12, `[h-q]` gained 3 and `[r-z]` gained 8.

   The probe runs are on refs `heldrecords/arr-r4-*`.

The orchestrator has said not to lever at "each face's own reach" without a ruling, since that is not the meet. The ratified text says the touch is read over the meet. It does not say what the second order's arm is when the meet has no width off the locus. It also does not say whether a pair of half-walls, which a seam split made out of one tangency, is read as its own pair at all.

**What needs deciding:** as a final state of the code, two things:
- what extent the second-order verdict of a face–face tangency reads its arm from, so that it is sound on the offset-window bore and the seam-split kissing pair alike;
- what the ratified text says about it.

The question may sit at another layer. For example, it may be the pair's identity, where the census sees one tangency or several, or what "meet" means for faces that are fragments of one carrier's wall. That is yours to judge.

Constraints:
- Read only. Change nothing, push nothing, and write nothing in the repo or the session scratchpad.
- Private scratch: `~/.local/share/cad-work/heldrecords/meet-across-designer-<your letter>/`. Do not read anything else under `~/.local/share/cad-work/heldrecords/`.
- Report per `docs/prompts/designer.md` §5, ≤150 lines, by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, as plain text with no shell substitutions, then stop.
