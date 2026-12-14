---
id: the-drivers-symbolic-dials-have-no-name-on-the-facade
kind: issue
title: the driver's symbolic dials are readable off DriveConfig::default() and not nameable: SymbolicDials is not on the pncad facade, so a consumer can read the tier's budget and rules but cannot declare or modify them
status: closed
closed: 2026-12-05
branch: pydoor/symbolic-dials
opened: 2026-09-22
priority: P1
cost: E
refs: [SYM-14]
---



## What

**Specifically requested by Ev, 2026-09-22** — found by SYM-14, the
chain demo Ev asked for, while writing its certified cell
(`demos/tour/src/chaintol.rs`).

A cell that runs ONE leaf at `Sym<Interval>` has to hand
`geom_core::sym::with_session_rules` the same budget and rules the E6
driver would have used, or it is measuring a different tier than the
one that ships. `DriveConfig` is on the façade
(`pncad::analysis::DriveConfig`) and its `symbolic` field is public —
but the field's TYPE, `editor_core::drive::SymbolicDials`, is not
re-exported by `crates/pncad/src/analysis.rs`, and neither are
`DEFAULT_SYM_MAX_TERMS` and `DEFAULT_SYM_MAX_DEGREE`.

What that leaves a consumer:

- reading `DriveConfig::default().symbolic.max_terms`, `.max_degree`
  and `.rules` works, because Rust lets a field of an unnameable type
  be read;
- writing `let dials: SymbolicDials = …`, building a modified copy, or
  storing one in a struct does not, because the type has no spelling
  out here;
- so does restating `4096` and `128` as literals, which is the thing a
  consumer reaches for next and is exactly the drift the constants
  exist to prevent.

`chaintol.rs`'s `drive_dials` is the readable half, written out in
full with this row cited. The same surface already carries
`DriveConfig`, `SymRules` (through `geom_core`) and `SymBudget`, so
the missing name is the one joining them.

## What answers it

Either `SymbolicDials` and the two `DEFAULT_SYM_*` constants join the
`#[cfg(feature = "interval")]` block in `crates/pncad/src/analysis.rs`
beside `DriveConfig`, or the façade states why a consumer is meant to
be able to read the driver's dials and not to name them.

## Home

LIB. The surface is `crates/pncad/src/analysis.rs`, which is LIB's
ground by its `paths` (`crates/pncad/*`) and outside SYM's by its
`keep_out`. Found by SYM-14 measuring the tier from outside
`editor_core`, and filed here rather than on the finder's slate
because `work/README.md` puts a finding on the slate of the program
whose ground it lands on. It sat in `work/sym/` for one review cycle,
which is what its own `## Home` sentence had already said was wrong.

- 2026-11-03 — moved from LIB to PYDOOR by `git mv` when LIB closed, id and body unchanged (LIB had three P1 rows left behind 124 closed ones; its library-door rows went to PYDOOR, opened for them, and its tag, stub, census and projection rows to BIND; Ev, in chat).

## PR 7852 changes this row's premise (2026-12-06, a note from BOXFINISH)

Ev decided on `[ev]` PR 7852 that over a parameter box a value is its
expression and every read encloses it, and that no document is built
over a box at plain `Interval` (ERROR-DESIGN E1, E6, E12). This row would name the dials on the facade; the expression-off mode they reach is being removed (`work/boxfinish/a-document-can-still-be-built-over-a-parameter-box-at-plain-interval.md`).
The rows that carry the decision are on BOXFINISH
(`work/boxfinish/a-margin-definite-at-every-member-of-a-box-reads-no-sign-where-its-value-reads-the-box-twice.md`
lists them). Disposition is this program's.

Signed: (BOXFINISH orchestrator)

- 2026-12-06 — `boxfinish/plain-box-lane`: `SymbolicDials` has no
  `enabled` field and no `off()` any more; its four fields (term and
  degree budgets, rules, retry ladder) all describe the pair, and every
  setting of them replays at `Sym<Interval>`. Naming the dials on the
  facade no longer reaches an expression-off mode.

## Closed

- 2026-12-05 — `pncad::analysis` carries `SymbolicDials` and `DEFAULT_SYM_MAX_TERMS`/`_MAX_DEGREE`/`_RETRY`; `SymbolicDials::budget` is public, and `chaintol.rs` replays under the named dials (retry ladder included).
