---
id: register-equal-and-free-identity-are-answered-by-every-scalar
kind: issue
title: Real::register_equal and Decide::free_identity are methods every scalar answers, where only a symbolic scalar has a meaning for them: move them onto the expression
status: open
opened: 2026-11-23
priority: P3
cost: M
---

Found by BOXFINISH's expression-question unit (PR 7488), which gave a
scalar's expression a type (`Real::Expression`) and made ERROR-DESIGN
E12's structural question a method of it
(`geom_core::Expression::proves_zero`), a type error at a numeric
scalar (`crates/geom-core/README.md` EX1).

Two older surfaces whose whole meaning is symbolic are still methods
every scalar answers:

- `Real::register_equal` (`crates/geom-core/src/real.rs`): at `Sym<T>`
  it records a constructor's theorem in the session's registry; at
  `f64` and `Interval` it checks the claim at the value and records
  nothing; the trait's default answers `Unwitnessed`.
- `Decide::free_identity` (`crates/geom-core/src/predicate.rs`): at
  `Sym<T>` it mints the identity's graph over a free atom; the default,
  which every numeric scalar takes, drops the identity and returns
  `self`.

Both were outside PR 7488's fence. What would close it: each becomes a
method of the expression (or takes a bound only the symbolic scalar
meets), so a numeric scalar has no impl to answer with, and the
numeric witness check `register_equal` does today is named as what it
is.

## Merged from `free-identity-is-two-expressions-in-one-scalar`

`free_identity` at `Sym` returns a scalar whose number is the caller's margin and whose node is an identity over a free variable; the identity's own number is thrown away. It is the one place where a `Sym`'s number is not its node evaluated, and EX2 (PR 8855) names it as the exception. Moving it onto the expression has to settle that: a pair that is not a scalar, a node for the reading, or as it is with a reason. Its callers have not been read. Every free variable also mints one shared node, `nullary(at.value, SymOp::Free, 0)`, at whatever number its caller passes.

PR 10688 is evidence for a margin type that can only be decided. Because `free_identity` returns an ordinary scalar, the read door met its number with its node and read a false zero, arithmetic on it proved false zeros, and `register_equal` recorded two unequal nodes as equal. `Sym` now marks such a value and refuses each; a type with no arithmetic would leave none of them to refuse. Every caller decides the margin as returned.
