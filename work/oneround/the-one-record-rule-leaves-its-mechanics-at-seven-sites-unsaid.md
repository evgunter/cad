---
id: the-one-record-rule-leaves-its-mechanics-at-seven-sites-unsaid
kind: issue
title: PR 7926's rule leaves unsaid what seven sites do: a later member's record, the half revolve's reading, import, the tool-material fold, the pair door's other readers, the step's vertex-on-face read, an unheld merge run
status: closed
opened: 2026-12-04
priority: P1
cost: M
pr: 8221
branch: oneround/ev-import-keeps
refs: [8220]
closed: 2026-12-15
---


Found on 2026-12-04 by a read-only scoping of PR 7926's approved text (branch `oneround/ev-one-record-per-set`) against the code on `oneround/ev-sector-bound`. The rule (for every act that leaves several surface records on one, each face that would move is read against a candidate record over that face; the kept record is the first in written order that every such face reads Zero against; an n-ary operator decides it at its door before the fold) is approved; these are places where the text does not say what the code is to do. Each is weighed by designers before `one-record-per-set-of-faces-is-built` builds it; the weighing also says which are questions at all, and which are Ev's.

1. **A later member's record.** DM4: "The fold moves fragments of a set's faces onto its record". The three designers' own "Unchecked": "how a later-listed member's record reaches the first step that needs it". Unsaid: what a fold step does when the set's kept record belongs to a member not yet joined, so that neither operand's arena holds it (`boolean/nary.rs`: `run_members`, `given_pairs`, `MemberLineage`).
2. **The half revolve.** `[topo.one-record]`'s merge clause: a half revolve's two caps "are the act alone on the verdict the revolve takes there: topo's dihedral reading across the edge"; its token clause: a token is "minted only from readings of the kept record against each record it retires, over each face that moves". Unsaid: whether the dihedral reading (levered at the edge's wedge reach) is that reading or a face-against-record reading is owed as well, and whether the second cap's record is a candidate (the kept clause names only "the first cap's"). `sweep/src/revolve/partial.rs`, `Body::one_record_across`.
3. **Import.** The kept clause says "One rule computes it for every act"; the PR's list of acts omits import, whose sentences are unchanged. `step_import::one_record` keeps "the record that stands earlier in the DATA section", moves every face of the joined record, and REFUSES in band, where the rule says "An undecided reading passes a record over".
4. **The tool-material fold.** `[topo.cut-material]`, unchanged: "every step given the verdicts and judging no pair of its own". Unsaid: whether a carried contact record is a reading for the token clause, or the door (`nary::tool_material` / `cut_by_material`, reached on every `Subtract`) reads its sets.
5. **The pair door's other readers.** The rule binds "the Boolean's glue door"; the same public door (`carrier_pair_decided`, `carrier_pair_relation`, `carrier_pair_arm`) is read by the census, `contact_verify::rest_pair_verdict`, `holdings::on_carrier`, `reduce.rs`, the mid-operation levers `GluedPairs::reach_of` and editor-core's replay, over the ball of both faces. Unsaid: whether they keep that ball. DESIGN's canonical-places table says one reading per question. A consequence seen by reading, not run: `holdings::on_carrier` re-reads a finished face against a member face over the ball of both, and on a body the rule newly builds (flush tops at L = 100) should read `Distinct` and refuse the holding.
6. **The step's vertex-on-face read.** The PR's body says a plate with blocks at ±0.9 and a three-box chain "would build"; the defects row says today's refusals there come from `bool_vertex_face_side` (`boolean/reduce.rs`) reading a carrier far past its face. No sentence says what a step's vertex-on-face read against a set's face does. This one may be a measurement and not a question: build the bodies under the rule and see.
7. **An unheld run at the merge.** The kept clause: "where no record holds the act refuses". The merge has two regimes (`GroupRegime::RefusesTheCall`, `RecordsASkip`); which an unheld run takes is unsaid. Beside it, the merge clause still says "keeping the record `kept_of` keeps, else its arena-first member's", which names a function the rule deletes and contradicts the kept clause's "for a merge, the run's face order" ("the run's face order" is undefined: arena order is what a run is collected in today).

**Not a design question, recorded here so it is not lost: two approved texts collide.** PR 7926's T5 says "a definite sign over any extent that holds the one it was read over"; under PR 7948's accepted text a definite sign is the every-point claim, and that sentence is true only of the some-point one. The two branches also conflict textually in `crates/geom-core/README.md` "Float rounding" (both rewrite the sentence after "the least over all points is not owed"). The merged sentence is written when the texts meet, after the names are settled (`the-claims-over-an-extent-are-named-by-their-quantifier`).

**Weighed, 2026-12-04** (two designers, six rounds; the record is the design-fork row on PR 8220's branch and `work/oneround/log.md`). The seven sites are two decisions for Ev and follow-through on approved text.

- **With Ev, PR 8220:** the Boolean acts at its door, on its working copies of the operands, before it computes (sites 1, 6 and the in-operation readers of site 5 go away). Four sentences of mechanics change. The alternative, the act left in the fold with each in-step reader converted by hand, needs no ruling and is buildable.
- **With Ev, PR 8221:** import (site 3) forms its sets first and keeps by the rule in the file's order; DESIGN `[import]` step 3 (PR 7074) is amended for records of one locus. Inside it, one case with no recommendation: an undecided pair that nothing joins stays as two records, or refuses the file as today. The build is IMPORTGATE's (`work/importgate/import-one-record-joins-or-refuses-by-the-files-order-and-moves-other-facing-faces-unread.md`).
- **Settled without a ruling, to land with `one-record-per-set-of-faces-is-built`:**
  - Site 2, the half revolve: two readings. The dihedral reading across the axis edge decides what the edge stores, at the shared reach; the rule's own reading (the end cap against the start cap's record, over the end cap) mints the token. `[topo.one-record.merge]`'s half-revolve sentence is re-worded to say so; the kept clause's "the first cap's" stands. Today `one_record_across` calls neither: it uses `kept_of` and a reading-less mint.
  - Site 4, the tool-material fold: a union, so the same door decides its sets by the rule; the tool's contact records say which faces meet and never which record is kept.
  - Site 5, the at-rest readers (the census, the contact check behind an assemble) move no face and keep their reading; `Holdings::of_records` is handed the working copies, not the operands as given (`ops.rs`).
  - Site 7, the merge: a run no record holds refuses the call in both regimes; "the run's face order" is the body's face order; the stale `kept_of` sentence is re-worded with the code.
  - An eighth site in the family: the Boolean's own output merge (`merge_coplanar_faces_unjoined`) takes one-key runs only and refuses a value run, typed.
  - A gap the door-act opens: a member with two adjacent faces of its own in one set is not maximal after the act (`reduce::gate_maximal_faces`, `NonMaximalFaces`); the door follows the act with the merge's one-key surgery on its working copy.
  - C4's "every face its census moves" names a census PR 7926 deletes and is re-worded with the code.
- **Classes to count before the build lands (PR 7140's condition):** a member face certified whole where today only its surviving pieces are; an edge in a discarded part pushed into the band by the move; merge runs that drift.
- **Corrections to this row's own list:** the slab pair at L = 15 refuses at the pair door's ball round both faces, not at `bool_vertex_face_side`, so the door-act is not what makes it build; site 5's `holdings::on_carrier` consequence at L = 100 is not a live defect today (the glue and the holdings read the same ball) and becomes one only if holdings reads the operands as given after the rule; "the run's face order" was never undefined.
- **Also found, for the rows that own them:** `boolean/nary.rs` holds a private `struct PairVerdict<T>` beside the public `carrier_pair::PairVerdict` (two types, one name); `reduce::parents_distinct_from` acts on the ball reading's `Distinct`; after the rule the public merge's pair question (`faces_continue` over `pair_reach`) is stricter than the pair door's (`work/topo/the-merge-reads-two-planes-beside-the-face-pair-door-and-acts-on-a-bare-relation.md`).

**Answered in part, 2026-12-04.**
- **PR 8220, taken** (Ev: "i think this makes sense; it sounds simpler, at least"): the Boolean acts at its door. The four sentences are merged into PR 7926's branch (`oneround/ev-one-record-per-set`, `2708b46209`). `one-record-per-set-of-faces-is-built` no longer waits on this row.
- **PR 8221, its first decision taken** (Ev: "sure, this makes sense"): import keeps by the rule in the file's order. **Its open case is still with Ev**, who asked whether PR 8220 settles it; answered on the PR that it does not (the pair is in no set, so no rule keeps or moves anything). This row stays open, and carries its design flag, for that case alone.

**Read against main, 2026-12-11** (`origin/main` at `4b4f980aee`, after PR 8544; `one-record-per-set-of-faces-is-built` is retired as overtaken by main's `[topo.one-record]`, and PR 8220's door-act is not what main built). What each site is on main:

1. A later member's record: main decides every class before the fold (`nary::one_description_per_class`), so no step meets a set's kept record it does not hold. Answered by main.
2. The half revolve: `Body::one_record_across` mints through the class reading (`one_record::mint_across`) over the moved closure; its refusal reaches the user untyped (`work/lathe/a-revolves-class-no-record-holds-refuses-untyped.md`). Answered by main.
3. Import: unchanged on main (`step_import::one_record` refuses in band). Still with Ev on PR 8221 (open); the build is IMPORTGATE's row.
4. The tool-material fold: not re-read on main.
5. The pair door's other readers: unchanged; main's glue door keeps the ball over both faces and only proposes, and the class reading acts. The two readings side by side are `work/honeone/two-readings-of-one-carrier-stand-side-by-side-at-the-glue-and-the-class.md`.
6. The step's vertex-on-face read: moot on main (no act at the door).
7. An unheld run at the merge: typed (`MergeCoplanarError::ClassUnheld`) and classed as an inventory refusal (`merge_faces.rs`, the `E::ClassUnheld` arm beside `DescriptionUncertified`), so it refuses the call under `GroupRegime::RefusesTheCall` and records a skip under `RecordsASkip`, where the settlement on 2026-12-04 said both regimes refuse; the kept clause names the run's arena-first member's record. Answered by main, the other way on the regime.

What is left of this row is PR 8221's open case alone.

## Closed (2026-12-15)

The reading of 2026-12-11 leaves this row PR 8221's open case alone. Ev
answered it on 2026-12-12 ("sounds good!") and PR 8221 merged on
2026-12-15: an undecided pair on faces that share no edge stays two
records. The build is
`work/importgate/import-one-record-joins-or-refuses-by-the-files-order-and-moves-other-facing-faces-unread.md`,
now open.
