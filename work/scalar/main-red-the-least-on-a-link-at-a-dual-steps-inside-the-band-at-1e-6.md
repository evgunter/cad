---
id: main-red-the-least-on-a-link-at-a-dual-steps-inside-the-band-at-1e-6
kind: issue
title: Main red at 1e-6: the least on a link at a dual is checked by a difference whose step lies inside the band
status: open
opened: 2026-12-25
priority: P1
cost: E
---


`link::oracle_rows::a_least_keeps_its_values_bits_at_a_dual`
(`crates/topo/src/link/oracle_rows.rs:576`), added by PR 10940, fails at ε
1e-6 in the hosted kernel job of PR 10504 (job 159966915944), whose diff does
not touch the link:

```
(-0.4, 0.1, 0.4)–(0.4, 0.2, -0.4), trough false: tangent 0.5, differences 0 and -0
```

The row compares the dual's tangent with the differences of `f64`'s value at a
step of `1e-6`. At ε 1e-6 that step lies inside the band, where the least reads
the same value at both ends, so both differences are 0. At the default ε it
passes. Run alone on main at `0dd9118e6a` and on the first parent of PR 10504's
merge: green at 1e-9, red at 1e-6 with these figures, on both.

It turns the kernel job red for each PR that runs the ε-sensitive set of `topo`.

**Done** when the row passes at 1e-9, 1e-6 and the least ε: a step taken from
the band, or a segment whose rate a longer step still reads.
