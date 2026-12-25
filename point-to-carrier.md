# Point against a SURFACE carrier: what is true on main (2026-12-25)

**Basis.** I read local `/home/user/cad` (origin/main bfbf289ab). A fresh clone at a7ac763db has no diff in `crates/` or `docs/`. I only read code: no cargo, no edits, nothing measured. Differences in ε come from the formulas unless I say measured. `geom-brep` means `crates/geom-brep/src`, and so on. Claims are `sure` unless marked.

**Four things that change the cut**
- **PR 10706 (SECTARMS, `sectarms/a-fitted-edge-lies-on-its-glued-face`, open) already removes most of the double decision.** `Held` gains `settled`/`is_settled`, and `contain` skips the `CurvedCarrier` decision for a settled point on an analytic curved face, asking only "definitely off?". It edits `held.rs`, `contain.rs` and `reduce.rs`.
- **The distance reading the row asks for mostly exists**, in the wrong crate and partial: `curve_face/carrier_distance.rs::distance` in geom-brep, over `geom`'s `Meridian::signed`.
- **SELECT's open P2 H `work/select/sites-decide-the-linearized-implicit-residual-against-the-band-as-a-distance.md` covers the same deciders** as this row's exact-against-linearized half. Give that half one owner.
- Predicate strings are now enums. `bool_curved_contain_carrier` is `ContainRead::CurvedCarrier`, and only `contain.rs` decides under it, always on the exact form.

Notation: `d` is the true signed distance; LIN = `(q²−r²)/2r = d + d²/2r`; EXACT = `q − r`; Pl/Cy/Co/Sp/To/Sd/Nu/Ap = plane, cylinder, cone, sphere, ring torus, spindle, Nurbs, Approx.

## 1. Sites today

### Shared readings
| Site | Kinds; the others | Form, sign | Decides / read by |
|---|---|---|---|
| `implicit_residual`, geom-brep `implicit.rs` | all 8 matched; Nu/Ap **poison** | Pl, Co exact; Cy/Sp/To/Sd **LIN** (Sd as the whole circle); signed | decides nothing; readers below |
| `cone_elevation`, same file | Co, `Option<Nappe>` | exact, signed | one home for most cone readers |
| `carrier_distance::distance`, geom-brep `curve_face/` | Pl Sp Cy To; Co/Sd/Nu/Ap untyped `None` | EXACT raw, signed, with foot and normal | `EndRunRead::*`; topo `carrier_touch::off_face`, `clearance/part_distance.rs` (which adds the cone by `geom::cover::cone_lines`), `pose.rs`, `cross.rs` |
| `carrier_distance::foot`, same file | adds Co; `None` for Sd/Nu/Ap | cone by residual × gradient | end rule |
| `Meridian::signed`, geom `cover/carrier.rs` | Cy Co To Sd; `Meridian::of` is `None` for Pl/Sp/Nu/Ap | EXACT raw, signed, in (ρ, h) | covers, `carrier_distance` |
| `sheet_distance`, geom `surfaces.rs` | Sd's sheet only | EXACT, **unsigned** | sole production caller `contain.rs` |
| `axis_foot`, `cone_foot`, `tube_stand`, geom-core `real.rs` | Cy, Co, To as scalar primitives | error-free or `radius_gap` | `props/curved.rs`, `props/cone_shape.rs` |

### Deciders on `implicit_residual` (LIN on Cy/Sp/To/Sd)
All use `Margin::of(residual)` unless noted.
| Function | Predicate |
|---|---|
| topo `boolean/reduce.rs`: curved-face arm `side`; covered arm; `spline_wall_event`; `read_lying_in` | `VertexFaceRead::Curved` / `Covered`; spline faces leave earlier by their own door |
| topo `boolean/vtxfac.rs::held_reads` | `VertexGlueRead::HeldOnCurved`; refuses Nu/Ap by kind first |
| topo `boolean/slit.rs::off_by_a_point` | `SlitRead::RiderOnCurved`, on \|residual\| less a noise term |
| topo `boolean/contact_verify.rs::tangent_pass` | on-surface at the touch point |
| topo `boolean/mod.rs::read_cover_side` | `BooleanSiteRead::CoverSide`: a side, not on-carrier |
| topo `one_record.rs` | `OneRecordRead::CellOnRecord` |
| topo `held.rs::check` | `HeldRead::OnCarrier`; debug assertion only |
| topo `attach.rs` | `AttachRead::RechartBoundary`; plane, so exact |
| topo `offset_derive.rs` corner step | `CornerOnSurface`, on `\|f\|/\|∇f\|` = `d(q+R)/2q` on a sphere: LIN's sliver mirrored |
| geom-brep `certify.rs` | `CertifyRead::OnSurface1/2` and the witness |
| geom-brep `variety.rs::read_piece`; `curve_face/composite/walk.rs`; `curve_face/end_root.rs` | the piece; the per-knot side; `EndRootRead::WindowClear` |
| step-import `recognize.rs::refuted_at_samples` | `Reading::RecognizedResidual`, file band, refutes only |

