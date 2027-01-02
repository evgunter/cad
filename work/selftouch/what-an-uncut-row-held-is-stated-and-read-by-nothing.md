---
id: what-an-uncut-row-held-is-stated-and-read-by-nothing
kind: issue
title: Holdings::uncut_rows is stated, restated twice and checked, and no code outside tests asks it
status: open
opened: 2026-12-27
priority: P3
cost: E
refs: [a-cut-by-tools-that-touch-names-every-tool-face-of-a-merged-one]
---

**Found** by the review of PR 11914.

`BooleanNaming::uncut` lists each dropped face that a containment fallback could not divide (`crates/topo/src/boolean/fate.rs`, `UncutFace`). `Holdings::uncut_rows` (`boolean/holdings.rs`) says what each of them held. No production code asks it:

- `editor-core` and `sweep` read `Holdings::of` and `Holdings::lost` only. `editor-core` has a text for `HeldRefusal::UncutRemainder` (`names/emit.rs`, `held_refusal_text`), which only a refusal built by hand reaches.
- `topo` restates the rows to the next step's keys in two places: a fold's `lift` (`boolean/nary.rs`) and a cut's `Through::read_regions` (`boolean/material.rs`).
- `Holdings::named` takes them in, for two checks that every face named is a face of its operand: `Through::restate`, and `holdings_name_input_faces` (`boolean/ops.rs`).
- The rest are tests: `emit_sphere_cut_in_cap.rs`, `holdings_of_a_sunk_boss.rs`, `holdings_rows.rs`, `a_wall_that_two_solids_of_a_tool_made_is_not_told_apart.rs`.

**One refusal, spelled twice.** `UncutRemainder` says that a dropped face held several faces, and that which of them its lost part held is not read. `lift` decides that by `maybe.is_empty()`, and `read_regions` by `of.len() > held.len()`. The key that it carries is the accumulation's in the one and the tool's in the other, and only its doc says which.

**It does come up.** A saddle that rests on the round wall of two overlapping round solids drops the merged wall whole: "a fate cut closes a ring on a curved face". The last test above is that shape, and 47 of the 50 cuts that the review drew of it have the row.

**Done when** `uncut_rows`, the two restatements, their part in the two checks and `UncutRemainder` are gone. If `BooleanNaming::uncut` alone leaves the record silent about the lost part, then a name reads the row instead.
