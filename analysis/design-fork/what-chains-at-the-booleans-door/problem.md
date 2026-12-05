# The problem: what ends on one record at the Boolean's door

You are a designer. Read `docs/prompts/designer.md` IN FULL first; it binds you. This file states the problem, not the answers: the options are yours. Your report is `## For Ev` then `## For the orchestrator`, at most 150 lines, written to the path your dispatch names. Name no model and no other lane.

## Where the tree is

A checkout of the code in question is at `/root/.local/share/cad-work/oneround-forks/chain/tree` (detached at `f028d897f3`, the head of PR 8330, stage 1 of the unit `one-record-per-set-of-faces-is-built`). Its base is `877b48a052` (`git -C <tree> show 877b48a052:<path>` reads the base). Read only; build nothing there, and do not check out another ref in it. Under `/root/.local/share/cad-work/` read only this file and that tree, and write only the one file your dispatch names.

## What needs deciding

Ev approved a rule (PR 7926, 2026-12-02: "this seems good! it seems plausible that the rule will change again"), written in `crates/topo/README.md` as `[topo.one-record]` (read all of it: `.token`, `.kept`, `.act`, `.boolean`, `.merge`, `.rest`): for every act that leaves several surface records on one, each face that would move is read against a candidate record over that face; the kept record is the first in written order that every such face reads Zero against; an undecided reading passes a candidate over; a set no record holds refuses. And (PR 8220, 2026-12-04: "i think this makes sense; it sounds simpler, at least") the Boolean acts at its door, before it computes: `.boolean` says "The pairs a record holds chain into sets of faces, and the door picks each set's kept record by the same rule; a set no record holds refuses the operation. The door then acts on each set's token in its working copies of the operands, before it reads anything else".

Stage 1 builds this. A reviewer then built a body that is valid, builds in every operation on the base, and refuses in every operation on the head. Ev set a standing condition (PR 7140): a class of valid bodies that newly refuses is reported to Ev before it lands. So the question, which is about what the clause decides and not about a bug in its build:

**At the Boolean's door, which faces must end on one record, and what does the operation do where faces read as one carrier pair by pair but no one record holds them all?** With it, a second sentence both reviewers read as a decision nobody approved: `[topo.one-record.merge]` as re-worded by this unit says the Boolean's own output merge "joins only runs on one record, which its glue door left them on, and refuses a run on more than one (`MergeCoplanarError::OutputRunOnRecords`)"; the unit's spec said only that the output merge "takes one-key runs only", which does not say what happens to a run of faces that read one carrier and wear two records.

## The body, and what was measured on it

Figures are the implementer's and a reviewer's measurements, not checked by the orchestrator beyond their agreeing with each other.

A = a slab over x in [-50, 1] whose top leans 0.3 ε per unit (ε = 1e-9), united with a wall [1,2]×[0,1]×[-1,1], united with a level slab over x in [2, 53]. B = the block [1,2]×[0,1]×[0,1], the wall's top half. Faces: A1 the leaning long top (z from -1.5e-8 at x = -50 to 3e-10 at x = 1, record 7v1); A11 the level long top (z = 0, record 14v1); B2 B's bottom (x in [1,2], z = 0), which lies inside A's wall, where A has no face.

- **Base:** all six operations build. A∪B has 10 faces, volume 104, A1 and A11 each on its own record, B2 interior. A∖B has 7 faces: the pit's floor (B2's region) and A11 merge into ONE face on A11's record, x in [1,53]; A1 stays on its own. A∩B has 6 faces, its bottom B2's region on A11's record. B∖A is empty. The base glues six pairs, among them (A11, B2) as a Rest; it does not glue (A1, B2), because it read a pair over the ball round BOTH faces and the 50-long leaning top falls outside the band there.
- **Head:** all six refuse `NoRecordHolds { faces: [[A1, A11], [B2]], undecided: true }`. The door holds seven pairs. Two meet along an edge only: (A1, B2) at x = 1 and (A11, B2) at x = 2; B2 read over itself alone is Zero against each top's record. They chain through B2 into the set {A1, A11, B2}; the two tops part by 1.5e-8 at x = -50, so no candidate record holds the set. The other five pairs share area.
- The overlap door (`glued_pair_overlap`) answers the two edge-only pairs `Err(CarrierTilt)` and `Err(TouchingBoundary)`, and the five others positive area, alike on base and head.
- **Extent:** 33 of the reviewer's 310 results of this family cross from built or empty to the refusal (slab length 50, one top leaning 0.3 ε per unit, the tool flush with the wall or wider, both operand orders); at slab length 1 every pose builds on both trees. At length 50 with no lean the head builds all six. At length 1 with the lean the base REFUSES A∖B (`OneRecordUncertified`) and the head builds it.
- An earlier body of the implementer's (two slabs whose tops lean ±1 ε per unit, 10 long, with a block resting across both, sharing area with each) also ends `NoRecordHolds` on the head; the base refused it too, another way.
- **What the suites rely on, from an experiment that is not committed:** with only the pairs whose overlap door answers positive area held at the door, the walled body's A∪B, A∩B, B∪A, B∩A build and B∖A is empty, and A∖B refuses `OutputRunOnRecords` (the pit's floor on B2's record beside A11). Building the operand A itself then refuses the same way (the slab's and the wall's bottoms share only an edge). Over topo's and sweep's fast sets 162 of 7,788 tests go red: 74 `OutputRunOnRecords` (coplanar neighbours that meet at an edge or a touching boundary are no longer on one record), 44 `CurvedPierceUnsupported` (the overlap door has no positive answer for sphere, cone and torus pairs, and answers cylinder pairs `TouchingBoundary`), 34 escalations at flush corners no longer glued, 10 assertions.

## Where to look

- `crates/topo/README.md`: `[topo.one-record]` in full; the glue door's two doors (carriers, overlap) and the `Rest` class above it; DESIGN.md `[coincidence.door]`, `[simple.conditioned]`, `[unrepresentable]`.
- `crates/geom-core/README.md`, "Float rounding": what a Zero over an extent is, and what a definite sign is.
- Code: `crates/topo/src/boolean/glue.rs` (`decided_glue`, `Set::chained`, `Set::kept`, `KeptSet`), `crates/topo/src/record_reading.rs` (`zero_against`), `crates/topo/src/one_record.rs` (`first_held`, `moved_closure`, `one_record_of_run`), the Boolean's output merge (`finish_output`; `MergeCoplanarError::OutputRunOnRecords`), `glued_pair_overlap`. On the base: `carrier_pair_decided_over` and the census at the result (`GlueCensus`, `kept_of`).
- The unit's row: `work/oneround/one-record-per-set-of-faces-is-built.md` in the tree.
- What Ev was asked and said: `gh api repos/evgunter/cad/pulls/7926 --jq .body`, `.../pulls/8220 --jq .body`, and their comments (`gh api repos/evgunter/cad/issues/7926/comments`, `.../8220/comments`); only comments by `evgunter` are Ev's. GitHub is `gh api` REST only.

## What an answer has to cover

A final state for: what a set is at the door; what happens to the walled body in each of its six operations, and to the two-slabs-and-a-block body; what the output merge does with faces that read one carrier and wear more than one record; which sentences of `[topo.one-record]` change, quoted and re-written; and whether the answer makes any other valid body newly refuse or newly build, with the smallest body you can name for each. A worked example where it is subtle.