### Sites with their own spelling
| Site | Kinds; the others | Form | Decides / callers |
|---|---|---|---|
| topo `contain.rs::curved_interior_placement` | all 8; Pl gives `Trim(None)` (its plane is decided by `off_its_plane`); Nu/Ap by `spline_region`; Sd by `sheet_distance` | **EXACT** raw | `ContainRead::CurvedCarrier`; skipped when `cut` is given. Every `placement_on_carrier` / `placement_unheld` / `curved_face_placement` caller |
| topo `solid_contain.rs::face_holds` | Pl, Co exact; To exact (`torus_elevation`); **Cy LIN** (`wall_elevation`); **Sp LIN, inline twice**; Nu/Ap by region; Sd refused typed (`KindUnsupported`, in `face_geo`) | mixed | `SolidPointRead::OnPlane` (also used for walls), `OnSphere` |
| same file, `clear_of_carrier` | Cy | LIN, `abs` | the ray rows' `clearance()` |
| topo `offset_axial.rs::surface_residual` | Pl Cy Sp Co To; Sd poison; **`_ => T::zero()` still there** for Nu/Ap | EXACT raw | `OffsetAxialRead::EdgeOnSurface`, one caller |
| topo `boolean/carrier_pair.rs::torus_distance` | To; else `unreachable!` | EXACT, `abs` | `CarrierWitnessRead::Torus` |
| topo `face_normal.rs::face_outward_normal_at` | Cy/Sp/To by levered `\|∇F\|−1` (= `d` on Cy/Sp); Co by `cone_elevation` on the face's nappe; Sd/Nu/Ap typed `UnreadKind` | EXACT in effect | `FaceNormalRead::OnChart` / `OnCone` |
| geom-brep `pcurve_cache.rs::chart_distance` | Pl Cy Sp Co To Sd; Nu/Ap **`unreachable!`** | EXACT, `abs`; Cy/Sp by `radius_gap`; To/Sd raw | `incidence_at` (one-sided), `plane_net_reach` |
| geom-brep `props/curved.rs` (`CylinderRecord::foot`, `RuledChart`/`RoundChart::distance`) | Cy Co Sp To; Pl/splines have no such chart | EXACT, `abs`; `axis_foot` / `radius_gap` / raw | `FaceRead::CarrierOnSurface`, max of nine samples |
| geom-brep `curve_face/pose.rs::culled` | Sp Cy Co To Sd; `_ => None` | EXACT raw | `EdgeFacePose::Clearance`, a one-sided cull |
| sweep `blend/reach.rs::surface_distance` | Pl Cy Sp Co To; `None` for Sd/Nu/Ap; one arm of `Bound::at` turns `None` into `T::zero()` (unreachable today, `likely`) | EXACT raw | blend reach bounds |
| topo `injective.rs`, `Implicit` / `Psi::value` | Pl Cy Sp Co To | EXACT raw, **Interval only** | separator signs; GERM's open P3 row |
| topo `boolean/link.rs::Round::offset` | Sp Cy; typed `AtTheAxis` | EXACT raw, signed by convexity | link clearance |
| step-import `entities.rs`, sphere vertex | Sp | EXACT raw | `Reading::VertexLoopOnSphere`, file band |

`geom::plane_offset` is the plane's one home for about 30 files. `chart_distance`, `surface_distance`, `carrier_distance::distance` and `injective` still spell the plane by hand.

