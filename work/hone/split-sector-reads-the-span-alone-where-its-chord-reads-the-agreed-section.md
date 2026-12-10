---
id: split-sector-reads-the-span-alone-where-its-chord-reads-the-agreed-section
kind: issue
title: the split's rule (a) reads a cylinder wall's reach over the span alone while its chords read the agreed section
status: closed
closed: 2026-12-09
opened: 2026-10-08
priority: P2
cost: E
---

Found by TANG PR 4292's second review (S5).

## What

The split reads a cylinder wall two ways:
- `splitting::rules::apply_rule_a` (and `wall_graze`) decide the sector rows (`split_sector_coplanar`, `tangent_sector_osculation`, `bends_into_material`, `enters_material`) at `face_extent`, which reads the wall's edges over their spans alone (`Reach::span_reach_from`).
- The chord the split then mints through that wall reads the plane×cylinder section through `chord_join::wall_section`, which serves only where the span-bounded and whole-turn reaches agree (`chord_join::agreed_section`). `wall_section` is lane-neutral, and the Boolean's germ join reads it on the declared-tangency path.

So a sector rule (a) reads as grazed, or as definitely not coplanar, can still escalate at its chord with `pc_axis_plane_parallel_disagreement`. Nothing is served wrong, but the split refuses later, at a different row than the one that decided.

## The shape of a fix

This goes away when the agreed reading does: `germ-takes-the-span-bounded-face-reach-alone` (TANG, parked on D10's declared path) lets a section read where no declaration is carried take the span alone. Until then, either:
- rule (a) reads the agreed reading too, giving up the split rows' served-where-main-escalated (1,582 plane and 1,011 cylinder samples in PR 4292's differential); or
- the split lane passes `wall_section` a lane flag. The review ruled the second out ("wall_section stays lane-neutral").

## Slate triage (2026-10-26, CLEAVE)

- Re-banded P4 → P2: the sector and its chord read one wall at two reaches: margins decided one at a time, or one verdict read off two decisions: interval and error propagation, P2 by `work/README.md` Priority.
- Moved to HONEPAIR (`work/honepair/`) by `git mv`, id and body unchanged: the P2 track opened for one verdict decided on one margin at its own reach: rows that decide two margins one at a time, compose two readings, or lever a reading at the wrong extent. CLEAVE measured 270.5 budget points against 30 and split on its priority seam (Ev, in chat, 2026-10-26).

## The D10 hold has lifted (2026-11-03)

INTENT closed on 2026-10-30 with D10's umbrella row (#6103,
`docs/doc-ledger/intent-leaves-the-tracker.md`). The row the fix above
names, `germ-takes-the-span-bounded-face-reach-alone` (now LEVER's), is
not parked on D10: stage 4 PR B released it on 2026-10-08, and it is
open. This row is dispatchable, either with that row or by one of the
two interim shapes above.

Moved from HONEPAIR to HONE on 2026-11-20, by `git mv`, when HONEPAIR merged into HONE: HONEPAIR held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONE carries.

## Closed

Stale on `origin/main` at f1ad5e4675 (vetted 2026-12-09, HONE vetting lane).
The two readings the row sets against each other are now one.
`chord_join::agreed_section` and the
`pc_axis_plane_parallel_disagreement` row are gone (PR 6596,
cover-levers, removed them): `chord_join::wall_section` reads a
cylinder wall over its face's cover (`section_reach`:
`crate::cover::face_axial_range` and `crate::cover::face_reach_from`),
and the sector rules' `face_reach::face_extent` reads
`crate::cover::face_reach_from` too. Rule (a) and the chord it mints
read one reach, so the later refusal the row describes has no row to
come from.
