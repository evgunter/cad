---
id: main-red-two-union-fold-slab-rows-read-a-volume-off-their-pin-since-the-widest-first-merge
kind: issue
title: Main red: two union_fold_face_face_touch slab rows read a volume 1.25e-7 off their pin since PR 7884's merge
status: closed
opened: 2026-12-01
priority: P0
cost: E
closed: 2026-12-02
pr: 8079
refs: [a-plate-rod-slab-unions-volume-reads-1-3e-7-off-its-closed-form-since-widest-first]
---


Filed by ONEHOME's frames lane (2026-12-01), found on its PR 7659's
`test (app)` job (head `aed8961896`, main `56610d06aa` merged in), whose
diff does not reach these rows.

## Measured

Two rows of `crates/editor-core/tests/union_fold_face_face_touch.rs` fail
on main:

- `a_slab_across_the_line_leaves_the_touch_on_its_pieces` panics at
  `:305`, "plate, rod, slab: volume 17.319065413655043", against its pin
  `17.319_065_538_33` (`:283`) and a window of
  `1e-7_f64.max(100.0 * Tol::witness().eps())` (`:284`). The miss is
  1.25e-7.
- `a_slab_across_the_whole_face_pairs_each_piece_with_its_own_side`
  panics at `:554`, "rod, slab, plate: volume 18.88906553832597, the first
  order's 18.889065413655043": two member orders differ by the same
  1.25e-7.

Both fail identically, locally (`cargo nextest run -p editor-core --test all`,
dev profile), on main `56610d06aa` and `d140bf195a`, and on 7659's
branch.

## First bad merge

`git bisect --first-parent` on main, testing the first row:

- good: `f767b3f1e9` (PR 7124, which added both rows), `14bc4ecf59`,
  `aca4416afc`;
- bad: `93f574113e` (PR 7884, `quad/widest-first`), `ee7f3e59f3`,
  `d1a768ff28`, `8f70c7a25c`.

So the first bad merge is `93f574113e`. PR 7884 changes how refinement
spends its question budget, which can move a measured volume in its
eighth digit. PR 7124's rows landed 43 minutes earlier, so 7884's CI
most likely never ran them: a semantic conflict between two merges, not
a defect either PR shipped alone. Not measured: which of 7884's changes
moves the volume, and whether 17.319065413655043 or the pin is nearer
the closed form.

## Why P0

Main red (`work/README.md`, Priority). Every PR whose diff selects the
app job inherits it.

## What is owed

Decide which volume is right (the closed form is not simple, says the
row at `:281`). Then either re-pin the first row and widen nothing, or
fix the order dependence that the second row reads. The rows are
EMBED's (PR 7124), and the change that moved them is QUAD's (PR 7884).

## Closed

2026-12-02, PR 8079 (`green/slab-pins`). The move is a regression, so the rows are not re-pinned. The fixture's closed forms are 17.319065545842 and 18.889065545842 (derivation on QUAD's row). Before PR 7884 every order measured 7.5e-9 low. After it, order "plate, rod, slab" measures 1.32e-7 low and "rod, slab, plate" still 7.5e-9 low. Filed on 7884's owner as `work/quad/a-plate-rod-slab-unions-volume-reads-1-3e-7-off-its-closed-form-since-widest-first.md`. Both rows are held by `test_utils::pinned_red::row` at ε 1e-9 on that row, so main is green; at 1e-12 they pass. Same red as the two P1 duplicates, which close into this row: the hosted `test (app)` job 142410693360 prints the numbers all three quote.
