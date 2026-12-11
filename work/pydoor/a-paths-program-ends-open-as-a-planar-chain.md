---
id: a-paths-program-ends-open-as-a-planar-chain
kind: unit
title: PATHS ends a program open: a planar open chain of line and arc legs, lowered at every lane scalar
status: closed
closed: 2026-12-06
opened: 2026-12-05
priority: P1
cost: M
---


The first of the units for the ruling on PR 8438 (DESIGN `[variables.kinds]`, `Path`). Parent issue: `node-sweep-has-no-evaluating-spelling`.

**What.** The `profile` crate cannot end a program open: `drive()` (`profile/src/path/program.rs`) refuses `Walked::Open(tip)` with `ReplayErrorKind::Transition { verb: None }`, and the lowering (`Core::finish` in `path.rs`) yields only `ClosedLoop`. The crate docs say "no way to write an open chain".

**Done when.**
- A PATHS program can end open, and lowers to an open chain type. It holds its start pose and its legs in order: line (length), arc (`Arc2`: centre, radius, signed sweep) and the joints. A joint is either declared tangent or a corner (a corner is admitted: the sweep reads it as a radius-0 pivot).
- The rule for which tip states may end a path is stated by the type or by one table. A pending fillet arrival (`Open`, `RadiusArrival*`, `ViaArrival*`) refuses.
- Recording and guided replay variants exist as for closed loops, so a document replays the chain at each lane scalar under the f64 structure record (`replay_recording` / `replay_guided`).
- `docs/PATHS-DESIGN.md` gains the open terminal in present tense (§7 already admits the planar open chain), and the `profile` crate docs drop "no way to write an open chain".
- Tests cover: line-only, arc-only, a mixed tangent chain, a chain with a corner, the refusal of a pending fillet, and lane replay agreeing with f64.

**Ground.** PROFILE's (`crates/profile`): a crossing; announce it in the PR.

**Tier.** Single FULL review on Opus 5.5 (Fable unavailable this sitting; new type in a lattice with replay and recording seams, so correctness is at risk beyond style).

- 2026-12-06 — closed by PR 8464: `replay_open` lowers a PATHS program that ends open to an `OpenPath` (`PlanarChain` of line/arc legs with Tangent/Cusp/Corner joints), sharing `Core::lower` with `finish`. Single FULL review on Opus; fix pass taken. (PYDOOR orchestrator)
