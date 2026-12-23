---
id: main-red-s3b-leaves-two-broken-doc-links-in-geom-brep
kind: issue
title: main red: S3b leaves two unresolved rustdoc links in geom-brep, so the doc gate fails every PR's lint job
status: closed
opened: 2026-12-02
priority: P1
closed: 2026-12-15
pr: 8050
---


At `origin/main` `2b5af53c6c`, `scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit` fails on `geom-brep` with two unresolved intra-doc links. The lint job carries the gate, so every PR that runs lint goes red there. Main's push runs skip lint, so main shows green. Seen on PR 7923's run 46945316622 (job `lint (fmt, clippy, gates)`). `cargo doc --no-deps -p geom-brep` reproduces both on a main worktree.

- `crates/geom-brep/src/curve_face/circle_roots.rs:85`: ``[`Self::Torus`]`` on `DoorRefusal`. S3b retired that variant (`dc958116c1`, "the section refusals that only a non-ring torus reached retire"), and the doc still points at it.
- `crates/geom-brep/src/offset.rs:227`: ``[`Margin::value`]``. `Margin` is no longer in scope in `offset.rs` after `7257dffb9b` ("the torus and the spiric hold RingTorus; geom and geom-brep migrate"). Either restore the path (``[`geom_core::Margin::value`]``) or reword the line.

The fix is two doc lines. `circle_roots.rs` is claimed by both germ and splice, and `offset.rs` is shell's. This is filed on germ's slate because S3b moved both.

## 2026-12-02: fixed on `embedchart/chart-image` (PR 8050)

That lane's lint job went red on these two links alone, so its PR carries
the two-line fix: the stale `X`/`Self::Torus` sentence on `DoorRefusal`
removed (the parameter and the variant are gone), and the link written
``[`geom_core::Margin::value`]``. `scripts/doc-gate.sh --workspace-pass
--skip-viewer-toolkit` passes with it. This row closes when that PR lands.

## Closed

2026-12-15, by PICKUP: fixed on main by **PR 8050** (`embedchart/chart-image`, merged 2026-12-03 as `3869c00125`), as the note above expected. On main `80508e943a`, neither `crates/geom-brep/src/curve_face/circle_roots.rs` nor `crates/geom-brep/src/offset.rs` holds the stale link (`Self::Torus`, a bare `Margin::value`).
