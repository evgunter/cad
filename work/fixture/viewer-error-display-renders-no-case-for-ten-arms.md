---
id: viewer-error-display-renders-no-case-for-ten-arms
kind: issue
title: Ten arms of the viewer's error enums are rendered by no suite under crates/viewer/tests
status: open
opened: 2026-12-26
priority: P4
cost: E
---


`crates/viewer/tests/error_display.rs` holds each sentence it renders to
its enum's whole roster of variant identifiers, and a new variant stops
the suite compiling until the roster names it. Only `CameraError`,
`CameraOpError`, `IdMapError` and `EdgeNameFault` go through
`test_utils::f6::assert_f6_every_variant`, which also requires a case for
every arm. The other rosters can name an arm that nothing renders.

No file under `crates/viewer/tests/` names these arms (a `grep` for
`Enum::Arm`, so an arm that a suite reaches through a door without naming
it is a false hit, and tests inside `crates/viewer/src` were not
searched):

- `SceneError::NoProduct`
- `SceneDocError::Dimension`, `SceneDocError::Edit`
- `PickError::VertexName`, `PickError::NotYet`
- `PickIndexError::GivenUp`, `PickIndexError::Names`
- `PlacementError::NoneBeside`, `PlacementError::NotAMate`,
  `PlacementError::KindUnread`

**Owed:** a case for each, and `assert_f6_every_variant` over the enums
whose arms can then all be written down.
