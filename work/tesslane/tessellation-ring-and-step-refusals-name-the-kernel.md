---
id: tessellation-ring-and-step-refusals-name-the-kernel
kind: issue
title: mesh: tessellate types a non-positive sizing step as a kernel defect; it is a panic, or a stored cone's fault to name
status: open
opened: 2026-10-21
parent: a-typed-kernel-defect-ending-may-launder-a-bug-d2-forbids
priority: P3
cost: E
---


A child of the census in `work/encl/a-typed-kernel-defect-ending-may-launder-a-bug-d2-forbids.md` (`## Census, second pass`, as of main 69ab780194). Why a typed kernel-only ending is wrong in either D2 class is in that row's "What".

## Sites

- `crates/mesh/src/types.rs` `TessellateError` `Display`, `RingOnCurvedFace` (~548; raised in `curved.rs` `tessellate_curved` and `trimmed.rs`). The door is `mesh::tessellate` over any body at rest. **Class 5, likely**: the text says "no construction produces one, so this is a kernel bug", which is a stale premise. But `topo::props`' `MassPropsError::RingOnCurvedFace` treats the same state as reachable and not yet measured ("move the cut so it crosses the face's edge"), and the Euler doors and a file both reach a curved face with an interior ring.
- `types.rs` `TessellateError` `Display`, `StepNotPositive` (~574). The door is `mesh::tessellate`. **Class 2, unsure**: every caller of `sizing.rs` `ceil_count` derives its step (`sqrt` of a non-negative ratio, or `cap_angular`), but representability (`half_angle > 0`) is checked only at tier 3, not at `set_face_surface`, so a negative stored half-angle may reach it. If one does, this site is class 1 and takes the face's lever. Probe it before any panic.

## Repair shape

- **Class 5** (`RingOnCurvedFace`): `NOT_YET_ENDING`, naming the face, as props does. A tessellation arm for the ring retires it.
- **Class 2** (`StepNotPositive`), once the probe above clears it: panic per `[failure]`, with its tests (`sizing.rs` ~1026) moved to `#[should_panic]`.

## Moved to TESSWORD (tessellation refusal words, mesh docs and contract hygiene) (2026-10-28)

Cut out of TESS by its semantic-seam split (`work/README.md`, Track size) when TESS measured 146 budget points against 30. Moved by `git mv`; the id and body are unchanged.

Moved from TESSWORD to TESSLIE on 2026-11-20, by `git mv`, when TESSWORD merged into TESSLIE: TESSWORD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one TESSLIE carries.

2026-12-24 (tracker clean-up): `TessellateError::RingOnCurvedFace` is gone from `crates/mesh`, so the first site and its repair are done. `StepNotPositive` is what is left (`crates/mesh/src/types.rs`, still "this is a kernel defect"): probe whether a stored negative half-angle reaches `sizing::ceil_count` past the finish's gate, and if none does, make it a panic.

- 2026-12-26 — moved from TESSLIE to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
