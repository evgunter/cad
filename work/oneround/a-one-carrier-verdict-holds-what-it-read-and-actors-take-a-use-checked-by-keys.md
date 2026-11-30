---
id: a-one-carrier-verdict-holds-what-it-read-and-actors-take-a-use-checked-by-keys
kind: unit
title: A one-carrier verdict holds its records, the faces and the region it was read over, and what acts on faces takes a use of it checked by keys
status: open
opened: 2026-11-30
priority: P1
cost: H
parent: unsourced-levers-await-a-source
---


Stacked on `a-whole-face-verdict-is-minted-only-from-the-face` (PR 7931), which gave "two faces on one carrier" a type with one mint (`topo::boolean::SameCarrier`, minted only by `boolean::carrier_pair::verdict::read`). Dispatched once that PR's review has said whether its two types stand. The list is the designers' common ground on `[ev]` PR 7926 (2026-11-30); the rule PR 7926 asks about is not this unit's.

**Where part 1 leaves it.** `SameCarrier` is one private bool (`aligned`), with the margin beside it in `PairVerdict::One`. The actors take the verdict itself: nothing checks it by keys against the faces acted on or the records they wear now. `OneRecord::minted` takes a witness (`one_record::DecidedBy::verdict(&impl OneCarrierVerdict)`) and a bare set of faces. A given pair's verdict is restated by `SameCarrier::carried`, one call site (`GluedPair::verdict`).

**Wanted.**

1. `SameCarrier` holds its two surface records, the faces it was read over by key (the two decided, and every face the glue moved), the region it was read over as read (not fixed to "a ball of both"), its relation and its margin. One mint, the face-pair door; no constructor that takes a relation.
2. Actors take a USE, not the verdict: the verdict checked by keys against the faces acted on and the records they wear now, deciding nothing and reading no carrier. `fan::meeting` / `Coincident::Glued`, `tables::{surviving_copy, lump_keeps_one, eq15_3_lump}`, `recl`, `vtxfac`, `shell_witness`, `GluedPairs::{glued_relation, settled}`.
3. `OneRecord` is minted only from a use, can retire several records onto one kept record, each with its own reading, and `merge_faces`' `one_record_of_run` struct literal goes (with `work/topo/the-merge-reads-two-planes-beside-the-face-pair-door-and-acts-on-a-bare-relation.md`).
4. A lineage of records beside the lineage of area: which member's record each accumulation record is.
5. `GivenDecision::{Rest, Continuation}` carry the pass's verdict value, not a bare class.
6. The one reading-less mint (`SameCarrier::carried` today) is named, crate-private, used at exactly its sites and counted by a gate, which PR 7926's answer deletes.

**What waits on PR 7926 and what does not.** 1, 2 and 6 do not wait: they hold under every answer. 3 does not wait for the pair boolean's decided path or for retiring several records; the merge's run stays on the reading-less mint until the answer says who reads it. 5 does not wait for the pairs the pass did read; the fold's given pair whose step faces wear a record the pass never read against the other stays on the reading-less mint until the answer. 4 is needed by 5 and by the rule; its shape (a function from accumulation record to member record) does not depend on the answer, what consumes it does.

**Cost.** H. The verdict becomes generic in the scalar (the region) and is not `Eq`, so `Coincident`, `SettledPair`, `ShellVerdict` and `PairRecord` lose `Copy` / `Eq` or hold the use (a small `Copy` value) while the verdict stays in the glue records. About 30 fixture sites in `recl`, `reduce`, `offer_rows` and `refusal_routes` state a glue by class and need a stated verdict with faces. The door's public return type changes again (`PairVerdict<T>`), which `editor-core/coincide/replay.rs` and the census read.

**Started, not applied.** `analysis/oneround/whole-face-verdicts/part2-wip.patch` on PR 7931's branch (against `55a43f1112`): items 1 and 2's types only, in `boolean/carrier_pair/verdict.rs` — `SameCarrier<T>` with records, faces, region and margin, minted in `read`; `CarrierUse` (`Copy`, `Eq`: orientation and the two faces) minted only by `SameCarrier::used_on`, the key check; `carried` taking the step's two faces; `PairVerdict<T>`. It does not compile: 22 errors, each a reader still to convert (the list above), one of them `ExtentBall` lacking `PartialEq`. No reader is converted in it.
