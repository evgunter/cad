---
id: run-checks-inside-a-symbolic-session-nests-the-coincidence-doors-session
kind: issue
title: run_checks over a Sym<Interval> evaluation, called inside the session that evaluation needs, panics: the coincidence door opens a session of its own
status: open
opened: 2026-12-10
priority: P2
cost: M
---


## Finding

Filed by SYM from `work/sym/the-chain-demo-detects-no-self-intersection.md`.

An `Evaluation<Sym<Interval>>` is built inside
`geom_core::sym::with_session_retry` (`demos/tour/src/chaintol.rs`
`sym_leaf` is the pattern). Calling `run_checks` with
`ChecksConfig::default()` on it inside that same session panics in a
build with debug assertions (the tour's release profile arms them):

```
panicked at crates/geom-core/src/sym.rs (with_session_in): symbolic sessions do not nest
  geom_core::sym::with_session_in
  editor_core::coincide::replay::with_replay_session
  editor_core::coincide::replay::rungs
  editor_core::coincide::prove
  editor_core::checks::door_findings
  editor_core::checks::run_checks_on
  editor_core::checks::run_checks
```

Run outside the session instead, the registry reads a product whose
gather does not finish (33 edges' stored curves do not certify), so
there is no order of calls under which the registry answers about a
`Sym` evaluation of this document. In a build without debug
assertions the nested call runs on the outer session, which
`with_session_in`'s comment calls sound; the debug build is the one
that says the contract is broken.

## What a fix needs

The coincidence door's replay either joins a session the caller holds
(as `with_session_in`'s release arm already does, minus the receipt
muddle it names) or says in its signature that it must be called
outside one, and `run_checks`' documentation says which.

## Read 2026-12-26 (nothing run)

Still so: `with_session_in` (`geom-core/src/sym.rs`) keeps its
`debug_assert!(!nested)`, the door opens its session through
`with_replay_session` and `sym::deferred::with_deferred_session`, and
`run_checks`' docs do not mention a session.

**The release arm is not sound for this caller**, which the finding above
takes on the comment's word. Nested, `with_session_in` just runs the closure
on the outer session, and `with_deferred_session`'s closure sets
`sess.deferred = Some(Deferred::default())` on whatever session is installed.
That is then the caller's. It is the only assignment to the field in
`geom-core/src`, and nothing sets it back to `None`. So after `run_checks`
returns, every later decision in the caller's session goes through
`deferred::defer` and takes the numeric channel's answer, where before it went
on to the symbolic tier. The door also runs at the caller's budget and rules,
not its own `BUDGET` and `SymRules::shipped()`.

So the first fix shape ("join a session the caller holds, as the release arm
already does") does not work as it stands: joining has at least to save and
restore `deferred`. Setting the caller's session aside for the door's and
putting it back would leave neither with the other's state; whether the mint
scope (`mint::SessionRoot`) allows that was not traced.
