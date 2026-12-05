---
id: a-uses-mint-and-a-folds-given-decisions-take-the-shape-of-where-the-act-runs
kind: unit
title: A use's mint and a fold's given decisions take the shape of where the act runs
status: parked
opened: 2026-12-04
priority: P1
cost: M
blocked_on: [a-one-carrier-verdict-holds-what-it-read-and-actors-take-a-use-checked-by-keys]
parent: a-one-carrier-verdict-holds-what-it-read-and-actors-take-a-use-checked-by-keys
refs: [8220]
---


Cut on 2026-12-04 from `a-one-carrier-verdict-holds-what-it-read-and-actors-take-a-use-checked-by-keys`, whose other items stand whatever Ev answers on PR 8220 (where a Boolean acts on the record PR 7926's rule keeps).

- **If the act runs at the door** (recommended on PR 8220): the use's one private mint is "the two faces wear one record by lineage"; `OneRecord` is minted by the rule's readings at the door; `GivenDecision::{Rest, Continuation}` for a one-carrier pair goes, since a fold step meets a set's faces on one record and has no given one-carrier decision; `ops::OneRecordTokens::of_result` goes or stays as a key-only identification.
- **If the act stays in the fold:** the use is minted from the verdict the door hands down; `OneRecord` is minted only from a use; `GivenDecision::{Rest, Continuation}` carry the pass's verdict value, not a bare class.

Tier and letter are set when it is specified, after Ev's answer; it may fold into `one-record-per-set-of-faces-is-built` if the answer makes it that unit's first step.

**Answered, 2026-12-04 (Ev, PR 8220: "i think this makes sense; it sounds simpler, at least"): the act runs at the door.** So this row is the first bullet above and the second is dead: the use's one private mint is "the two faces wear one record by lineage"; `OneRecord` is minted by the rule's readings at the door; a fold step has no given one-carrier decision, so `GivenDecision::{Rest, Continuation}` for a one-carrier pair goes; `ops::OneRecordTokens::of_result` goes or stays as a key-only identification. It waits only on the verdict/use unit, whose types it finishes, and it is the first stage of `one-record-per-set-of-faces-is-built` where the two are dispatched to one lane.

## What the use's mint must tie, and the acts it must reach (from PR 8242's review, 2026-12-05)

**What the key check today does not know** (`boolean::carrier_pair::verdict`, `SameCarrier::used_on` and `CarrierUse::on`; pinned as probes on the review branches, not as rows, since no production path does either):

- **Which body.** `used_on` compares face keys and record keys, and two bodies built alike number their arenas alike: a verdict read on two bodies is a use on a `transform_rigid` image of one (same keys, seven units away), on a body built alike elsewhere, and a verdict read through `seated_pair_decided` with one body seated is a use on the two bodies at rest, where the door reads them apart. Probes: `probe_a_verdict_read_at_a_seat_is_a_use_on_the_bodies_at_rest`, `probe_a_verdict_is_a_use_on_a_moved_image_that_keeps_its_keys`, `probe_a_face_against_itself` (`oneround/verdict-use-review-1`, `crates/topo/src/boolean/carrier_pair/review_probes.rs`); `probe_a_verdict_is_a_use_on_another_bodys_face_with_the_same_keys`, `probe_one_face_read_against_itself` (`oneround/verdict-use-review-2`, the `probe_` rows of `verdict_rows.rs`).
- **A record's move after the check.** A use is `Copy` and `on` compares faces only: a use kept past a move of its face's record still passes. Probes: `probe_a_use_kept_past_a_records_move_is_still_acted_on` (review 1), `probe_a_stale_use_is_acted_on_after_its_record_moved` (review 2).

Under the door-act the mint is "the two faces wear one record by lineage", which ties the faces to a body's records by its lineage; these are the cases it must refuse.

**Acts on glued faces that take neither a verdict nor a use** (unchanged from the base by PR 8242; under the door-act each becomes a key fact of the set's one record or a reading of the rule):

- `GluedPairs::verified_one_carrier`, a `contains_key` on the glue's verdicts, read by `reduce::on_declared_shared_carrier` ("an edge bounding a face on that carrier lies on it"), `reduce::gate_operand_pairs` and `sectors.rs`'s `one` closure; the one-sided cover's `CoverSide::On` rows, built from the same keys (`GluedPairs::index`); and `rest_contacts`, which filters on them.
- **A shell kept or dropped on one pair's use for all its faces** (`shell_witness::{on_kept, check_mutual}`, `ShellVerdict::On`), and the tables (`tables::{surviving_copy, lump_keeps_one, eq15_3_lump}`, `LumpPosture::of`), which read the use's orientation and never its faces.

