---
id: main-red-the-python-binding-census-finds-evaluation-parts-sym-neither-spelled-nor-listed
kind: issue
title: Main red: the Python binding census finds Evaluation::parts_sym neither spelled nor listed
status: open
opened: 2026-11-29
---


Found by the fixed-ray unit's hosted run (PR 7848, `python suite (wheel
+ guide + north-star)`, 2026-11-29), on a diff that does not touch the
field.

**What is red.**
`crates/pncad-py/tests/test_binding_census.py`,
`TestBindingCensus.test_every_member_of_a_matched_type_is_spelled_or_listed`:

```
AssertionError: Lists differ: ['Evaluation::parts_sym'] != []
1 member(s) of a curated type Python spells identically are neither
spelled by the namesake nor listed
```

`Evaluation::parts_sym` is a public field of `editor-core`'s
`Evaluation` (`crates/editor-core/src/eval/mod.rs`), on main since the
session-state work of 2026-11-23/24. The census wants it spelled on the
Python namesake, or listed in `MEMBERS_BOUND_AS` or `MEMBERS_NOT_BOUND`.

**Why PRs did not see it.** The python suite runs on a PR only when the
change filter selects it; the PR that added the field did not select
it. PR 7848 selected it (its diff touches `geom-core`) and inherits the
red. The same class as
`a-pncad-surface-change-skips-the-python-census`.

**What closes it.** The field spelled or listed, by whoever owns the
session-state surface, and the suite green on main.
