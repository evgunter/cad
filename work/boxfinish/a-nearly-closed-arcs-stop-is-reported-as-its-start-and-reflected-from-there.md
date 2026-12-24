---
id: a-nearly-closed-arcs-stop-is-reported-as-its-start-and-reflected-from-there
kind: issue
title: A nearly closed arc's stop is reported at its start, and the circles' other root is reflected from there: Ok(1) in one order and Ok(2) in the other at a band of 1.3
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found in the second read of PR 10287. A wrong answer on main (`d5dadc670a`) as on
that PR, at `f64`, in one order, at `e/z = 1.3`. The shipped ratio is 10.

An arc comes round to within `0.8 ε` of its start. Its stop stands `0.6 ε` off
another circle that crosses it square, and its start `1.4 ε`. The stop's meeting
is reported at the start, `1.4 ε` off. `crates/geom-brep/src/curve_pair/pose.rs`
`coplanar_circles` reflects the start's angle for the other root, reads it
`1.4 ε` off, past the band, and answers `Ok(1)`. The other order lists both.

A found meeting's angle stands up to the zero from the point that met, so its
reflection is up to twice that off the root. A line and a conic ask whether the
reflection is the other root (`reflected`), by the ring. Two circles take it for
one without asking.

**Owed:** the meeting reported at the end that met; or a reflection that is read
for what a found meeting's angle is worth, in both arms.

**Closes when** `a_nearly_closed_arcs_stop_is_not_reflected_as_its_start` is a row
and green (the branch `review/one-root-1`,
`crates/geom-brep/src/curve_pair/one_root_review_2_rows.rs`).
