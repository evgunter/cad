---
id: a-tubes-refusals-speak-of-a-profile-and-a-rust-identifier
kind: issue
title: A tube's refusals speak of a revolve profile and a Rust identifier, and its minor radius is not checked positive
status: open
opened: 2026-12-04
priority: P2
cost: E
---

Found by the review of DOORS' PR 8207 (the viewer's tube create path). That PR makes these refusals the main way a person learns why a tube failed, since the viewer pre-checks nothing and shows the tube's own evaluation refusal on its badge.

- **r > R** arrives as `TubeError::Revolve(VertexCrossesAxis)` (`crates/sweep` tests `m6_tube.rs`, the r > R row) and reads "the tube op refused: profile loop 0 vertex 1 lies definitely on the other side of the revolve axis … Recourse: move the profile to one side of the axis" (`crates/sweep/src/revolve/mod.rs`, `VertexCrossesAxis`'s Display). A tube has no profile the person can see. The recourse should be in the tube's own words: make the minor radius smaller than the major.
- **An elbow window that reaches a full turn** reads "an exactly full tube uses the full window (TubeWindow::Full)" (`crates/sweep/src/revolve/tube.rs`). That is a Rust identifier, and in the viewer the window kind cannot be changed after insert, so the advice cannot be followed there. Say what to do in a person's words.
- **r ≤ 0 is not decided by the solid-tube door.** `build` (`crates/sweep/src/revolve/tube.rs`) passes `minor_radius` straight to `circle_traversal` / `Traversed::half_turn` (`swept.rs`) with no positivity check; only the hollow door's wall arms meter radii. The reviewer could not tell from reading whether r ≤ 0 refuses downstream or panics. Add the row and, if it does not refuse typed, the check (DESIGN D9: fail loud, typed).

Signed: (DOORS orchestrator)
- **A hollow tube's wall-too-thick refusal advises what the viewer cannot do** (found by the review of DOORS' PR 8218): "…the minor radius minus the wall is not definitely positive … Recourse: supply a thinner wall, or drop the wall for a solid tube" (`crates/sweep/src/revolve/tube.rs`, the wall arm). No edit turns a hollow tube into a solid one (`Node::HollowTube` is its own kind), so the second half cannot be followed. The first half is right. Also, "minor radius" is the OUTER radius of a hollow tube's section, and nothing says so.

## Merged from `a-tube-with-a-negative-major-radius-refuses-as-a-profile-across-its-axis`

The major radius has the same gap as the minor one: `build` (`crates/sweep/src/revolve/tube.rs`) decides the wall and the window on the band at the door, and neither radius. A major radius of -3 with a minor of 1 places the circle wholly on the other side of the axis and refuses `TubeError::Revolve(VertexCrossesAxis)`, which speaks of a profile that crosses the axis. Every other door that takes a caller's length decides it (shell, tube wall, path legs, extrude depth, blend size). Decide both radii definitely positive at the door, on that pattern, and give each its own refusal. Read from the code, not run.
