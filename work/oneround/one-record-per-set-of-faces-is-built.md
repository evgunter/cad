---
id: one-record-per-set-of-faces-is-built
kind: unit
title: One record per set of faces is built: the kept record is the first in written order that every moving face reads Zero against (PR 7926's rule)
status: closed
opened: 2026-12-04
priority: P1
cost: H
refs: [8220, 8330, 8544, the-one-record-rule-leaves-its-mechanics-at-seven-sites-unsaid]
branch: oneround/one-record-rows-on-main
closed: 2026-12-11
pr: 8986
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


## Overtaken on main (2026-12-11)

While this unit's stage 1 (PR 8330) was in its fix pass, the TOPO
program built the rule on main: `crates/topo/README.md`,
`[topo.one-record]` (PR 8544, approved by Ev 2026-12-10; PRs 8550, 8925,
8924). The lane compared the two, item by item, and measured this unit's
bodies on base `877b48a052`, head `703639733` and main `c87e3da600`
(probes on `oneround/one-record-on-main-probes`, outputs under
`review/one-record-on-main/`):

- Main has the rule once (`one_record::mint`, `read_as_kept`, `chosen`,
  `mint_across`), the class reading over the moved cells and the face's
  own description, the merge, the half revolve and the n-ary door, each
  in another shape. Main's Boolean door only proposes; its output merge
  acts. Nothing is acted on at the door.
- On every probed body main answers as the base, except two the base
  refused (`OneRecordUncertified`) and main builds. The bodies only this
  unit's head refused (the walled body, the turned tool, the coaxial
  cylinders at 0.9ε) build on main. The bodies only this unit's head
  built (a wedge tilted ±0.5ε, a hundred-deep tool) refuse on main as
  they did on the base.

**Ruled:** PR 8330 does not merge and stage 2 is not built. The lane's
last pass (`oneround/one-record-rows-on-main`, against main) ports the
rows worth having as pins of main's answers and files what is true of
main on the owning programs' slates: the near-parallel pair as an edge's
description, two readings of "one carrier" side by side, the torus class
read over both whole tori, the revolve's untyped refusals, the door's
box-overlap pairs, and one design row for what Ev approved on PR 8220
and main does not do (a Boolean that glues before it computes). This
row closes when that PR lands.

## Closed (2026-12-11): retired unbuilt; main holds the rule, and this unit's bodies are pinned on main

The TOPO program built the rule on main during the usage outage as `crates/topo/README.md`'s `[topo.one-record]` (Ev's answer on PR 8544, 2026-12-10): the glue door proposes and the output merge acts on the class reading, where this unit acted at the Boolean's door. Its stage 1 (PR 8330, reviewed and through its fix pass) is not merged and is closed.

What this unit leaves on main is PR 8986 (`oneround/one-record-rows-on-main`, merged `76b90ae216`; tier: the orchestrator's read, since it changes no kernel code and its hosted gate and closure were green): the unit's bodies as rows asserting main's answers (two long tops beside a wall, coaxial cylinders end to end off axis, a run of three walls, a face carried along), two pins of answers that are wrong today, and one test-support door (`topo::test_support::class_reading`).

What main does not hold is filed where it lands:

- `work/topo/an-edge-between-near-parallel-records-stores-the-intersection-of-a-pair-whose-line-runs-elsewhere.md` (P1; pinned by a row that names it).
- `work/honeone/two-readings-of-one-carrier-stand-side-by-side-at-the-glue-and-the-class.md` and `work/honeone/a-torus-class-is-bounded-over-both-whole-tori-not-the-moving-faces-region.md` (P2; the second pinned).
- `work/lathe/a-revolves-class-no-record-holds-refuses-untyped.md` (P3), `work/partframes/the-glue-doors-pairs-come-from-box-overlap-with-no-touch-test.md` (P3).
- `work/onedoor/a-boolean-that-glues-before-it-computes.md` (P2, a design row stated as a problem).

Its dependent rows: `a-given-one-carrier-verdict-is-used-over-faces-it-was-not-read-over` and `defects-found-weighing-what-a-fold-may-carry` moved to ONEDOOR, open; `a-uses-mint-and-a-folds-given-decisions-take-the-shape-of-where-the-act-runs` moved to ONEDOOR as an issue (what PR 8242's review found still stands on main); `the-one-record-rule-leaves-its-mechanics-at-seven-sites-unsaid` stays here, parked on PR 8221's one open case.
