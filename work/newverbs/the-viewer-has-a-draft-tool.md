---
id: the-viewer-has-a-draft-tool
kind: unit
title: The viewer has a draft tool: pick the walls, the neutral plane and the angle
status: closed
opened: 2026-12-23
priority: P0
cost: M
parent: a-mould-draft-cannot-be-applied
closed: 2026-12-24
branch: newverbs/draft-tool
---

The tool over `a-document-and-python-draft-a-parts-walls`, by
`crates/viewer/GUI-DESIGN.md`.

**Review: single, style; letter M.**

## Closed

`crates/viewer/src/drafttool.rs`: the neutral plane is picked first, then
the walls, and the pull follows from the plane. The draft is inserted at two
degrees rounded to one figure of the notation (`0.01 pi rad`, 1.8 degrees,
by default), with the cursor in its angle, so the first preview of the lean is
the node itself (`crates/viewer/README.md`, *A create gesture commits the
node*). Its walls, neutral plane and pull re-pick from its reads.
