---
id: a-blend-refusals-stated-size-reads-at-float-length-in-inches
kind: issue
title: A blend refusal's stated size reads at the float's length in a document written in inches
status: open
opened: 2026-12-14
priority: P3
cost: M
refs: [a-failure-reads-in-kernel-vocabulary]
---

## Finding

PR 9168 (round 4) states, on a blend's clearance refusal, only the size
the door built in the refused one's place, tried at exactly the number
told. The door works in metres and picks that number at three figures
of a metre (`three_figures_down`, `crates/sweep/src/blend/build.rs:339`),
told as given (`ClearanceFit::builds`, `crates/sweep/src/blend/mod.rs:2400`),
so it types back exactly in every unit. In a document whose radius is
written in inches the number reads at the float's length: the
parallelogram of `a_failure_is_one_value::the_size_told_in_inches_types_back_and_builds`,
a 6 in fillet refused, says "builds 1.1338582677165354 in" and
"builds 3.3976377952755906 in" (29 mm and 86.3 mm).

## What would close it

The size tried chosen in the reader's unit: the door handed the unit
the slot is written in (`editor_core::WrittenUnits`), rounding down to
three figures of it and trying exactly that, so the number told is
short in the unit it is read in and still the one that built. The door
takes no unit today; the blend's public signature would carry it.

