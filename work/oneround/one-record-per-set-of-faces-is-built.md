---
id: one-record-per-set-of-faces-is-built
kind: unit
title: One record per set of faces is built: the kept record is the first in written order that every moving face reads Zero against (PR 7926's rule)
status: dispatched
opened: 2026-12-04
priority: P1
cost: H
refs: [8220, the-one-record-rule-leaves-its-mechanics-at-seven-sites-unsaid]
branch: oneround/one-record-rule
pr: 8330
---


The unit that builds PR 7926's rule, approved by Ev on 2026-12-02 ("this seems good! it seems plausible that the rule will change again, since it's already gone through a few iterations, but this change makes sense"). Its PR goes against the PR's own branch, `oneround/ev-one-record-per-set`, which stays open until this code joins it.

**Waits on** `a-one-carrier-verdict-holds-what-it-read-and-actors-take-a-use-checked-by-keys` (its types are this unit's inputs: the use checked by keys and a token that retires several records; the two units rewrite the same eight files and are not built concurrently) and it is built with the act at the Boolean's door (Ev, PR 8220, 2026-12-04; the mechanics settled without a ruling are listed on `the-one-record-rule-leaves-its-mechanics-at-seven-sites-unsaid`, whose one case still with Ev is import's and does not gate this unit).

**What it builds** (scoped 2026-12-04, read not run, on `oneround/ev-sector-bound`):

- **The rule, once.** `one_record::kept_of` and `worn_outside` (a census of keys; callers `glue::GlueCensus::of`, `Body::one_record_across`, `Body::one_record_of_run`) go. In their place: candidates in written order; each moving face and each face of its moved closure read over itself; the first candidate all read Zero against; an undecided reading passes a candidate over; none holding refuses.
- **The reading**: one face against one record, over that face (`carrier_pair::verdict::read`; `Over::Moved`, `glue_extent` and `carrier_pair_decided_over` go).
- **The pair door** (`glue::decided_glue`): candidates per pair, held pairs chained into sets, a kept record per set, a typed refusal for a set no record holds; `Glued::OneCarrier { kept: Operand }` stops being an operand; one token per set; the drop-and-reread loop goes.
- **The n-ary doors** (`nary::run_members`, between the judgement loop and the fold; and the tool-material fold): sets from the judged one-carrier verdicts, candidates in member order then face order, readings on member bodies at rest; `SameCarrier::carried` goes.
- **The merge** (`merge_coplanar_faces_staged` to `one_record_of_run`) and **the half revolve** (`one_record_across`).

It may be cut into two stacked stages at dispatch: the rule, the reading and the two-operand acts; then the n-ary door's sets and the fold's carrying.

**It closes, of `defects-found-weighing-what-a-fold-may-carry`:** the fold acting on unread record pairs, the merge's run, the half revolve's closure (subject to the mechanics row), `GlueVerdict::of_rows` dropping apart rows, the pair boolean reading a ball round both. Not: `bool_vertex_face_side` past its face, one solid's surface on two records within ε, curved carriers and a given tangency.

**Tier** (set 2026-12-04, before any draw): H; DUAL review, a concurrent pair: it changes which description every glue keeps, across the pair door, the n-ary door, the merge and a sweep. **Owed before it lands:** every class of valid body that newly refuses is reported to Ev first (PR 7140). Candidates seen by reading: a member face whose discarded part stands past the band off the kept record; a face within a hair of ε; holdings and names on a body the rule newly builds; a fold step whose output merge meets a distinct-record pair outside every set; a subtract through the tool-material fold, an n-ary intersect, curved sets and the half revolve, none of which the designers ran. The designers' probe bodies (three slabs with flush tops at L = 1 and 100 in all six orders, the plate with blocks, the three-box chain, the peg in a two-segment bore, the two-footed block) are its rows. It mints no public name for the some-point claim before the naming row is settled.

## The names, answered (PR 8214, 2026-12-04)

The rule's text says a candidate record is "ruled out by a definite reading"; under the names Ev took it is "ruled out by a `SomeNonzero`" (a known point of the face past the band off the candidate), and a face it keeps reads `AllZero` against the kept record over that face. The sentence changes with this unit's text, where PR 7926's branch and PR 7948's (now carrying PR 8214's text) both rewrite the sentence after "the least over all points is not owed" in `crates/geom-core/README.md`, "Float rounding": one merged sentence is owed when the second of the two branches lands on the base.

## The record lineage is this unit's to build, with its reader

The verdict/use unit built a record lineage beside `MemberLineage` and took it out at its review (PR 8242, 2026-12-05): it had no reader, and its one row passed under a wrong implementation. What both reviews found it needs, for this unit to write with the rule that reads it:

- **The member's key, from the member's arena.** Its row's three cubes were built alike, so every arena numbered its records alike and the row passed with the accumulation's key in place of the member's. A row for it needs members whose arenas number differently (a member with a face, or a surface, minted before the one read).
- **A function to the kept description, not a set.** Read off the faces' lineage, an accumulation record "is" every member record its wearers descend from: after a glue that is two members' records, with nothing to say whose description the accumulation holds, which is what "the first candidate in written order" needs.
- **A member whose face the lump dropped.** A member's copy of a coincident face that the lump drops is no face of the accumulation and so absent from a lineage read off faces, though the pass judged it one carrier with the set.
- **By key, never by value**: two members' identical copies read an exact Zero at `f64` and an enclosure at the box scalars (the note in `edge_wedge::one_surface_seam`).

**Records a merge retires with no door verdict, unmarked.** The same review took the token's reading out (`Reading::Unread` with it), so nothing now marks that `Body::run_token` retires records on the merge's own margins with no verdict of the face-pair door behind it, and `OneRecord::retiring` and `Retired::new` are `pub(crate)` and take any keys (three production callers: the Boolean's result lowering, `Body::run_token` and `Body::one_record_across`; and `merge_faces`' test door). This unit closes it: the door-act mints the set's one record from the rule's readings, and a token minted elsewhere has no door to come through.


## Dispatched in two stages (2026-12-05)

The verdict/use unit landed in `oneround/ev-sector-bound` on 2026-12-05 (PR 8242), so this unit no longer waits. One lane, two stacked PRs against `oneround/ev-one-record-per-set`, each reviewed as it is ready; the lane confirms or corrects this cut after its read of the tree and before it builds.

**Stage 1, branch `oneround/one-record-rule`: the rule once, the reading, and the acts that have no fold.**

- The rule as one function over candidates in written order, with its typed refusal for a set no record holds and an undecided reading passing a candidate over.
- The reading: one face against one record, over that face. `Over::Moved`, `glue_extent` and `carrier_pair_decided_over` go where their last caller is converted.
- The pair door (`glue::decided_glue`): candidates per pair, held pairs chained into sets, one kept record and one token per set; the act runs at the Boolean's door on its working copies before it computes (Ev, PR 8220), followed by the merge's one-key surgery where a member is left with two adjacent faces of one set; `Glued::OneCarrier { kept: Operand }` stops being an operand; the drop-and-reread loop goes; `Holdings::of_records` is handed the working copies.
- The merge (`merge_coplanar_faces_staged` to `one_record_of_run`; an unheld run refuses the call in both regimes; the Boolean's own output merge takes one-key runs only) and the half revolve (`one_record_across`: the dihedral reading decides what the edge stores, the rule's own reading of the end cap against the start cap's record mints the token).
- The use's one private mint becomes "the two faces wear one record by lineage", refusing the cases `a-uses-mint-and-a-folds-given-decisions-take-the-shape-of-where-the-act-runs` lists (another body with the same keys; a record moved after the check); a token is minted by the rule's readings and by no other door (`OneRecord::retiring` and `Retired::new` lose their open callers).
- `kept_of` and `worn_outside` go when their last caller does; if the n-ary door still calls one at the end of stage 1, the PR says so and stage 2 deletes it.
- The README sentences the settled mechanics re-word (`the-one-record-rule-leaves-its-mechanics-at-seven-sites-unsaid`: the half-revolve sentence of `[topo.one-record.merge]`, the stale `kept_of` sentence, C4's census) land with the code that makes them true.

**Stage 2, branch `oneround/one-record-nary`, stacked on stage 1:** the n-ary door's sets (`nary::run_members`, between the judgement loop and the fold) and the tool-material fold's; candidates in member order then face order, read on member bodies at rest; `SameCarrier::carried` and a one-carrier pair's `GivenDecision::{Rest, Continuation}` go; the record lineage with the reader that needs it, built as this row's lineage section says.

**What stage 1 (PR 8330) leaves for stage 2, each with its functions** (so a successor finds them without the PR body):

- **Interim 1, a fold step's given pairs acted on at the result on a census of keys:** `boolean::glue::GlueCensus::of`, `one_record::kept_of`, `one_record::worn_outside`, `OneRecord::of_given_census`, and the given-pair arm of `boolean::ops::OneRecordTokens::of_result`. Stage 2 deletes them with the n-ary door's sets.
- **Interim 2, a fold step's output merge keeping by the rule on the value runs it reads:** `Body::merge_coplanar_faces_unjoined` chosen in `boolean::ops::finish_output` by `OneRecordTokens::given`. Stage 2 removes it; the fold step's output merge then is the Boolean's, whatever PR 8351 decides that is.
- **The merge's one-key surgery after the door's act,** for a member left with two adjacent faces of one set: its own row, `the-door-act-leaves-a-member-with-two-adjacent-faces-of-one-set-unmerged` (P1), unless PR 8351's answer on sets makes it part of the door.
- **The result's identification of a set's two keys is consumed by an act, not by seeding the graft** (`boolean::glue::Seed`, read in `OneRecordTokens::of_result`): a deviation from PR 8220's "key-only identification with no act". Under ∖ the reverted B copy of a plane is its frame run back, and the graft re-certifies edge descriptions against surface keys, so a seeded graft would put B's edge charts into A's chart unrestated. The record lineage stage 2 builds is where a key-only identification would live; stage 2 says whether it replaces the act.
- **`boolean::glue::decided_glue` is about 270 lines holding five jobs** (the circle guard, the per-pair candidates, the sets, the act, the held pairs' verdicts). Stage 2 rewrites the door, its sets chaining by PR 8351's answer and the n-ary door sharing them, so it splits the door there: the guard, the sets and the act each a function of their own, the sets' definition one function behind the one reader in `one_record`.

**Rides with this unit:** `a-given-glues-checks-run-through-the-actor-in-no-row`. Each of its four unpinned checks either goes with the code a stage deletes, named in that stage's PR, or gets its row in the stage that keeps it.

**Aware of:** `oneround/link-departure` (in flight on `oneround/ev-sector-bound`) rewrites the cones and their readers and calls into `boolean::sectors::fans`, `vtxfac::cone_classes` and `recl::resolve_edge_edge`; it touches no glue, token or merge code. Where this unit edits `recl.rs` or `vtxfac.rs` it is another function of a shared file.

**Evidence owed, each stage:** the designers' probe bodies as rows (three slabs with flush tops at L = 1 and 100 in all six orders, the plate with blocks at ±0.9, the three-box chain, the peg in a two-segment bore, the two-footed block; their constructions are in the bodies of PRs 7926 and 8220), each asserting which record is kept and that the body builds or refuses as the rule says; a per-test differential against the base on topo, sweep, editor-core and step-import at 1e-9 and 1e-12 with every test that moves named and explained; a count of each class the mechanics row asks to be counted (a member face certified whole where today only its surviving pieces are; an edge in a discarded part pushed into the band by the move; merge runs that drift); and, before the PR is opened for review, a report to the orchestrator of every class of valid body that newly refuses, with the smallest body that shows it (Ev's condition on PR 7140: it goes to Ev before it lands).
