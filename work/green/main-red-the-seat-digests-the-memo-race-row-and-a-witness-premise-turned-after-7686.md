---
id: main-red-the-seat-digests-the-memo-race-row-and-a-witness-premise-turned-after-7686
kind: issue
title: Main red at the default eps: the seat4 / seat7 / seat8 digests, the memo race row and a witness-premises row turned after PR 7686, seen by no nightly
status: open
opened: 2026-12-05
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
