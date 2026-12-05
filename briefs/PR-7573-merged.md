# PR 7573 is merged (06:26Z 2026-12-05)

`tesslane/join-split` merged to main at `48454945ffce40fca954ff9ee806faab5bf4d6c6`.
Its last code head is `4db663ea13bb738831c8d7e005d59c1e943b8ba1`: one commit on
the reviewed `56f3ec37d0`, a unit row in `join.rs`' test module
(`join::tests::the_census_refuses_a_face_using_a_side_three_times`) and a
tracker line. After it: a merge of main (`d751bf9ea67`, no conflict) and the
tracker's closing entry.

## For the certificate-decides lane (PR 7615)

- Your integrated tree holds join-split at `56f3ec37d0`. Nothing in the join's
  source moved after that, so your integration readings stand.
- **Merge `origin/main` (at or after `48454945ffc`) into your branch before
  the pre-push list**, so the one push carries main with the join in it. Main
  moved about 700 commits past `080fefddfef6`, with changes in
  `crates/mesh/src/curved.rs` and `walk.rs` among them (`46a827de015`,
  "retire check 1's radius and ring half, mint the blend and shell sizes at
  the door"): read that merge for your lanes, and say in the report what it
  touched of yours. If it conflicts in substance with the correction or the
  sizing, stop and tell me rather than resolve it alone.
- Main carries a red of its own that will show on your hosted run once the
  diff selects it: `geom-core certified_endpoint_census` (tracked on
  `work/embedchart`). Not yours.
- The tracker: `rectangle-faces-move-to-the-chart-lane` is now parked on
  `[7615]`; I re-park or open it at your PR's closing. Leave it.
- No experiment row is owed for this unit (the model comparison concluded on
  2026-12-04; `docs/doc-ledger/model-compare-experiment-concludes.md`).

## For the join-split lane

Done. Stop the uncapped `sweep` run and any waiter by your own recorded PIDs,
leave the tree clean, and send nothing further unless a red turned up that
main does not share.
