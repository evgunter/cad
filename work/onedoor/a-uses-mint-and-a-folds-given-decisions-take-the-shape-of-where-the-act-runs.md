---
id: a-uses-mint-and-a-folds-given-decisions-take-the-shape-of-where-the-act-runs
kind: issue
title: A use's mint and a fold's given decisions take the shape of where the act runs
status: open
opened: 2026-12-04
priority: P3
cost: M
parent: a-one-carrier-verdict-holds-what-it-read-and-actors-take-a-use-checked-by-keys
refs: [8220]
---


Cut on 2026-12-04 from `a-one-carrier-verdict-holds-what-it-read-and-actors-take-a-use-checked-by-keys`, whose other items stand whatever Ev answers on PR 8220 (where a Boolean acts on the record PR 7926's rule keeps).

- **If the act runs at the door** (recommended on PR 8220): the use's one private mint is "the two faces wear one record by lineage"; `OneRecord` is minted by the rule's readings at the door; `GivenDecision::{Rest, Continuation}` for a one-carrier pair goes, since a fold step meets a set's faces on one record and has no given one-carrier decision; `ops::OneRecordTokens::of_result` goes or stays as a key-only identification.
- **If the act stays in the fold:** the use is minted from the verdict the door hands down; `OneRecord` is minted only from a use; `GivenDecision::{Rest, Continuation}` carry the pass's verdict value, not a bare class.

Tier and letter are set when it is specified, after Ev's answer; it may fold into `one-record-per-set-of-faces-is-built` if the answer makes it that unit's first step.

**Answered, 2026-12-04 (Ev, PR 8220: "i think this makes sense; it sounds simpler, at least"): the act runs at the door.** So this row is the first bullet above and the second is dead: the use's one private mint is "the two faces wear one record by lineage"; `OneRecord` is minted by the rule's readings at the door; a fold step has no given one-carrier decision, so `GivenDecision::{Rest, Continuation}` for a one-carrier pair goes; `ops::OneRecordTokens::of_result` goes or stays as a key-only identification. It waits only on the verdict/use unit, whose types it finishes, and it is the first stage of `one-record-per-set-of-faces-is-built` where the two are dispatched to one lane.

## What the use's mint must tie, and the acts it must reach (from PR 8242's review, 2026-12-05)

**What the key check today does not know** (`boolean::carrier_pair::verdict`, `SameCarrier::used_on` and `CarrierUse::on`). No production path does either, and no row pins either; each is stated here by how to build it:

- **Which body.** `used_on` compares face keys and record keys, and two bodies built alike number their arenas alike. Read a verdict on two stacked bricks; it is a use on a `transform_rigid` image of either (the same keys, moved off the other), and on a third brick built by the same calls elsewhere. Read one through `seated_pair_decided` with one brick seated against the other, where the bricks at rest stand apart and the door reads them apart: it is a use on the two at rest. Read a face against itself (one body on both seats): it is a use on that face twice.
- **A record's move after the check.** A use is `Copy` and `on` compares faces only. Mint a use on two stacked bricks' faces, then give one face a new record (`set_face_surface_unvouched_for_tests` with `FaceSurface::New`, the same plane): `on` still passes the use kept from before the move, where `used_on` now answers none.

Under the door-act the mint is "the two faces wear one record by lineage", which ties the faces to a body's records by its lineage; these are the cases it must refuse.

**Acts on glued faces that take neither a verdict nor a use** (unchanged from the base by PR 8242; under the door-act each becomes a key fact of the set's one record or a reading of the rule):

- `GluedPairs::verified_one_carrier`, a `contains_key` on the glue's verdicts, read by `reduce::on_declared_shared_carrier` ("an edge bounding a face on that carrier lies on it"), `reduce::gate_operand_pairs` and `sectors.rs`'s `one` closure; the one-sided cover's `CoverSide::On` rows, built from the same keys (`GluedPairs::index`); and `rest_contacts`, which filters on them.
- **A shell kept or dropped on one pair's use for all its faces** (`shell_witness::{on_kept, check_mutual}`, `ShellVerdict::On`), and the tables (`tables::{surviving_copy, lump_keeps_one, eq15_3_lump}`, `LumpPosture::of`), which read the use's orientation and never its faces. Two of the shell's orientation checks are pinned by no row, and were pinned by none before PR 8242 either: `on_kept`'s refusal of an On shell whose pairs read mixed orientations, and `check_mutual`'s comparison of the partner's orientation with this shell's. Made always-true on the base (`10905a9713`, where each compared the whole verdict), each leaves topo's `ci` profile green (4680 of 4680); PR 8242 changed what each compares (the use's orientation), not whether a row sees it.


## Read against main, 2026-12-11

`origin/main` at `4b4f980aee`. The unit it rides with (`one-record-per-set-of-faces-is-built`) is retired, and main did not build the door-act: its glue door proposes and the output merge acts on the class reading (PR 8544). So neither bullet at the top is what main is: a fold step on main is still given one-carrier decisions (`GivenDecision::{Rest, Continuation}`, `boolean/mod.rs:8588`), restated with no reading by `OneCarrierGlue::given` (`GluedPair::one_carrier_glue`, `boolean/mod.rs:1799`), which is `work/onedoor/a-given-one-carrier-verdict-is-used-over-faces-it-was-not-read-over.md`. `ops::OneRecordTokens` is gone from main.

The two sections from PR 8242's review stand on main as written: `SameCarrier::used_on` (`boolean/carrier_pair/verdict.rs:162`) and `CarrierUse::on` (`:284`) still compare keys only, and `GluedPairs::verified_one_carrier` is still read by `reduce.rs` and `sectors.rs`.

## Re-homed to ONEDOOR as an issue (2026-12-11, ONEROUND orchestrator)

The unit this row rode with is closed unbuilt (`work/oneround/one-record-per-set-of-faces-is-built.md`), and main did not build the act at the door, so both bullets at the top are dead. What is left is the two sections from PR 8242's review, which stand on main: the key check that does not know which body or a record's later move, and the acts on glued faces that take neither a verdict nor a use. Neither is reached by a production path today, so the band is P3 (latent unsoundness); raise it if a path is found.