## 2. The row's items
**"What" list**
- `implicit_residual` poison, `chart_distance` `unreachable!`, `surface_distance`, `surface_residual` `_ => 0`, `torus_elevation`: all still true.
- `carrier_eq::distance_to`: gone with its file. What remains is `carrier_pair::torus_distance`.
- `carrier_touch`'s own distance: done. It reads `carrier_distance::distance`.
- "`contain` exact, `solid_contain` linearized": true for Cy and Sp only. Cone, torus and plane agree.
- "under the same predicate name": no longer true. The names now differ, and the double decision stands (section 3).

**"Owed"**
- Poison never read without refusing on kind: still owed as a type. `vtxfac`, `held` and `reduce` do route splines out first. I did not prove it for every `certify` or `one_record` caller (`unsure`).
- One form per predicate: `CurvedCarrier` is one form. The fact is still decided in two forms.
- The reading lives in `geom`: not done (section 4).

**Merged from `analytic-exact-elevations…`:** the `contain` cylinder and sphere tests are still inline. `props/curved.rs` has moved to `axis_foot`/`radius_gap`. `validate.rs`'s `radial` is a circle gap (`locus_gap`), not a surface reading. The bit-order warning still holds.

**Box on a radius (BOXFINISH):** still raw are `contain`, `offset_axial`, `rim_wedge`, `validate::locus_gap`, `Round::offset`, `junction_end_held`, `pose.rs::line_wall_read` and the torus everywhere except `tube_stand`.

**Curves residue**
- `circle_miss`, `point_on_circle`: gone.
- Census line lane: done. `on_edge_interior_reading` reads `CarrierSpan::contact`.
- Census curved `feet`/`polish_foot`/`near_pieces`: gone from census. `curve_pair/walk.rs` has seeds only, each read at `Curve3::foot`.
- `SpiricArc::contact`: **still stands, in a new form.** `SpiricRows` is gone. `PiecedArc::contact` in topo `pieced_arc.rs` serves spiric and spline edges with its own ball walk and rows, not `Curve3::on_carrier`.
- `param_near`: the class stands, but the row's lines are all stale and the list has grown. Files now: `reduce`, `ring_path`, `chord_join`, `offset_axial`, `shell`, `replace_face`, `offset_derive`, `census`, `fate`, `sectors`, `overlap`, `spline_known`, sweep `blend/surgery`, editor-core `emit_topo`, step-import `build`, geom-brep `edge_wedge`, `spiric_plane`, `on_surface`. Seeds only: `walk.rs`, `part_distance.rs`. `end_face.rs` and `edge_join.rs` no longer appear. I did not check whether each site's point is on its carrier.
- Not in the row: four more hand-spelled point-to-circle gaps, `reduce::junction_end_held`, `rim_wedge::on_rim`, `validate::locus_gap`, `end_root::is_the_circle`.

