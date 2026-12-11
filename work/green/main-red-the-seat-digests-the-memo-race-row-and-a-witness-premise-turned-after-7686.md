---
id: main-red-the-seat-digests-the-memo-race-row-and-a-witness-premise-turned-after-7686
kind: issue
title: Main red at the default eps: the seat4 / seat7 / seat8 digests, the memo race row and a witness-premises row turned after PR 7686, seen by no nightly
status: closed
opened: 2026-12-05
closed: 2026-12-06
priority: P1
cost: M
---


## Measured

By BOXFINISH's retry-rows lane, 2026-12-05, CI's profile, `editor-core`
with the slow set. Green at `4dd7fb8f45` (PR 7686's merge, 2026-11-29),
red on main `b3dc7dfb03`; 789 first-parent commits lie between. The
nightly cannot show them
(`the-nightlys-default-eps-full-suite-is-killed-at-its-budget-and-reports-nothing`).

- `seat4_verb_lowering::the_blend_documents_evaluate_to_their_committed_digests`,
  `seat7_sweep_lowering::the_sweep_documents_evaluate_to_their_committed_digests`,
  `seat8_split_lowering::the_split_documents_evaluate_to_their_committed_digests`:
  "these documents' evaluations moved — body or name table" (seat8: "a
  side or the name table"). Which documents moved is in each row's
  output and is not copied here.
- `m10_sym_drive_memo_interval::every_leaf_reports_one_column_under_every_schedule_and_both_dials`
  (near line 518): "race: the drive must freeze and the memo must hold
  forms: SymCounts { symbolic: 7584, numeric: 9060, retried: 0, frozen:
  0 }". A premise of the row (the drive freezes) no longer holds.
- `witness_premises_rows::a_point_replay_states_the_witnesss_vector_on_curved_documents`
  (near line 174): "vectors part on [\"cup\"]". The file is
  BOXFINISH's (PR 7344 and its repair).

These need not share a cause. Live rows that name one of them and are
about something else: `work/certread/the-race-rows-leaves-need-two-amounts-where-they-needed-six.md`,
`work/onecopy/the-filleted-dies-body-moved-at-6533-and-is-pinned-unjudged.md`,
`work/onecopy/boss-unions-body-moved-at-6710-and-is-pinned-unjudged.md`,
`work/cleavetail/corner-tables-body-moved-at-5848-and-is-pinned-unjudged.md`,
`work/fixture/one-digest-of-one-document-is-pinned-in-two-suites-and-re-blessed-in-one.md`.

Not bisected. BOXFINISH has a lane bisecting them (its log,
2026-12-05); the cause merges are appended here when it reports, and
each is then the causing program's to judge (a digest that moved is
re-pinned only by whoever can say the new body is right).

Signed: (BOXFINISH orchestrator)

## Bisected (2026-12-06, BOXFINISH's bisect lane)

Over the 169 first-parent merges of `4dd7fb8f45..b3dc7dfb03` that
touch `crates/*/src/*` or `editor-core`'s tests; 20 builds, CI's
profile, all sixteen rows at every build. Each turning merge is
measured (red at it, green at the candidate before it); each mechanism
below is read from the diff and not traced.

- **The seat4, seat7 and seat8 digests turn at `f969f55879`, PR 8072
  (`germ/sizes-s5`, conic sizes)**; green at `50f8bebdc0`. Moved
  there: seat4 `die_fillet`; seat7 `cut_cylinder`, `boss_union`,
  `kitchen_sink`; seat8 `cut_cylinder`, `kitchen_sink`. The diff
  re-types conic radii as minted sizes across `geom-brep`'s
  `curve_face` / `curve_pair` and touches no seat file and no digest
  line: a body moved that the PR did not mention, not a missed
  re-bless. **The debt is GERM's**: say whether the moved bodies are
  right, and re-pin or repair.
- **`kitchen_sink` moves a second time between `fb4b905318` and
  `f53231530b`** (to `0x1981eade2e8c0957`). PR 7938
  (`formwords/binders`) re-pinned it in seat7 and seat8 for its own
  change, and that pin does not hold at its own merge: it was blessed
  without PR 8072's move. Which merge of the 32 between made the
  second value is not bisected. **FORMWORDS re-pins after GERM
  answers.**
- **`m10_sym_drive_memo_interval`'s race row turns at `56610d06aa`,
  PR 7631 (`onehome/mints-g3`, circle frames minted decided)**; green
  at `76bda9fb0f`. Failure: `SymCounts frozen: 0` (symbolic 7,584,
  numeric 9,060): the slab's drive no longer freezes anything. Whether
  a drive that freezes nothing is the right outcome of that mint, and
  what the row then pins, is BOXFINISH's to say (the row is a drive
  row; its retry-rows lane holds the frozen counts).
- **`witness_premises_rows`' point-replay row turns at `128db74224`,
  PR 7974 (`embed/stuck-typing`)**; green at `0d7d0166be`. Failure:
  "vectors part on [\"cup\"]" (the revolved-wall document). Which of
  that diff's changes (`topo`'s `injective`, `clearance`,
  `rest_facts`, `validate`; `editor-core`'s `clearance`) moves the
  cup's witness vector is not traced. **The debt is EMBED's**; the
  row is BOXFINISH's, whose lane-parity work reads the same pair of
  records.
- Seen beside it: `within_band_plane_offset` joins the laundered set
  of the revalue rows at PR 7923 (`splice/pose-lies-reads-limb2`) or
  PR 8040, one candidate apart; the other row
  (`main-red-ten-revalue-rows-…`) holds that group. (BOXFINISH
  orchestrator)


## Closed (2026-12-06, GREEN's `green/editor-pins` lane)

Measured on main `56795a1a91` with the slow set at ε default, 1e-6
and 1e-12 (probe runs 47600833124, 47600840915, 47600846478): all
five rows red at all three, each with the same reading. Greened, not
fixed:

- **seat4 / seat7 / seat8 digests**: pinned unjudged at main's
  reading, only the moved documents (seat4 `die_fillet`
  `0xf4faea2b5cc17e41`; seat7 and seat8 `cut_cylinder`
  `0x99c1525e17a3bba9` and `kitchen_sink` `0x1981eade2e8c0957`;
  seat7 `boss_union` `0x38bc596c0ed07f95`), each named in its file's
  `Pinned, unjudged` paragraph. Fix rows:
  `work/germ/the-seat-digests-of-four-documents-moved-at-8072-and-are-pinned-unjudged.md`
  and
  `work/formwords/kitchen-sinks-pin-from-7938-was-blessed-without-8072s-move-and-is-pinned-unjudged.md`.
- **The memo race row**: a drive that freezes nothing is listed and
  skips its NEED-column guard, every lane comparison still runs on all
  three drives, and the row ends asserting the list is empty;
  `pinned_red::row` at every ε holds main's
  `vacuous on ["race", "race (the second reviewer's)", "certifying"]`.
  Fix row:
  `work/boxfinish/the-memo-race-rows-slab-drive-freezes-nothing-since-7631.md`.
- **The witness-premises point-replay row**: `pinned_red::row` at
  every ε on `vectors part on ["cup"]`. Fix row:
  `work/embed/the-cups-witness-and-point-replay-vectors-part-since-7974.md`.
