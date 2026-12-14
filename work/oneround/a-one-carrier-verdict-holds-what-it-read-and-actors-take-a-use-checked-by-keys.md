---
id: a-one-carrier-verdict-holds-what-it-read-and-actors-take-a-use-checked-by-keys
kind: unit
title: A one-carrier verdict holds its records, the faces and the region it was read over, and what acts on faces takes a use of it checked by keys
status: closed
opened: 2026-11-30
priority: P1
cost: H
parent: unsourced-levers-await-a-source
branch: oneround/verdict-use
pr: 8242
closed: 2026-12-05
---


Stacked on `a-whole-face-verdict-is-minted-only-from-the-face` (PR 7931), which gave "two faces on one carrier" a type with one mint (`topo::boolean::SameCarrier`, minted only by `boolean::carrier_pair::verdict::read`). The list is the designers' common ground on PR 7926 (2026-11-30). **PR 7926's rule was approved by Ev on 2026-12-02 and is not this unit's**: it is the unit `one-record-per-set-of-faces-is-built`, which builds on this one's types and waits for it. This unit moves no decision.

**Where part 1 leaves it** (as landed, after its fix pass). `SameCarrier` is one private bool (`aligned`), `Copy` and `Eq`, with the margin beside it in `PairVerdict::One`. The actors take the verdict itself: nothing checks it by keys against the faces acted on or the records they wear now. `OneRecord::minted((kept, other), charts_agree, moved)` takes no witness of any reading (the fix pass dropped `one_record::DecidedBy`). A given pair's verdict is restated by `SameCarrier::carried`, one call site (`GluedPair::verdict`).

**Wanted.**

0. **The shape the approved rule needs, which item 1 is built to hold without building the rule:** under PR 7926 a set of faces keeps ONE record and retires each of the others, and each face that moves is read against the kept record over that face alone; the kept side's faces are not read over. So the verdict is not symmetric in its two records and its region is not one ball of both faces. Today's reading (two records, the ball of both, the closure re-read) is what this unit's verdicts hold, as read; the type must be able to hold the rule's (one kept record, several retired, a region per moved face) without being rebuilt.
1. `SameCarrier` holds its two surface records, the faces it was read over by key (the two decided, and every face the glue moved), the region it was read over as read (not fixed to "a ball of both"), its relation and its margin. One mint, the face-pair door; no constructor that takes a relation.
2. Actors take a USE, not the verdict: the verdict checked by keys against the faces acted on and the records they wear now, deciding nothing and reading no carrier. `fan::meeting` / `Coincident::Glued`, `tables::{surviving_copy, lump_keeps_one, eq15_3_lump}`, `recl`, `vtxfac`, `shell_witness`, `GluedPairs::{glued_relation, settled}`.
3. `OneRecord` is minted only from a use, can retire several records onto one kept record, each with its own reading, and `merge_faces`' `one_record_of_run` struct literal goes (with `work/topo/the-merge-reads-two-planes-beside-the-face-pair-door-and-acts-on-a-bare-relation.md`).
4. A lineage of records beside the lineage of area: which member's record each accumulation record is.
5. `GivenDecision::{Rest, Continuation}` carry the pass's verdict value, not a bare class.
6. The one reading-less mint (`SameCarrier::carried` today) is named, crate-private, used at exactly its sites and counted by a gate, which PR 7926's answer deletes.

**What waits on PR 7926 and what does not.** 1, 2 and 6 do not wait: they hold under every answer. 3 does not wait for the pair boolean's decided path or for retiring several records; the merge's run stays on the reading-less mint until the answer says who reads it. 5 does not wait for the pairs the pass did read; the fold's given pair whose step faces wear a record the pass never read against the other stays on the reading-less mint until the answer. 4 is needed by 5 and by the rule; its shape (a function from accumulation record to member record) does not depend on the answer, what consumes it does.

**Cost.** H. The verdict becomes generic in the scalar (the region) and is not `Eq`, so `Coincident`, `SettledPair`, `ShellVerdict` and `PairRecord` lose `Copy` / `Eq` or hold the use (a small `Copy` value) while the verdict stays in the glue records. About 30 fixture sites in `recl`, `reduce`, `offer_rows` and `refusal_routes` state a glue by class and need a stated verdict with faces. The door's public return type changes again (`PairVerdict<T>`), which `editor-core/coincide/replay.rs` and the census read.

**Started, not applied, and stale.** `analysis/oneround/whole-face-verdicts/part2-wip.patch` on PR 7931's branch (against `55a43f1112`, before the fix pass dropped the witness: it implements a trait that no longer exists and does not apply as written; a starting point for the types, no more): items 1 and 2's types only, in `boolean/carrier_pair/verdict.rs` — `SameCarrier<T>` with records, faces, region and margin, minted in `read`; `CarrierUse` (`Copy`, `Eq`: orientation and the two faces) minted only by `SameCarrier::used_on`, the key check; `carried` taking the step's two faces; `PairVerdict<T>`. It does not compile: 22 errors, each a reader still to convert (the list above), one of them `ExtentBall` lacking `PartialEq`. No reader is converted in it.