## 3. Which can really disagree
**A. EXACT against LIN** (Cy, Sp, To; r is the tube's for a torus; Sd as well). LIN reads high outside and low inside.
- Zero edge: sliver width `ε²/2r`, that is `ε/2r` in units of ε. At ε=1e-6: 5e-5 ε at r=1 cm, 0.5% ε at r=0.1 mm or r=100ε.
- Escalate edge: `K²ε/2r` in units of ε. With K=10 at r=100ε, 0.5ε.
- The only measured case is in SELECT's row: 0.998ε outside a 100ε sphere read 1.003ε and escalated.
- Pl and Co cannot differ this way.

Where one point meets both forms:
1. **`reduce` and `vtxfac`, then the placement.** A vertex just *inside* a small wall, ball or tube:
   - near ε, the residual reads Zero, then `CurvedCarrier` reads in band and **escalates**;
   - near Kε, the residual reads in band, then `CurvedCarrier` reads definitely off. In `reduce` that is `OffCarrier`, no verdict, and the caller's frontier refusal; in `vtxfac` it is `Ok(None)`, "not held", **silently** (`likely`: read from the match arms, no fixture built).
   - PR 10706 closes the first case. It keeps in-band points deciding exactly, so the second stays.
2. **Point-in-solid against point-in-face** on cylinder and sphere faces. The same point can be on in one and in band in the other.
3. **Edge certificate (LIN) against pcurve incidence, props and `EdgeOnSurface` (EXACT)** for one edge sample (`likely`; the comparisons differ in more than form).
4. **`offset_derive`'s corner step against LIN**: opposite slivers, about `ε/r` apart in units of ε.

**B. Spindle: sheet or whole circle.** `contain` reads the sheet. `implicit_residual`, `chart_distance`, `Meridian` and `culled` read the whole circle. A point on the other sheet's arc is *on* for the second group and off by up to a feature size for the first. This is **not band-sized**. `chart_distance` documents its side as a lower bound.

**C. Cone: nappe.** `implicit_residual`, `contain` and `chart_distance` read the double cone. `face_normal`, `place_crossing` and `Psi` read one nappe. A point on the other nappe differs by a feature size. `contain` settles the nappe later, in the region (`likely`).

**D. Raw against `radius_gap` or posed.** Same real; at f64 they differ by roundings only. Over Interval or Sym on a box radius, raw is not the zero form: an identity can read in band. A box question, not a point one.

**E. Missing kinds.** `surface_residual`'s zero reads "on" for a spline. No route to it found (`likely` unreachable).

**Only look parallel:** `ssi/*`, `pair_section/*`, `conic_quadric`, `circle_torus`, `ellipse_torus`, `conic_distance` (solver evaluators); `reach_reading` and `replace_face`'s slide estimate (levers); `section_bounds`, `enclose`, `patch_distance_sup`, `part_distance` floors, `Psi` (boxes; `Psi` is still a second home); `within_band`'s measured miss (a lower bound, deliberately); `sphere_loop`'s `√(‖w‖²+r_c²)−R` (a circle on a sphere); `conic_oracle`, mesh `cert.rs`, `bound_side.rs`, `node.rs::onto` (tests).

## 4. What `geom` has
No surface counterpart of `Curve3::on_carrier` exists. The pieces are:
- `Surface::foot` (`chart_point.rs`): an `Option`, `None` at singular loci and for Sd/Nu/Ap;
- `Surface::chart_point`, with the typed `NoClosedInverse`;
- `Meridian::signed`, `cone_lines`, `sheet_distance`, `plane_offset`, and the spline projection functions.

Missing:
- one signed distance over all kinds with a typed refusal;
- an on-carrier decision returning its margin, like `OnCarrier`;
- plane and sphere in the same match;
- a cone nappe parameter and a signed spindle sheet;
- a spline arm (today `spline_region`, in `topo`);
- a sign-free spelling.

`crates/geom/README.md` does not exist, so the clause has no page to land on.

## 5. Units
Effort letters are my judgement.

| Unit | Files | Effort | Depends on |
|---|---|---|---|
| **U1** The reading in `geom`: distance, foot, typed refusal, on-carrier decision. `carrier_distance::{distance, foot}` and `cone_elevation` move onto it | geom `chart_point.rs` or a new file, `cover/carrier.rs`, `surfaces.rs`; geom-brep `carrier_distance.rs`, `implicit.rs` | H | Q1–Q5; land around 10890 |
| **U2** Exact-form movers in topo, no verdict meant to move: `contain`, `torus_elevation`, `torus_distance`, `surface_residual` (closes SHELL's P3 E row) | `contain.rs`, `solid_contain.rs`, `carrier_pair.rs`, `offset_axial.rs` | M | U1; 10706, 10902 |
| **U3** `solid_contain`'s Cy and Sp from LIN to the reading; verdicts move in the sliver | `solid_contain.rs` | M | U1; 10657, 10525, 10504 |
| **U4a** The boolean deciders on LIN and the second decision | `reduce.rs`, `vtxfac.rs`, `slit.rs`, `contact_verify.rs`, `held.rs`, `one_record.rs` | H | U1, 10706, Q6 |
| **U4b** The other LIN deciders | `certify.rs`, `variety.rs`, `end_root.rs`, `composite/walk.rs`, `offset_derive.rs`, `recognize.rs` | H | U1; SELECT's row |
| **U5** `chart_distance`, `culled`, `surface_distance`, props' two `distance`s | geom-brep `pcurve_cache.rs`, `pose.rs`, `props/curved.rs`; sweep `blend/reach.rs` | M | U1; NEARPOINT for props |
| **U6** `Psi` onto the reading (GERM's row) | `injective.rs` | M | U1; EMBEDGATE's branches |
| **U7** The four point-to-circle copies onto `Curve3::clearance` / `on_carrier` | `reduce.rs`, `rim_wedge.rs`, `validate.rs`, `end_root.rs` | M | **none; dispatchable now** |
| **U8** `param_near` sites: is each point on its carrier | list in section 2 | M | **none; dispatchable now** |
| **U9** `PiecedArc::contact` against `Curve3::on_carrier` | `pieced_arc.rs` | M | none; check first that it is one question |

Open design questions:
- **Q1** (U1): Which spelling: raw, `radius_gap`, or posed `axis_foot`? It meets BOXFINISH's `no-one-spelling-of-the-radius-gap-is-tight-at-every-scalar` (design: true) and its torus row. NEARPOINT's row prices the exact axis foot at about 2 µs at f64.
- **Q2** (U1): Is a spindle's distance to its sheet or its whole circle, and is it signed?
- **Q3** (U1): Is the cone's nappe part of the question?
- **Q4** (U1): Does a spline refuse, or read its foot?
- **Q5** (U1): What does a new kind owe? PR 10328's spheroid has a residual that is only a bound on the distance (between δ/3 and δ outside), so "signed distance" may not be total.
- **Q6** (U4a): Does a held in-band point decide again, and on which form? Does `implicit_residual` stay as a solver evaluator, poison included?

## 6. Open branches on the same lines
I matched the file lists and patches of 146 open PRs against the function and file names above. I did not read most of the diffs. No local remote-tracking refs exist beyond main and two session branches.

| PR | Branch | Ground |
|---|---|---|
| **10706** | sectarms/a-fitted-edge… | `held.rs`, `contain.rs`, `reduce.rs`: does part of U4a |
| **10902** | sect/clear-loops-skipped | rewrites `contain.rs`'s arms, drops `cut`; conflicts with 10706's `Asked` (`likely`) |
| **10890** | coneslope/slope | every cone arm; CONESLOPE's log warns that `Surface::Cone`'s field and type are renamed |
| **10460, 10812, 10910** | lathe/elliptic-cylinder, oblique-arcs, split-elliptic-wall | a new kind in `implicit`, `carrier_distance`, `chart_distance`, `contain`, `solid_contain`, `surface_residual`, `face_normal` |
| **10328** | ovoid/spheroid-kind | a new kind in the same matches (Q5) |
| 10851, 10816, 10741 | splice/gap-end-lever, splice/joined-run-boundary, lever/corner-side-2 | `carrier_distance.rs` (10741: +253−91) |
| 7948 | oneround/ev-definite-sign | `carrier_distance.rs`, `carrier_pair.rs::torus_distance`, `contain.rs` |
| 10657, 10525, 10504, 10891 | perf, attempts | `solid_contain.rs`; 10657 touches `face_holds` |
| 10424, 10369 | canal/carve, canal/coaxial-arms | sweep `reach.rs::surface_distance`; 10424 is very large |
| 10488 | canal/reach | `implicit.rs` (+10−64) |
| 10609, 10600, 10468 | embedgate | `injective.rs`, `Implicit::` |
| 10193 | nearpoint/sphere-shape-maom62 | `axis_foot` / `radius_gap` in geom-core |
| 10930, 10971 | shell/tangent-rim, boxfinish/a-half-ball-on-a-rod… | new `implicit_residual` readers |

The program logs for BOXFINISH, GERM, SELECT, SHELL, CONESLOPE, LATHE, OVOID, SECT and SECTARMS were read at their tails only. SELECT is `ready`, the other eight `active`.

## What the sweep could not match
- a distance returned by one function and compared under a name without "radius" or "distance";
- a plane dot written by hand (that grep came back empty, which I do not trust);
- spellings built inside macros;
- the roughly 5,600 `Surface::` lines, which I did not read one by one;
- history: the checkout is shallow, so I could not date when `carrier_eq::distance_to` went.

## Correction (HONEONE orchestrator, 2026-12-25)

Section 3B is wrong for the spindle. With the major radius signed, `implicit_residual` vanishes on the stored sheet only, so a point on the other sheet reads as off and not as on. What is true is that past an apex the form under-reads the distance. Both designers of the sheet fork found this, by algebra.
