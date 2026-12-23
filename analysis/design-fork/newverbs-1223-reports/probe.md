**Yes: a thread can be cut today at the library door, for a short thread whose section is placed by hand.** Lofting an axial V section station by station works for the cut, the tapped hole and the raised ridge, at up to 3 turns. A 10-turn cut also built, but took over an hour. I found no wrong body. The limits are cost, a refusal at a rod's end that depends on the start angle (from 2 turns up), and the sweep door's rolling frame.

**Setup**
- Branch `newverbs/thread-probe`, pushed at fbcf956ce6. In `/root/.local/share/cad-work/threadprobe/cad/crates/pncad/examples/`: `thread_probe.rs`, `thread_probe_cases.txt` (the batched cases) and `thread_probe_outputs.txt` (every raw output).
- Shape: crest r 3 mm, pitch 1 mm, 60° flanks, depth 0.613 mm. The part is authored in metres, so an M6 is 0.006 across. ε is 1e-9 unless stated.
- "axial" = `loft_body` through hand-placed planes containing the axis. "sweep" = `sweep_body` along an interpolated helix. 16 stations a turn, V tool 0.2 mm proud, unless stated.
- Release build, debug assertions off. Wall times were taken at load 5 to 20 on 4 cores, so read them as rough, perhaps 2x high.
- "Built" means the boolean returned a body. "Re-finished" means `topo::finish` passed on it again.
- Reference volume: the exact screw integral of the axial section. "gap" = (kernel − reference) / the thread's own volume.

## 1. Cutting a rod

**Axial loft.** The tool builds and finishes in under 3 s up to 3 turns, and in about 10 s at 10.

| turns | tool's ends | subtract | re-finish | volume | gap |
|---|---|---|---|---|---|
| 1/4 | both inside | 4.5 s | 1.0 s | 0.6 s | +1.1e-3 (32 stations: +3.3e-5) |
| 1/4 | out past the top | 8.6 s | 3.4 s | 1.4 s | +1.1e-3 |
| 1/2 | inside | 17 s | 7 s | 5 s | +4.4e-4 |
| 1/2 | out | 16 s | 6 s | 5 s | +4.3e-4 |
| 1 | inside | 50 s | 20 s | 16 s | +7.8e-5 |
| 1 | out | 39 s | 10 s | 8 s | +2.5e-4 |
| 2 | inside | 151 s | yes | yes | −1.1e-4 |
| 2 | out (start angle 1.5 rad) | 140 s | yes | yes | −1.5e-4 |
| 3 | inside | 381 s | 209 s | 290 s | −1.7e-4 |
| 3 | out | 355 s | 199 s | 285 s | −2.1e-4 |
| 10 | out, **8 stations a turn** | **3854 s** | not done | not done | – |
| 10 | inside, 16 a turn | no answer in about 4,500 s, stopped | – | – | – |
| 10 | out, and out at both ends, 16 a turn | no answer in 1,200 s each | – | – | – |

- The subtract grows about as turns^1.8 from 1 to 3 turns.
- A trapezoid section (flat root) also builds: 1/4 turn (7.6 s) and 1 turn (44 s, gap +6.6e-5).

**Sweep.**

| case | result |
|---|---|
| 1/4, 1/2, 1, 3 turns, ends inside; 1/4 turn out | refuses, text (a) |
| 1 turn out | builds in 32 s, gap +2.1e-4. The rod's end cuts through the start cap in this pose |
| 1/4 turn inside, same shape at 2x, 100x and 1000x size | builds, in 5 to 11 s |
| 1 turn inside, 2x size | builds in 55 s (checks after that not reached) |
| 3 turns, out at both ends | refuses, text (b), at 2 of 2 start angles |

