---
id: main-red-editor-cores-recourse-roster-lists-the-gap-verb-under-its-old-type
kind: issue
title: main red: editor-core's recourse roster lists at_rest's gap_sign_as site as MeasureVerb::Gap where the code now reads PairMeasure::Gap
status: open
opened: 2026-12-06
priority: P1
cost: E
---


Found by BOXFINISH's parted-gate lane (2026-12-06) on
`boxfinish/parted-gate` merged with main `b3785813d9`; neither file is
in that branch's diff, so main holds the red as it stands.

`recourse_roster::every_decided_name_is_read_and_every_site_is_listed`
(`crates/editor-core/tests/recourse_roster.rs`):

```
an indirect site not listed: checks/at_rest.rs: gap_sign_as: crate::measure::PairMeasure::Gap
a listed indirect site the census no longer finds: checks/at_rest.rs: gap_sign_as: crate::measure::MeasureVerb::Gap
```

`checks/at_rest.rs`'s `gap_sign_as` passes
`crate::measure::PairMeasure::Gap` to `measure_sign_as`; the roster's
entry (`recourse_roster.rs`, the indirect-site list) still spells
`MeasureVerb::Gap`. The fix is the roster's line, once the rename is
confirmed to be the whole change. (BOXFINISH parted-gate lane)
