---
id: defects-found-weighing-what-a-fold-may-carry
kind: issue
title: Defects found by three designers weighing what an n-ary fold may carry: acts on record pairs no verdict read, carrier reads where the face is not, a debug panic in the holdings read, one solid's surface left on two records within eps
status: open
opened: 2026-11-30
priority: P1
cost: M
refs: [unsourced-levers-await-a-source]
---


Found on 2026-11-30 by the three designers weighing the question on `[ev]` PR 7926 (`analysis/design-fork/given-whole-face-verdicts`), each reading `oneround/ev-sector-bound` at `6c3b32ef57`; one of them ran the bodies named below on that tree's code (the probe's source is on the analysis branch, `gvprobe-round2/main-final.rs`). Listed here so that they outlive the reports. The unit that builds PR 7926's rule closes the ones the rule removes; any left when it is cut gets its own row on the slate that owns its ground (`crates/topo/src/boolean/` is claimed by a dozen programs; ONEHOME holds `[topo.one-record]`).

**Acts on a pair of surface records no verdict read** (the question itself; RUN):

- The n-ary fold: after a glue a face of one member wears another member's record, and the next step is given a verdict that compared two other records and moves faces on it unread (`boolean::given_verdicts`, `ops::OneRecordTokens::of_result`, `GluedPair::census` with no kept side for a given pair). Three slabs with flush tops, one tilted 0.5ε per unit, through `topo::nary_boolean` in four member orders at two lengths: two build, one ends in `OneRecordUncertified` (which `[topo.one-record.act]` calls a kernel defect, so that sentence is not true of the fold on a values case), one panics, and at one length three of four orders refuse a union the fourth builds. No wrong body in any run.
- The merge's run: `merge_coplanar_faces` reads each adjacent pair over the ball of its own two faces and `Body::one_record_of_run` moves every record of the run onto one, on a token it writes out itself. Three adjacent walls, each tilted a little more than the last: at 0.3ε per unit they merge with a corner 0.90ε off a record never read against it; at 0.7ε per unit the merge ends in `OneRecordUncertified`.
- `nary::tool_parts` turns a carried contact record into "one carrier, opposed" on reading only that both faces are planar (by reading).
- The half revolve: `Body::one_record_across` moves `moved_closure` past the two faces `edge_wedge_read` read (by reading, by two designers; unchecked by the third).
- `nary::MemberLineage`'s doc ("a superset is harmless: a verdict decides a carrier pair") is false once an act has re-recorded a face.
- `GlueVerdict::of_rows` keeps only the glued rows, so a pairwise judgement that two faces are apart never reaches a step that glues them through a third.

**A carrier read where its face is not** (RUN):

- `bool_vertex_face_side` under a spent declaration reads an accumulation vertex against the joining face's carrier far past that face (a slab's far corner against a tilted plane 8ε away at x = 16, where that face ends at x = 0.5). It refuses three of four orders of a union the fourth builds, and it is what makes today's refusals on a plate with blocks at ±0.9 of the band and on a three-box chain the same in all six orders: a guard nobody designed.
- Its curved counterpart: a solid with one cylinder surface on two records (a drum with a notch, a small piece of a second drum in the notch, a bar) refuses in ten poses with axes in the undecided band or radii 0.5ε or more apart, before any finish: `VertexOnCurvedFace`, `Coincidence(Rim)`, `CurvedPierceUnsupported`, each a read of the other operand's cylinder at vertices and edges its face does not reach.

**A debug panic** (RUN): the holdings read, `overlap::place` → `Held::in_band`'s `debug_assert!` ("a point held on its face's carrier reads Negative"), from `nary::lift` → `overlap::region_meeting` (`overlap::overlap_as` when this ran), in order A, C, B of the three slabs at length 100. It holds a point on a member face's carrier "by the verdict that put both faces on one carrier", at a point that verdict never reached. A release build was not run.

