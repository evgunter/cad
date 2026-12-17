---
id: a-boolean-refusal-whose-payload-holds-no-site
kind: issue
title: Escalated, ToolFuseRefused and the refusals whose keys carry no operand cite no site: BooleanError::site() answers empty for them
status: open
opened: 2026-11-30
priority: P2
cost: M
---


Found by `vgeom/boolean-site`, which added `BooleanError::site()`
(`crates/topo/src/boolean/site.rs`, `impl BooleanError`'s `site`): the
operand entities a refusal cites, for the viewer to light on a failed
boolean's stand-ins (VGEOM, Ev's ruling on PR 7761). Several refusals
carry a place in their run but not in their payload, so `site()`
answers empty for them and the picture can light nothing:

- **`Escalated { decision, diag }`** — the commonest in-band refusal.
  `BooleanDecision` (`refusal_routes.rs`) names the question asked,
  never where: none of its arms holds a key. The raise sites know the
  pair (`zip.rs`'s seam sense knows `a_face`/`b_face`; the coincidence
  doors know the face pair they read).
- **`ToolFuseRefused { why: Step(..) }`** — the cut's tool fuse
  (`nary.rs`, the `NaryRefusal::Step { error, .. }` arm mapped into
  `ToolFuseRefusal::Step`) drops the member index, and the inner
  error's keys index the fold's accumulation and a solid carved out of
  `B`, which `B`'s keys do not name without that index.
- **`NonFiniteSectorChord` / `UnderflowedSectorChord { vertex, face }`**
  — no operand tag, and no production site raises either on
  `BooleanError` (only `standing_rows.rs` builds one; the live raise is
  `SplitReduceError`'s). Either give them an operand or delete them.
- **`Euler`, `Join`, `Containment`, `SplitLineage`,
  `OneRecordUncertified`** — nested refusals whose keys carry no
  operand. `Join` is raised on an operand's clone before the combine
  (`join::germ_branch`), so its keys are an operand's, but not which
  one. Most are kernel faults (row 4), where a site helps a bug report
  more than a person; `Containment` is not. (`LineageRow` and `Carve`
  are tagged where their payload names the operand:
  `LineageRows::EdgeDivisions(Some(op))` / `NullEdgeCopies(op)`, and
  `CarveStep::Kept(op)` with a kept/dropped cell. The rest of their arms
  hold a split's, the combined body's or no key.)

The repair, per variant: carry the cited keys with their operand (or
side) in the payload, then give `site()` the arm. `site()` is
exhaustive with no catch-all, so each new payload field shows where it
goes.
