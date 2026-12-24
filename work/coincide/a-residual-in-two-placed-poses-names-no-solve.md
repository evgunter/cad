---
id: a-residual-in-two-placed-poses-names-no-solve
kind: issue
title: A coincidence finding names an edit only once it is checked, and a mate first between two placed copies
status: closed
opened: 2026-12-21
closed: 2026-12-23
priority: P1
cost: M
branch: coincide/a-named-edit-is-checked
---

Decided by Ev on PR 9858 (2026-12-23): `docs/DESIGN.md`
`[intent.checked]`, "A finding names a particular edit only where the
document with that edit made would establish what the finding says is
missing, which is checked before the edit is named", and
`[placement]`'s rule for when a relation is a mate and when it is built
from a shared variable or claimed.

## What is wrong today

- `checks.rs`, `axes_words` (`Component::Axis`), names "mate this
  copy's axis onto that one" without asking whether the copy's bundle
  can take an axis mate. By reading, not run: a collar already resting
  on a face by a plane mate is sent to an edit the editor refuses
  `Overconstrained`.
- An unproven coincidence between two placed copies names no mate, only
  one construction or the assertion.
- A row at rest never reaches `one_variable` in `replay::prove_row`, so
  the shared-variable edit is not offered there.

## What to build

- The edit is data on `coincide::Recourse`, the axis edit moved into it.
- Between two placed copies the candidates are tried in order: a mate,
  then one shared variable where the gap is the difference of two
  variables. Where none passes, the finding says what it says today.
- A mate passes where the placement can still carry it: in place of
  typed values, or of a mate it implies, fixing no freedom twice. The
  evidence is the bundles and the cells, read by the editor's own
  admission rule (`mate::solve::admits`), never the residual and never
  a second copy of that rule.
- The mates that exist now are the plane and the axis ones, for a copy
  placed by values alone. The rest is
  `a-finding-names-no-flag-or-pivot-mate-between-placed-copies`.

`blocks_on_one_floor` (`crates/editor-core/tests/corpus/blocks_on_one_floor.rs`)
is the case to pin: its two tops, each fixed by its rest, name one
variable for both heights and no mate; its side walls keep today's words.

A stage 3 solve is an ordinary expression, so no residual shows that it
came from two poses. That is why the residual is not the evidence.

## Closed (2026-12-23)

Both statements were reproduced first: a collar resting on the
housing's face was sent to an axis mate the editor refuses, and a row at
rest between two mated copies named no variable. `coincide::edit` now
makes each candidate through the edit door on a copy of the document and
reads the row there. Pinned by
`crates/editor-core/tests/a_finding_names_an_edit_it_checked.rs`, beside
the existing pins on `blocks_on_one_floor`.