**From the second review of PR 7931, left to this unit.**

- **The glue's re-read over the faces it moves has no row (the review's mutant MG).** `boolean/glue.rs:188`: where a pair's census moves more than the decided face, the verdict is read again over the decided faces and the closure (`carrier_pair_decided_over`). With the condition made always true (the pair's first verdict used whatever the glue moves) topo's whole `ci` profile passes, `a_verdict_moves_only_the_faces_it_read`'s rows among them. A row needs a pair that reads one carrier over its two faces and not over the moved closure: a moving side whose decided face has a same-record neighbour (`one_record::moved_closure`), which a finished plane body does not hold (its faces are maximal), so the fixture is a curved one or a body below tier 3. Not built in PR 7931. When the verdict holds the faces it was read over (item 1), the use's key check (item 2) is what refuses a first verdict used over a moved face, and its row is this one.
- **The typed verdict is turned back into the bare relation three times in the census** (the review's S-4): `census.rs:6732`, `6907`, `12379`, each `verdict.one().map(|(one, margin)| (one.relation(), margin))` and a match on `CarrierRelation::SameOriented`. `carrier_pair_relation`, `PairVerdict::relation` and `SameCarrier::relation` keep the relation a public exit, read by `merge_faces`, `holdings` and `reduce`. Every `.relation()` on a `PairVerdict` is a site.
- **Verdict and margin travel three ways** (S-5): `PairVerdict::One { verdict, margin }`, `Glued::OneCarrier { verdict, margin, kept }`, and a `(SameCarrier, MarginDiag)` tuple into `GluedPair::one_carrier`, while `VerifiedGlue::one_carrier` keeps the verdict and drops the margin. Item 1 puts the margin in the verdict.
- **The split's mint takes its two halves untied** (S-9): `parallel_face::face_alignment(&reach, plane_normal, outward, band)`; `FaceReach` is `Copy` and holds neither its face nor its vertex, so one face's reach levers another's normal as far as the types go. The split's share of item 1: the reach holds its face and vertex, and the mint takes the normal from them.

**Tier and evidence** (set 2026-12-04, before any draw). H; DUAL review, a concurrent pair: the verdict type is every glue consumer's input and a public return type, and the key check must survive fragments and lineage. Evidence owed: per-decision tallies by predicate site, base against head, identical at 1e-9 and 1e-12 on topo, sweep, editor-core and step-import (any difference is a defect of this unit, which moves no decision); compile-fail rows for an actor handed a `SameCarrier`, a `CarrierUse` literal and a `SameCarrier` literal; a row that goes red when the key check always passes (the second review's mutant MG); what an actor does on a failed key check is a typed refusal or a panic by `[loud-failure]`, never a skip; `demos/tour` and `demos/wild` compiled. Scoping: the read-only report of 2026-12-04 (the log's entry of that day).

**Cut by where the act runs (2026-12-04).** Whether a Boolean acts at its door or in its fold is with Ev (PR 8220), and both designers who weighed it say which of this unit stands under either answer:
- **This unit, built now:** items 0, 1, 4 and 6; the actor side of item 2 (actors take a use and never the verdict); the token's shape in item 3 (several retired records, each with its reading; `one_record_of_run`'s struct literal gone); the review leftovers. Item 4's lineage decides by key, never by value: two identical copies of a record read an exact zero at f64 but an enclosure at the box scalars (the note in `edge_wedge::one_surface_seam`), and under the door-act the lineage is what makes two operands' copies one record at the graft.
- **Waits on PR 8220**, as `a-uses-mint-and-a-folds-given-decisions-take-the-shape-of-where-the-act-runs`: the use's one private mint (item 2), "minted only from a use" (item 3), and item 5. Under the door-act a step has no given one-carrier decision at all and in-operation set pairs are key facts; under the fold form the given decisions carry the verdict value.

## Closed (2026-12-05)

Landed in `oneround/ev-sector-bound` (PR 7634's branch) by PR 8242, after a concurrent pair's review, two fix passes, the pair's delta read and a confirming read of the last head (`docs/second-reviewer-log/rows/PR-8242.md`). No decision moved, by the per-test tallies at 1e-9 and 1e-12 on sweep, editor-core, step-import and topo.

What it left, each with its own file:

- the token's reading and the record lineage, taken out of this unit: `one-record-per-set-of-faces-is-built`;
- a use's mint, a shell acting on one pair's use, and a fold's given decisions: `a-uses-mint-and-a-folds-given-decisions-take-the-shape-of-where-the-act-runs`;
- four checks no row pins: `a-given-glues-checks-run-through-the-actor-in-no-row`;
- `wall_graze`'s escalation reached by no row: `a-grazed-walls-unreadable-sense-is-reached-by-no-row-at-one-band`.
