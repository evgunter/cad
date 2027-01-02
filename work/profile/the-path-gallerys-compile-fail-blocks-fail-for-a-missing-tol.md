---
id: the-path-gallerys-compile-fail-blocks-fail-for-a-missing-tol
kind: issue
title: Most of the path gallery's compile_fail blocks fail for a missing tol, not for the state they show
status: open
priority: P3
cost: E
opened: 2026-12-24
---

The compile-fail gallery in `crates/profile/src/path.rs` (module docs,
"Off-lattice states are unreachable") shows one ill-typed chain per
block. The lattice's doors that decide something take a `Tol`, and the
blocks at `path.rs:193`, `:225`, `:231`, `:281`, `:291`, `:301`, `:312`, `:345`
and `:360` call `angle`, `toward`, `line_to`, `circle`, `fillet` or `fillet_arc`
without one. Each therefore fails to compile for its argument count,
whether or not the state it shows is still unreachable, and a stable
toolchain does not check the code after `compile_fail`, so nothing says
so. Two blocks of this kind, which called `arc_to(Via)` and
`arc_to(Center)` off a `Directed` tip ill-typed, stayed green when those
rows were added.

**Done when** every block passes its `tol`, so that the one error left
is the one it shows. Taking the last call out of a block should then
leave it compiling, and that is the check to run by hand on each. The
four blocks on `arc_to`'s modes and the sealed trait (`path.rs:240`,
`:251`, `:258`, `:268`) already do.
