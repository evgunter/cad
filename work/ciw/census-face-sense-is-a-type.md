---
id: census-face-sense-is-a-type
kind: unit
title: Face::sense is a Sense type; the hand-fold ban is deleted
status: open
opened: 2026-12-11
priority: P4
cost: H
design: true
refs: [8965]
---

From PR 8965 (Q7c, Ev: direction approved). `topo::Face::sense: pub bool` becomes a `Sense` type folded only through the normal's door (with a signed read for genuinely signed scalars), so the hand fold `if f.sense { v } else { -v }` is unspellable; `face_normal.rs`'s `no_source_file_folds_the_bit_by_hand` is deleted. DESIGN's orientation clause is unchanged. About 348 `.sense` reads in `crates/*/src`.
