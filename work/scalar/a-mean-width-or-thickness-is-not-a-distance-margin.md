---
id: a-mean-width-or-thickness-is-not-a-distance-margin
kind: issue
title: Margins metered as a mean width (2A/P) or mean thickness (V/A) are not distances within which a point is right to ε
status: open
opened: 2026-10-16
priority: P1
cost: H
---


DESIGN `[intrinsic.epsilon]` and `[tolerance.margins]` (the principle-first
revision of `docs/DESIGN.md`): ε bounds the deviation at a single point,
and a margin is a distance at which a point is or is not within ε. A mean
width `2A/P` or a mean thickness `V/A` is not such a distance (Ev,
2026-10-16: V/A "is not checking 'things are right to within distance
eps'"), and the revision drops both from the blessed `Margin` doors. The
code still meters with them:

- `crates/geom-core/src/predicate.rs:743-762`: `Margin::over_lever`'s
  docs name `2A/P` and `V/A` as its cases. Most of its ~68 call sites
  divide by a lever at which the quotient is a real point displacement
  (a cross-product norm over a length), and those stay.
- `crates/geom-brep/src/props/curved.rs:140,1441,1485,1501,1514,4404`:
  region and face area signs metered as a mean width `2·A/P`.
- `crates/geom-brep/src/props/quad/`:
  mean width and "check 7's V/A metering".
- `crates/editor-core/tests/dsc_checks.rs:288-403`: tests posed on V/A
  in band.

Related, already filed: FLUSH's shell-role reader (PR 5119,
`work/flush/check-10-reads-a-cavitys-role-from-its-volume-sign.md`)
retires V/A as the reader of a shell's role and orientation, and its
follow-up row `the-volume-backstops-plus-v-posture-reads-a-sign-the-side-reader-cannot`
takes the boolean volume backstop. This row is the rest: every sign
decided on a mean width or thickness, which no row questions today. For
each site, either meter the sign at a lever where it is a point's
displacement, or decide it by its certified sign alone (as PR 5119 does
for the volume fallback).

## The volume backstop left the operation path (2026-10-27)

PR 5842, under `[ev]` PR 5780 (the boolean's volume relations are a test oracle, `topo::test_support::volume_relations`), deleted the backstop: `BooleanError::{ResultVolumeImplausible, VolumeUnmeasured, VolumeCorrupt, VolumeUndecided}`, `BooleanDecision::VolumeBackstop`, `AtRestPolicy::gate_volume_backstop` and the `volume_backstop*` predicates are gone. The backstop's V/A readers are gone with it (FLUSHTAIL's `the-volume-backstops-plus-v-posture-reads-a-sign-the-side-reader-cannot`, closed); the other sites stand.

Moved from `work/issues/` to `work/scalar/` on 2026-11-03, when the `work/issues/` bucket was retired (Ev's direction, in chat); id and body unchanged.

- 2026-12-23 — P1, from P2: a design page marks this as *Not yet*, and
  shipped signs are metered in a way that DESIGN `[tolerance.margins]`
  rules out, and it carries the exception.

## The design (2026-12-23)

Weighed by three designers, who agree. What is Ev's to say is in `docs/DESIGN.md` `[topology.operators]` ("Which way a loop turns"). This section is what follows from it, and what was decided here.

**The reader.** One home, `crates/topo/src/loop_winding.rs`, asks a loop, or a run and the curve that closes it, in this order:

1. **Structure.** Drop each edge that the loop runs both ways, and each that it runs back along one an operation recorded as the same place. If nothing is left the loop encloses nothing, and an order that is still needed is the record's.
2. **A ray** in the face's surface (or its unrolled chart), aimed at an edge's middle from beyond the loop, each edge in turn, at a shallow angle to its normal as the shell's reader aims (`AIM_INCIDENCE`). A crossing within the band of a vertex counts half for each of its two edges, a ray along an edge reads nothing, and a crossing shallow to the ray spans the whole stretch where its edge is in band of the ray (`Crossings::push_span`). The first nonzero running count is the turn. A ray only *nominates* a pair: the pair's own distance decides whether the two are too close. Where one ray meets such a pair and another reads, the one that reads decides.
3. **The area's sign**, by its enclosure alone, where no ray reads and every two edges are definitely apart, those that meet by `[topology.census]`'s number for cells that meet.
4. Else a refusal that names the two edges and their distance.

A tie (`PierceRingRecord::ties`) holds two germs' order at one vertex. It says nothing of where a run goes next, so it never answers for a run that structure has not brought down to the partner germ's own chord.

**The sites.**

| Site | What becomes of it |
|---|---|
| ring runs on a plane, `loop_holds_outer`, `merged_outline_ring`, the splitter's `loop_sense` | the reader |
| `certify_section_area`, `boolean::fate::ring_winding`, `sweep`'s `loop_turn` | copies of the sum: they go, and read the reader |
| check 6 | the reader. Two edges too close to call refuse as undecided (Ev, PR 9726); two that touch are a touch, which tier 3 hands to the gate. Slabs exactly Kε thick would newly refuse, since the rule asks for more than that: their fixtures get thicker |
| `chart_island_winding`, `chart_side` | the reader, on the unrolled chart |
| `chart_region`'s orientation | deleted: the polygon is ordered by the face's sense and the carriers' agreement |
| `props`' signs | a flux reads no sign, and a hole is compared with its outer loop |
| `face_extent` | loses its band, and keeps its defect for an enclosure wholly below zero |
| `chart_region_area` | not a turn. Its own row: a shared area is proved by a stretch inside both faces that is longer than the band |

**The units, in order.**

1. **Structure first, in the ring lane.** A run that folds back is known by its edges, by keys, and not by a zero area or by an error's text. It waits on no answer, and is being built (`scalar/a-run-that-folds-back-is-known-by-its-edges`).
2. **The reader on a plane**, behind `loop_winding`'s two doors, which ring runs, `loop_holds_outer` and `merged_outline_ring` share.
3. **The other readers on a plane:** the section's one reading, `fate`, `contact`. The copies of the sum go. Then check 6's refusal.
4. **Charts:** the cylinder's and the cone's, then the spline face's.
5. **`chart_region`'s orientation goes.** It leans on check 6 having held the face's sense against its loops, so it follows 3 and 4, once every door of the census is shown to have run tier 3 on that body.
6. **`props`' signs and `face_extent`**, once the gate asks the embedding question (`work/embedgate/the-at-rest-gate-certifies-embedding.md`), or check 9 reads a contact off a plane. Until then nothing else refuses a sliver there, nor a hole whose band has no width.

**Found on the way:** the reader of a shell's role is asked, inside an operation, before any gate has searched the body for a near-meeting, and two faces at a gap that reads Zero send it to the sign of the volume. It may owe the condition that the loop's reader has here (read in the code, not run). `chart_region_area` and a sliver thinner than ε that ends the Boolean as a defect are the other two. Each gets a row.
