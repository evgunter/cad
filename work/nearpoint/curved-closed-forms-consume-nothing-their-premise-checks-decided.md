---
id: curved-closed-forms-consume-nothing-their-premise-checks-decided
kind: issue
title: props/curved.rs's premise checks return (), so a closed form runs on premises it holds by convention, not by what was decided
status: open
opened: 2026-12-09
priority: P2
cost: M
design: true
refs: [d2-addendum-has-no-row-for-an-admitted-input-answered-wrongly, 2741]
---

Raised by the designers weighing VERDICT's
`d2-addendum-has-no-row-for-an-admitted-input-answered-wrongly`.

`crates/geom-brep/src/props/curved.rs` admits a face through a family
of premise checks — `require_rims_at_extremes`, `require_extent`,
`require_rim_incidence`, `linear_rims_at_extremes`,
`torus_rims_at_extremes`, the `require_cone_*` family,
`require_rim_only_closed` and others — each returning
`Result<(), PropsError>`. The closed forms then run after them without
consuming anything they decided, so a premise the derivation rests on
and a premise a doc merely asserts look the same at the call site.
That is the shape both instances of the wrong-answer class took: issue
1598 (the side of a rim's interior, undecided) and PR 2741's first
landing (whether a folded rim closes, asserted in a doc sentence about
`du_of_rims`).

The question (design): should each closed form take the witness its
premises produce — a type only the deciding check mints, as `[sizes]`
mints a `Size` and the cylinder lane's `closure::closed_form_windings`
hands the formula what it decided — so that the formula cannot run on
an undecided premise? Row 0 of `[failure.taxonomy]` asks that question
of every state where the change is local; this row asks it of this
file's admission family as a whole. Which premises have a natural
witness, and which do not, is the work.
