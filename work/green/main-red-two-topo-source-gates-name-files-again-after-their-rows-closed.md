---
id: main-red-two-topo-source-gates-name-files-again-after-their-rows-closed
kind: issue
title: Main red (slow set): the hand-fold census and the public-surface-door gate name files again after their rows closed
status: open
opened: 2026-12-13
priority: P1
cost: E
refs: [main-red-offset-axial-folds-the-face-sense-by-hand, main-red-trimmed-and-injective-fold-a-face-sense-by-hand, main-red-two-kernel-tests-broken-by-the-records-merge]
---


## The finding

Two source-scanning gates in `topo` are red on the merge ref of PR 8523
(hosted run 49057959488, job "slow set", 2026-12-13), and every file
they name is outside that PR's diff, as are the gates' own files
(`crates/topo/src/face_normal.rs`, `crates/topo/src/live.rs`). They
scan the tree, so they read the same on main. Not run on a clean main.

- `face_normal::tests::no_source_file_folds_the_bit_by_hand`: "hand
  folds under a face's sense bit that are not sanctioned scalars":
  `crates/sweep/src/blend/battery.rs` (`axis`, 1),
  `crates/topo/src/injective.rs` (`1.0`, 1),
  `crates/topo/src/offset_axial.rs` (`T::one()`, 1). The two rows that
  held this gate's earlier reds are closed (refs), so either those
  fixes were undone by a later merge or the census keys moved under
  them (`work/onedoor/the-fold-census-keys-on-file-and-text-not-on-a-site`
  says why a key on file and text does that).
- `live::tests::the_public_surface_door_is_read_only_outside_the_crate`:
  "the public surface door read inside the crate":
  `crates/topo/src/one_record_rows.rs`. Its earlier holder on EMBED is
  closed (refs).

Two more reds on the same job have open holders and are not this row:
the fan-mev plane × NURBS row
(`main-red-the-fan-mev-plane-x-nurbs-row-misses-a-tied-vertex-finding-at-the-default-eps`)
and the edge-curve view census
(`main-red-the-edge-curve-view-census-finds-census-and-tied-vertex-reading-the-arena-raw`,
`main-red-the-edge-view-gate-reads-slits-pole-beyond-as-a-raw-curve-read`).

## What closes it

Each named site folds through the sanctioned door or joins the list
with what it negates; `one_record_rows.rs` reads through the crate's
own door. Name the merge that brought each back.

Filed by the BOXFINISH orchestrator from PR 8523's hosted run.

**2026-12-14, seen by SPLICE lane H** on `splice/handed-verdict-one-form`, which branches from main at `9d7ab2580`. Neither file is touched by that branch. `live::tests::the_public_surface_door_is_read_only_outside_the_crate` names `crates/topo/src/chord_join.rs` beside `crates/topo/src/one_record_rows.rs`.
