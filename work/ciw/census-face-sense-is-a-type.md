---
id: census-face-sense-is-a-type
kind: unit
title: Face::sense is a FaceSense type; the hand-fold ban is deleted
status: closed
opened: 2026-12-11
priority: P4
cost: H
design: true
refs: [8965]
closed: 2026-12-17
pr: 9469
branch: ciw/census-face-sense-is-a-type
---

From PR 8965 (Q7c, Ev: direction approved). `topo::Face::sense: pub bool` becomes a `Sense` type folded only through the normal's door (with a signed read for genuinely signed scalars), so the hand fold `if f.sense { v } else { -v }` is unspellable; `face_normal.rs`'s `no_source_file_folds_the_bit_by_hand` is deleted. DESIGN's orientation clause is unchanged. About 348 `.sense` reads in `crates/*/src`.

**2026-12-17, closed by PR 9469.** `geom_brep::FaceSense` replaces the bit on `Face`, the readback pose and every door that took the sense. It is folded through `OutwardNormal::from_chart` for a normal and `FaceSense::signed` for a signed scalar; `FaceSense::same_sense` reads the STEP bit for a reader that stores, prints or compares it. `face_normal::tests::no_source_file_folds_the_bit_by_hand` is deleted.
