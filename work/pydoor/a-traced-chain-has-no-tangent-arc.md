---
id: a-traced-chain-has-no-tangent-arc
kind: issue
title: A traced chain has no tangent arc: a rounded lug drawn up to a face is written as raw steps in Rust, and cannot be written in Python
status: open
opened: 2026-12-26
priority: P2
cost: E
---

Found by DEMOS drawing the clevis's ear down to its foot (`demos/tour/src/clevis.rs`, `ear_outline`, 2026-12-26).

A lug with a round top is two straight sides and a half-circle tangent to both. Its sides run down to the face that it stands on, so it is drawn as a traced chain. The free lattice says the top in words (`.tangent().arc_to(End { p })`), and both languages have that. The traced chain does not:

- **Rust.** `pncad::trace::Chain` (`crates/pncad/src/trace.rs`) has `tangent`, and its one arc is `arc_about`. An arc about the pin's centre meets the side at a turn of zero, and the replay refuses it: "if smooth, continue smoothly (`tangent`) instead of a direction, into ... arc by its end (`End`)". The recourse names a step that `Chain` has no method for, so the scene drops to `then_steps([ProgramStep::ArcTo(ProgramArcData::End { target })])`.
- **Python.** `Chain` (`crates/pncad-py/src/py/trace.rs`) has no `then_steps`, so the arc cannot be written at all. Nor can the seam: the loop closes smoothly at `Start`, which needs `Start.arrives_tangent()`, and `ChainTarget` takes only `Start`, a point or a `TraceTarget`. Rust writes it as `ProgramTarget::StartArriving`.

The seam cannot be moved to a corner instead. The lug's only two corners are on the trace, and a chain cannot start on a trace (`Chain::at` takes a point).

This is not `work/trace/an-arc-runs-to-a-crossing-only-about-a-centre.md`: the arc here ends at a written point, which the document already lowers.

**Done when** `Chain` has a method for the arc along the heading to a target in Rust and in Python, Python's `Chain` closes at `Start.arrives_tangent()`, the scene's ear uses the method and its gap comment is gone, and `TestClevis` (`crates/pncad-py/tests/test_north_star.py`) draws the ear down to the foot. Row 52 of `docs/guide/north-star-audit.md` is then a YES.