(a) `Escalated { decision: PierceCurvature, … predicate: "bool_pierce_sector_side_curved" }`, margins 5.4e-9 to 7.1e-9, band (1e-9, 1e-8): "whether an edge leaves a curved face steeply enough against its bend to read which side it goes is undecided: margin 5.7187513697788405e-9 lies inside the ambiguity band (1e-9, 1e-8)".
- It names no face pair. I infer the corner where the start cap's upper flank edge leaves the cylinder, because removing that corner lets it build.
- It is a matter of size: an M6-sized part refuses, and the same shape at 2x builds.

(b) `SplineCrossingUnsettled { …, why: Floor }`: "an edge of the first operand meets a face of the other, one of the two a spline (NURBS), where the Boolean cannot count its crossings: it comes too near the face for the Boolean to resolve whether or where it crosses …". For the axial tools it is always **a half-circle of the rod's end rim against a flank**.

**Refusal (b) is the main obstacle to a thread that runs out, and it depends on the start angle:**

| axial tool, 16 stations a turn | refused (b) | built | not refused before the time limit |
|---|---|---|---|
| 1 turn, out | 0 | 6 of 6 | – |
| 2 turns, out | 3 of 5 | 1 | 1 (110 s) |
| 3 turns, out | 6 of 9 | 1 | 2 (25 s) |
| 3 turns, out at both ends | 5 of 15 | 0 | 10 (25 or 60 s) |

- The last column is unknown, not a pass: some refusals came as late as 16 s.
- In one refused pose I worked out by hand that the flank crosses the rim once, about 20° from the nearest end of that edge, at the helix's 3° slope.
- Two refused poses rerun at ε 1e-12 and at 1000x size did not refuse, but were stopped at 60 s and 500 s without finishing.
- **No axial thread open at both ends has been carried to a finished body**, so an ordinary fully threaded rod is untested.

## 2. Tapped hole and raised ridge (axial, ends inside)

| | subtract / union | re-finish | gap |
|---|---|---|---|
| tap, 1/4 turn | 6 s | 1 s | −1.2e-3 |
| tap, 1 turn | 60 s | 26 s | −7.8e-5 |
| tap, 3 turns | 385 s | 286 s, ok | volume not reached |
| ridge, 1/4 turn | 12 s | 2 s | +1.2e-3 |
| ridge, 1 turn | 42 s | 14 s | +7.5e-5 |
| ridge, 3 turns | 661 s | 165 s, ok | volume not reached |

A 2-turn tap running out was tried at the three angles where the rod refused. None had refused when stopped at 100 s.

## 3. The crest (1/4 turn, axial)

- Tool proud by 0.2, 0.05, 0.01, 0.003 or 0.001 mm: builds, with the same volume each time.
- Proud by 0.0001 mm: `SplineCrossingUnsettled { why: Meter { row: "spline_composite_posed" } }`, "a crossing it located cannot be placed on the face, or inside the edge, to within the tolerance", tool edge against the rod's cylinder.
- Flush: refuses at once, always tool edge against the rod's cylinder.
  - 16 stations (1/4 and 1 turn): `CurvedPierceEscalated { decision: Crossing(OnEdge), … "spline_composite_past_the_band" }`, margins −2.9e-9 and −3.8e-9.
  - 32 stations, or the sweep: `CurvedPierceUnsupported`, "touches or crosses a curved face of the other operand away from that face's edges, and the Boolean cannot yet settle where or whether it passes through".
- Sunk by 0.001 mm: `CurvedSectorSideUnsupported`, margin 8.0e-11.

The interior-loop guard that PR 10012 is about never appeared in any case.

## 4. How far the walls stray (tool, 1 turn, worst distance in mm)

| stations a turn | axial, from the true helicoid | sweep, from its own exact rolling carry | sweep, from the true helicoid |
|---|---|---|---|
| 8 | 3.0e-2 | 3.1e-2 | 0.167 |
| 12 | 6.4e-3 | 6.6e-3 | 0.157 |
| 16 | 2.1e-3 | 2.1e-3 | 0.157 |
| 24 | 4.2e-4 | 4.3e-4 | 0.157 |
| 32 | 1.3e-4 | 1.4e-4 | 0.157 |
| 48 | 2.6e-5 | 2.4e-5 | 0.157 |
| 64 | 8.4e-6 | 7.3e-6 | 0.157 |