**One solid's surface on two records within ε** (by reading; NOT shown by a run): a glue can leave it, today and under PR 7926's rule (an unread face keeps its record, PR 6511). The at-rest census reads two same-solid faces that share no edge when they are on two records and skips them on one (`census::sweep_same_solid_tangent_lines`, plane × cylinder and cylinder × cylinder only), and an escalation there is `CensusEscalated`. No body reaching that sweep with the two in band could be built (the union refuses first, above). One candidate remedy, weighed and left out of PR 7926 by all three: when a record is retired, also read its other faces against the kept record (Zero moves, apart stays, undecided rules the candidate out); it newly refuses a body that builds today (a two-footed block tilted 0.3ε per unit, one foot on a plate, the other 30 away and 9ε off the plate's plane, builds in both orders today).

**The pair boolean reads a ball round both faces** (RUN): a short slab tilted 0.5ε per unit beside a level one L long gives one top face at L = 1, a refusal at L = 15 and two top faces at L = 100. `work/hone/lever-a-declared-pair-by-its-contact-patch-not-both-whole-faces.md` (open since 2026-10-02) files the same lever; PR 7926's rule reads the face that moves.

**Not checked by anyone:** the fold step's own output merge (`merge_coplanar_faces_unjoined`) reading adjacent pairs on distinct records at the step's extent, which would be a step deciding a carrier pair on pieces; how a later-listed member's record reaches the first step that needs it; curved carriers and a given tangency under any of the above.

**A citation to correct where it is repeated:** PR 6511's comment of 2026-11-10 attributes "which one is arbitrary; the kernel keeps the first-written operand's" to Ev on PR 5838. Those words are not in PR 5838's comments, review comments or reviews. Ev's words on which description is kept are on PR 5780 (2026-10-27): "the principle here is basically 'well it's arbitrary and here are a bunch of bad ways to choose' and not 'yeah we definitely need to keep the first one' … i do think taking one carrier is simpler and fine".

P1 by `work/README.md` Priority (an order of members that refuses where another builds; a debug panic on valid members; no wrong answer shown).

**Read against main, 2026-12-11** (`origin/main` at `4b4f980aee`; the unit this row waited on is retired as overtaken by main's `[topo.one-record]`, so what it would have closed is listed here as it is on main). "Measured" means built on main's code on 2026-12-11; "not re-run" means read only.

- The n-ary fold's three slabs: main decides each class before the fold (`nary::one_description_per_class`). Not re-run in four orders.
- The merge's run of three walls: closed on main, measured. At 0.3ε per unit the class reading keeps the first record that holds over every moved cell; at 0.7ε the merge builds, keeping the second record. Pinned by `one_record_rows::run_class::a_run_of_three_walls_keeps_the_first_record_its_class_reading_holds`.
- `nary::tool_parts`: not re-read.
- The half revolve: closed on main by reading. `one_record_across` mints through the class reading over the moved closure. Its refusal is untyped: `work/lathe/a-revolves-class-no-record-holds-refuses-untyped.md`.
- `nary::MemberLineage`'s doc ("a superset is harmless") stands verbatim on main (`crates/topo/src/boolean/nary.rs:176`), and a given verdict still reaches a step (`work/onedoor/a-given-one-carrier-verdict-is-used-over-faces-it-was-not-read-over.md`).
- `GlueVerdict::of_rows`, `bool_vertex_face_side`, its curved counterpart, and the holdings debug panic: not re-run.
- The pair boolean's ball round both faces: unchanged at the glue door, which only proposes on main. A slab tilted beside a level one with a wall builds all six operations at lengths 50 and 1 on main (`crates/topo/tests/two_long_tops_beside_a_wall.rs`). L = 15 and L = 100 of the body above were not re-run.
- The citation correction stands.

Moved from ONEROUND to ONEDOOR's slate with the boolean fold it lives in.

## Read 2026-12-26 (nothing run)

Three of the points left "not re-read" on 2026-12-11:

- `nary::tool_parts`: unchanged in kind. A carried record between two
  solids becomes a `PairVerdict` with `GivenDecision::Rest { margin: None }`
  on `contact::area_record` alone; no margin is read there.
- `nary::MemberLineage`'s doc still says a superset is harmless because "a
  verdict decides a carrier pair", and the module doc repeats it.
  `given_pairs` hands a verdict to every accumulation face whose lineage
  lists the member face, and checks only that two verdicts on one pair
  agree in class (`VerdictsDisagree`). It does not check which record the
  accumulation face wears.
- The holdings panic: a `debug_assert!` with the same meaning is in
  `held.rs`, its message now naming the premise ("a point held on its
  face's carrier ({premise}) reads ..."). Whether the three slabs still
  reach it needs a run.
