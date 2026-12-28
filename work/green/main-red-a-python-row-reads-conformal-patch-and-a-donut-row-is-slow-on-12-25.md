---
id: main-red-a-python-row-reads-conformal-patch-and-a-donut-row-is-slow-on-12-25
kind: issue
title: Main red on 12-25: pncad's two-arms row reads conformal_patch where it pins vertex_on_face, and a donut row is over the one-second bar
status: closed
opened: 2026-12-25
priority: P1
cost: E
closed: 2026-12-25
---

Read off PR 11196's hosted run 51842295443. That PR changes no Rust and no
Python that the suite runs.

- **`python suite`**: `test_validate.TestTheRefusalsShape.test_two_distinct_arms_arrive_off_one_raise`
  (`crates/pncad-py/tests/test_validate.py:507`): an `unrecorded_contact`
  finding's `contact_kind` is `conformal_patch`, and the row pins
  `vertex_on_face`. Red the same way on main at `9604c3f0a56`, run by itself.
  The nightly's suite was green at `977a256b55`, and the test file last changed
  at `f1058f8efd` (12-25). Not traced further.
- **`test (kernel)`**: `sweep::all a_torus_is_claimed_once::a_small_window_in_a_donut_is_sound`
  costs 2.6 s alone, over the 1.0 s that `scripts/check-fast-set-times.py`
  holds. Hosted, on main's code.

**Done** when the pin follows a traced cause, and the donut row is faster or in
the slow set, by whoever knows what it proves.

## Closed (GREEN, lane B, round 9)

Both are settled on main (`a3c1da3fa4f`).

- **The Python row**: ATRUST's PR 11248 (`6ab2c02b519`, merged after the red reading at `9604c3f0a56`) re-pinned `test_two_distinct_arms_arrive_off_one_raise` to `conformal_patch`, the contact kind the census now reads for the cylinder's seat. SCALAR's PR 11219 then moved the cylinder half over the slab's edge. On main the test passes, run locally against a cdylib built at `a3c1da3fa4f` (`crates/pncad-py/run-python-tests.sh`'s staging, the one test by itself).
- **The donut row**: GREEN's PR 11238 (`7619960524b`) moved `a_torus_is_claimed_once::a_small_window_in_a_donut_is_sound` into the slow set. It passes on main locally.
