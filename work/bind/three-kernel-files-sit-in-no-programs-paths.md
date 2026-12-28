---
id: three-kernel-files-sit-in-no-programs-paths
kind: issue
title: three live kernel files are in no program's paths: editor-core mc.rs, names/interrogate.rs, topo flush.rs
status: closed
opened: 2026-09-09
closed: 2026-12-24
priority: P4
cost: E
---


Found by LIB-MIRROR (PR #2271) while announcing its kernel derive
touches on the owning programs' logs: `work/*/program.md`'s `paths:`
globs cover none of `crates/editor-core/src/mc.rs` (the advisory
Monte Carlo lane), `crates/editor-core/src/names/interrogate.rs`
(`Denotation`, `face_frame`, the interrogation doors) or
`crates/topo/src/flush.rs` (the flush findings). A change there has
no tracker to announce on, so the announce-rather-than-avoid rule
has nowhere to land, and a program closing its walk cannot know the
file is drifting under it. Not LIB's to fix — territory is each
program's `program.md` — but LIB is the program that touched all
three this run (LIB-MC, LIB-DISCRIMINANTS, LIB-MIRROR), so it is
filed here with the three paths for whoever draws the next
territory map (`work/README.md` says how paths are claimed).

## A fourth (2026-09-09, LIB-HELPER)

`crates/editor-core/src/expr.rs` — the expression layer, touched by
LIB-SEATS and LIB-HELPER this run — is also in no program's `paths:`.

## Closed (2026-12-24, tracker clean-up): moot

`crates/topo/src/flush.rs` no longer exists and `names/interrogate.rs` is in two programs' `paths`. Since 2026-11-03 a finding whose ground no program covers goes on the slate of the best-fitting live program, so an unowned file needs no row.