- Between stations both fall as about n⁻⁴. The axial figure does not grow with turns (checked at 1, 2, 3 and 10).
- The sweep's section turns against the axis by 360°·sin α = **19.07° a turn** (57° over 3 turns), with the spine at r 3 mm. That is the formula, and the walls match it to the middle column. The stray from a true thread is 0.26 mm by 2 turns and 0.31 mm by 3.

## 5. Volume, mesh and export

Largest case carried all the way through: **3 turns, ends inside**.
- Volume 129.921477 ± 9.0e-4 mm³ against 129.923408, in 290 s.
- Mesh at 0.01 mm: 0.22 s, 41,274 triangles, no unpaired edges.
- STEP: under 0.01 s, 297 kB.

For 1 turn, the mesh took 0.02 / 0.07 / 0.34 s at 0.1 / 0.01 / 0.001 mm (1,990 / 13,960 / 92,440 triangles), and STEP was 105 kB.

**Independent check**: six STEP files read into OpenCascade (cut 1/4 and 1 turn, inside and out; tap and ridge at 1 turn). All are valid single solids, with the kernel's face counts and volumes agreeing within the kernel's stated error.

## 6. Other tolerances (1/4 turn, ends inside)

| | 1e-6 | 1e-9 | 1e-12 |
|---|---|---|---|
| axial, proud | refuses (c), margin 5.8e-6 | builds, 4.5 s | builds, 15 s |
| sweep, proud | refuses (c), margin 2.2e-6 | refuses (a) | **builds**, 11 s |
| axial, flush | `CurvedPierceUnsupported` | `CurvedPierceEscalated` | `CurvedPierceEscalated`, −2.9e-12 |

(c) `Escalated { decision: Coincidence(SectorSide, Moot), … "enters_material" }`: "which side of a face of the other solid a corner's edge leaves on is undecided".

## Tracker rows (text search of `work/`; none filed)

| refusal or limit | row |
|---|---|
| (a) `PierceCurvature` | no open row found. Closed: `main-red-a-rim-arc-beside-a-bent-spline-wall-escalates-pierce-curvature` (GREEN) |
| (b) `Floor`, rim against a flank | no open row found. Closed, same refusal: `teapot-wall-3-at-1e-6-floors-the-meridian-against-a-spout-wall` and `main-red-klein-wall-3-refuses-spline-crossing-unsettled-floor-at-1e-12` (SPLICE) |
| flush crest | no open row for a spline wall lying on a cylinder. Near: `a-spline-body-against-its-copy-refuses-before-the-on-verdict` (SPLITDOOR), `curved-pierce-frontier-tells-one-story-for-several-decisions` (TOPO) |
| the sweep's roll | `a-square-wire-spring-whose-wire-keeps-a-face-to-its-axis-cannot-be-written` (CARVEREST) |
| cost against turns | no row found. Near: `the-lofted-cylinders-cut-booleans-take-minutes-each-at-eps-1e-12` (SECTARMS), `a-long-helical-wall-meshes-far-under-its-delta` (TESSLANE) |

`docs/KERNEL-VERBS.md`'s helix row no longer names a half-turn limit, though the issue says it does.

## Not done

- 10 turns: re-finish, volume, mesh and STEP; and any 10-turn answer at 16 stations a turn.
- A finished thread open at both ends; a tap or ridge running out, carried to a body.
- OpenCascade check above 1 turn.
- Where in the walk refusal (b) arises, and where the boolean's time goes.
- The sweep at 10 turns, or at 3 turns on a larger part; trapezoid sections past 1 turn.
