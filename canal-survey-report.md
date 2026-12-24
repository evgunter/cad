CANAL survey, final report. Base: main `ad6bf5f51a6`, from before PR 10289. I read the decided design in the coordinator's message and in main's `work/canal/log.md`, and ordered this for it.

Probes are on `canal/survey-probes` (pushed, `a08d71e34a0`, no PR): `/root/.local/share/cad-work/canal-survey/cad/crates/step-import/tests/canal_survey/{witness,proxy,consumers}.rs`. My runs are stopped. I changed nothing in `/home/user/cad` and used no memory notes.

## Headlines
- **An `Approx` beside cylinders along its own boundary rows works today.** Edges, pcurves, finish, mass properties, tessellation, STL and transform all serve.
- **What refuses on `Approx`:**
  - STEP export.
  - Every Boolean whose partner reaches the band.
  - Plane split.
  - The separate embedding ask on the smooth body.
  - The closed seam, unless the fit is much finer than ε.
- **It is slow.** At ε 1e-6 in release, one mass-properties reading takes 30 s at 525 control points and 189 s at 1734. The same band as a plain `Nurbs` takes 0.1–0.3 s. Most operations on the body pay that again.
- **Nothing certifies the tangency today.** The smooth trims were stated as `Chart` with the band's own row, and the edge is stored without a tangency claim.

## How far the stand-in reaches
- No real band can be built yet. I used a revolved body (coaxial cylinders, R 10 and 7 mm, 4 mm apart) with its cone face replaced by a closed quintic band.
- **`Nurbs` runs:** both rims are true space curves (2 mm wave), at ε 1e-9 and 1e-6.
- **`Approx` runs:** ε 1e-6 only, and wave 0, so the rims are near-circles stored as `Nurbs` curves. The description is the existing `Offset`. The fit is the kernel's own, but I put it on the slot through the test door `SurfaceSlot::forged_for_tests`, with a certificate from `certify_offset_over_at`.
- **Not covered:** an `Approx` with wavy rims, or one beside cylinders that really cross.

## 1. Witnesses (RUN)
| | tee | shaft |
|---|---|---|
| faces / edges / vertices | 5 / 9 / 6 | 4 / 9 / 6 |
| cylinder × cylinder edges | one loop of **3 open edges** (8v5, 10v1, 11v1) | one rim is **1 closed edge** (7v3), the other **3 open** (8v5, 11v1, 12v1) |
| f64 build at ε 1e-6 / 1e-9 / 1e-12, dev profile | finishes: 3.8 / 15.4 / 90 s | finishes: 8.9 / 32 / 193 s |
| control points on the longest edge, same ε order | 39 / 202 / 1118 | 60 / 322 / 1795 |

- **Storage:** every such edge is a degree-3 `Nurbs` carrier, `Intersection` with a `Witness` selector, and a `Projected` pcurve on both cylinders. The open ones are cut where the walls' chart seams (`Line`, `Chart(wrap)`) cross the loop.
- **Interval:** neither un-blended body builds at any of the three ε. `BooleanError::GermSectionUnbuilt{Cylinder, Cylinder, why: Carry(NoLane{scalar: "interval"})}`, in under 0.5 s.
- **Fillet:** tee at 1 mm (all 9 edges, or only the 3 seam edges) and shaft rims at 0.5 mm: `SpineUnsupported{meet: Edge(..), supports: ARM_ROSTER, miss: Kinds}`, from `curved_arm`.
- **Chamfer:** tee seam at 1 mm, and shaft at 0.5 mm (both rims, or the closed rim alone): `ChamferArmUnsupported{CHAMFER_SUPPORTS, miss: Kinds}`.
- **Refusal times:** 0.2 to 1 s at ε 1e-9 (dev), over 4 s on the shaft at 1e-12. The same refusals at all three ε.
- **Un-blended tee through the consumers (release, 1e-9):** all serve except plane split (`CurvedEdgeUnsupported{8v5}`) and STEP re-import (section 4).

## 2. Consumers
All RUN unless marked. "Both" means smooth and creased.

**Trims and seam**
| Consumer | `Approx` | `Nurbs` |
|---|---|---|
| Trim as `Chart` with the band's own row (`iso_row`) | serves, both, 2–60 ms | serves, both, 1–180 ms |
| Trim as `Intersection`/`Witness` | creased serves, 1.2–1.6 s | creased serves, 7–10 s (dev); smooth refuses `NotTransverse{CurvatureRadius, Zero}` |
| Trim as `TangentIntersection` | READ: same arm | `CertifyError::Unimplemented`: `resolve` admits analytic surfaces only, and `tangent_certificate_lane` has no spline arm |
| Trim as `OnPair` | READ: same | `Unimplemented`; only `plane_nurbs_pair` has an incidence lane |
| Trim as `Chart{image: None}` | READ: same | `Unimplemented` |
| Trim under a shared-row selector | READ: `Unimplemented`; both walls must be spline, or both analytic | same, READ |
| Pcurves (`Projected` on cylinder, `IsoLine` on band) | mint, both, under 10 ms | mint, both |
| Closed seam: `wrap_iso`, own period (`chart_u_period`) | certifies when the carrier is the fit's own column, run forward. My re-knotted reversed copy refused `NoGeneralLane{Approx, Nurbs, Unwritten}` (cause not traced) | serves in either direction |
| Closed seam: smoothness at finish | **needs a finer fit, see below** | serves if the net is tangent-continuous at the seam; C0 to rounding refuses `SliverDihedral` |

