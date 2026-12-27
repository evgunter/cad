---
id: a-blend-refusals-stated-size-reads-at-float-length-in-inches
kind: issue
title: A blend refusal's stated size reads at the float's length in a document written in inches
status: closed
opened: 2026-12-14
closed: 2026-12-24
branch: ux/size-in-its-unit
priority: P3
cost: M
refs: [a-failure-reads-in-kernel-vocabulary]
pr: 10547
---

## Finding

PR 9168 (round 4) states, on a blend's clearance refusal, only the size
that was built in the refused one's place, tried at exactly the number
told. The search (`sweep::blend::build::what_builds`) works in metres and
picks that number at three figures of a metre (`three_figures`, in the
same file), told as given (`ClearanceFit::builds`),
so it types back exactly in every unit. In a document whose radius is
written in inches the number reads at the float's length: the
parallelogram of `a_failure_is_one_value::the_size_told_in_inches_types_back_and_builds`,
a 6 in fillet refused, says "builds 1.1338582677165354 in" and
"builds 3.3976377952755906 in" (29 mm and 86.3 mm).

## What would close it

The size tried chosen in the reader's unit: the search handed the unit
the slot is written in (`editor_core::WrittenUnits`), rounding down to
three figures of it and trying exactly that, so the number told is
short in the unit it is read in and still the one that built.
`what_builds` takes no unit today; it is a question of its own, so the
blend doors' signatures would not carry one.

## Closed (2026-12-24)

`what_builds` takes the length unit the size will be told in, and tries
three figures of it, with `quantity`'s own rounding (`UnitDef::decimal`)
and its exact quotient (`UnitDef::terms`). The evaluation hands it the
unit the refusal is told in (`failure_notation`): the one the slot is
written in, which for a slot that reads a variable is the unit that
variable's value is written in.

A slot that is an expression is written in no unit, and the size is a
round number of metres there, so of millimetres and centimetres. A reader
whose working unit is the inch still reads that one at the float's length:
the evaluation does not know a reader's working unit, and running it again
for a change of one would be a build for a spelling.
