---
id: main-red-the-binding-census-meets-mass-and-two-of-its-readings-unlisted
kind: issue
title: Main red: the Python binding census meets Mass, MassProperties::closed and MassProperties::quadrature unlisted
status: open
opened: 2026-12-25
priority: P1
cost: E
refs: [10920]
---

`python3 -m unittest crates/pncad-py/tests/test_binding_census.py` has two reds on main at `a1af15a715a`, both since PR 10920 (merged 05:26Z):

- `test_every_curated_name_is_bound_or_listed`: `Mass` is a curated name of the façade, and is neither bound in Python nor listed (`BOUND_AS`, `NOT_BOUND`).
- `test_every_member_of_a_matched_type_is_spelled_or_listed`: `MassProperties::closed` and `MassProperties::quadrature` (`crates/topo/src/props.rs:109` and `:114`) are neither spelled by Python's `MassProperties` nor listed (`MEMBERS_BOUND_AS`, `MEMBERS_NOT_BOUND`).

Fix: spell the two sums in Python, or list the three names with the family that they belong to. Whether Python should read a volume's closed sum apart from its enclosure is SCALAR's to say.

Seen while landing PR 10874, which touches neither.