**The seam.** `SliverDihedral{edge: seam, predicate: geom_brep::WedgeRead::Wedge}` means the seam's wedge is in band. The fit is not made periodic, so its two ends meet with a small kink.
| Body, ε 1e-6 | Fit target | Seam |
|---|---|---|
| creased, 8 / 12 / 16 spans | ε/4 | refuses, margins 1.03 / 1.78 / 1.60e-6 |
| creased, 8 spans | ε/40 | refuses, 1.03e-6 |
| creased, 12 spans | ε/100 | finishes |
| smooth, 8 × 4 spans | ε/4 | finishes |

A fit within ε in position does not ensure a smooth seam.

**The finished body** (`Approx` at ε 1e-6: creased 525 control points, smooth 1734)
| Consumer | `Approx` creased | `Approx` smooth | `Nurbs`, both |
|---|---|---|---|
| Finish (slot certificate, tier 3) | 35 s | 206 s | 0.3–0.9 s |
| Mass properties | serves, 30 s | serves, 189 s | serves, 0.1–0.3 s; smooth area bound is wide (1.2 % at 1e-9) |
| Embedding, asked by itself | Embedded, 7 s | **`Refused(Budget{Pairs{65536}}, wall 3v1, band 4v1)`**, 125 s | Embedded, 1–2 s |
| Tessellation (1e-4, 1e-5), mesh check, STL | serves | serves | serves |
| STEP export | **`StepExportError::UnsupportedSurface{kind: "approx"}`** | same | serves |
| STEP re-import | EMPTY (no export) | EMPTY | `NotYetSupported`: an edge between its cylinder and its nurbs |
| Rigid move, then finish | serves, 39 s | EMPTY (stopped) | serves |
| Union with a far brick; cut across a wall only | serve, 30 s each | EMPTY | serve |
| Any cut that reaches the band (planes, cylinder) | **`CurvedPairUnsupported{site: OperandGate, Approx × Plane or Cylinder}`**, 1–2 ms | EMPTY | mixed, see below |
| Plane split across the band | `Reduce(CurvedBooleanUnsupported{Approx})` | EMPTY | same, `Nurbs` |
| 1 mm fillet or chamfer on a cap rim beside the band | serve, 31 s | EMPTY | serve |
| Second blend on the band's own long edge | `SpineUnsupported` / `ChamferArmUnsupported`, `Kinds` | EMPTY | creased the same; smooth refuses `WedgeUnsettled{InBand(Span)}` |

- **Embedding budget:** the smooth `Nurbs` band is Embedded at the same ε, though it is a different, sparser net. I did not separate net density from the fit's slope error at the tangent rim.
- **Finish did not refuse** on the body whose separate embedding ask did.
- **Cuts through the `Nurbs` band:**
  - A brick along the axis serves (5 s release), and so does a 3 mm cross hole (18 s).
  - A plane at 0.8 of mid-height refuses `GermSectionUnbuilt{Carry(PadsMeet)}`.
  - A plane at mid-height refuses `Escalated{Crossing(OnEdge)}`. It touches my wave's crest, so that one is my pose.
  - A 0.7 mm hole centred on that crest refuses `SplineCrossingUnsettled`, probably also the pose.
- **Naming (READ):** `BlendNaming` rows are entity keys and `editor-core/src/names/emit_blend.rs` reads no geometry, so an already-carved band needs nothing new. `readback.rs` answers `NoCanonicalFrame` for both spline kinds.
- **Tier 3 on a spline-adjacent trim (READ):** check 4's demand for an intrinsic description is off beside a spline, so the edge stays `Unmarked`.

**Cost of the existing offset fit** (`approx_offset_surface_at`, not your new certifier): 8–31 s in release at ε 1e-6. At ε 1e-9 in dev, targeting ε/4, the creased band refused `WallReached{SampleCap{2304}}` after 242 s, best 1.96e-9.

**Empty cells:** every `Approx` body at ε 1e-9 and 1e-12; every proxy at Interval; the smooth `Approx` cells marked above; the contact census as its own reading.

## 3. Where the closed-rim carve assumes an analytic band (READ)
**battery.rs**
- `curved_arm`: only `Circle` and `Line` carriers, everything else is `ARM_ROSTER`.
- `coaxial_arm`, `ruling_arm`, `frustum_arm`, `classify_arm`: the pair table.
- `support_coaxiality`: supports share one axis or ruling.
- `room_at`, with `offset_room`: ball room from the two meridian or ruling traces.
- `spine_regularity`, with `arms::regular_spine`: spine is straight or a circle.
- `band_g1`, `feet_apart`: a section exists only for ball bands or chamfer links.

**arms.rs**
- `BandRecord`, `RegularBand`: cylinder, torus, strip, frustum.
- `Spine`: straight or circle. `TrimShape`: line or circle.

**surgery.rs**
- `resolve_rim`: every link must be `is_coaxial`.
- `resolve_seam_split_rim`: one support pair, mates are half-bands of a wall. The nearest shape to the tee's 3 edges.
- `resolve_annulus`, `wall_seam`, `is_lone_rim`: one closed edge, mate a revolution wall with a twice-walked seam.
- `rim_trim_circles`, `rim_carrier`, `scaled`: trims are the rim's own circle rescaled, same axis and parameter window.
- `trim_spec`, `mef_trim`, `lone_host_trim`: `arc_of_circle` between feet.
- `rim_phase`, `rim_phase_annulus`: feet at the rim's azimuths; one surface stated by the first link.
- `seamed_band`: seam placed by turning a torus or cone frame; slit is a circle arc or line.
- `StripLevel::of`, `arc_pieces`, `Clippable`, under `support_boundary_clearance` and `ring_clearance_pass`: strip read as a radius or a height, windowed by angle.
- `attach_contact`, `trim_contact`: `ContactCarrier` holds circles, lines and chords.

**reach.rs**
- `circular_reach`: needs `surface.axis_line()`; bounds live in one meridian sheet.
- `canonical_axis`, `sheet_of`, `sheet_box`, `sheet_fn`, `sheet_clip`, `metered`: the same sheet.
- `band_reach`: picks `circular_reach` or `straight_reach`, nothing else.

**junction.rs**
- `shape`: links are plane–plane or coaxial, with a plane host.
- `mixed_trims`, `read`, `band_chart`: circle or line trims, a `BallSection` or a generator.

**open/, admit.rs, naming.rs**
- `open_trimline` (in surgery.rs): a line. `admit::open_link`: plane–plane, ruled, or coaxial between junctions.
- `open/ruled.rs` `band_face`, `open/end_face.rs`, `open/contact.rs` (`cylinder_axis`, `turn_on`): analytic sections.
- naming.rs: `second_support_is_host` prefers a plane. Neither support is one here, so the host is the first link's own slot.

## 4. Defects off the question (not filed)
- **The un-blended tee does not re-import its own STEP file:** `Interpretation{Ambiguous{EdgeOnDescription, gap 9.99999e-9, k 10, eps 1e-9}}`. The gap sits at the top of the band, the symptom in `work/importgate/an-edge-refusal-reports-a-distance-that-follows-the-band.md`. That row's witness is a third-party file, so this native one may be worth adding.
- **Mass-properties cost on an `Approx` face.** I found no row for it. `tier3-approx-regrid-per-face-cost` is about re-deriving the certificate. I did not profile it.
- **Already filed:**
  - `export/approx-face-has-no-step-printer`
  - `parting/the-plane-split-reads-no-crossing-of-a-spline-edge`
  - `importgate/an-imported-edge-on-a-pair-the-c5-table-does-not-build-refuses`
  - `pcert/analytic-by-spline-edges-refuse-as-unimplemented-at-resolve`
  - `sectarms/a-curved-partner-beside-a-spline-certifies-as-a-witness-intersection-alone`
- **Near matches:** `sect/the-recording-scalar-has-no-ssi-lane` covers the Probe scalar, not Interval. `embedgate/a-shelled-twisted-lofts-cavity-spends-the-pair-budget-…` is a similar budget stop.

## 5. Independent work items
| # | Item | Needs |
|---|---|---|
| A | The new `Approx` description, its certificate, and the slot, map, transform and copy-out arms | – |
| B | Closed fits whose seam is tangent-continuous by construction. Can start on `Offset` | – |
| C | Trim edges: the band's boundary row beside a cylinder, contact class read from the description, plus tier 3 and wedge readings. The row incidence serves today; the tangency claim is new | A's type |
| D | Mass-properties cost on an `Approx` face. Profile first; today's `Offset` bodies reproduce it | – |
| E | Embedding of an `Approx` tangent to a cylinder along a closed rim (pair budget). Reproduces today | – (C may help) |
| F | STEP export of `Approx`, then re-import of a cylinder × spline edge. Two units; the import half reproduces today with `Nurbs` | – (the new description needs A) |
| G | Booleans and split on an `Approx` face: the operand gate first, then the germ and crossing refusals seen on `Nurbs` | – |
| H | Battery: an arm for a general spine, with room, regularity and setback from the definition | A's type |
| I | Reach and strip clearance without an axis or meridian sheet | H's record |
| J | Carve: trims, feet, slit and descriptions from fit rows, for one closed edge (shaft) and for three edges cut by wall seams (tee) | A, B, C, H |
| K | Second blend on the band's own long edge | J |
| L | Interval: marching the un-blended cylinder pair. Blocks both witnesses there whatever the band is | – |

B, D, E, F's import half, G and L can start now on bodies that exist today. A, then H and C, then I and J is the critical path to the two witnesses.

