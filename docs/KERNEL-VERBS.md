# Missing kernel operations — the modeling-verb register

**Status: reference register (Ev's ask, 2026-08-09).** The
modeling operations the kernel does NOT yet have, each with its
prerequisites as the ratified records state them. These are
feature-breadth work, and none of it is scheduled by this register;
this register is their home so they stop living in scattered walk
rows and banked notes. DESIGN.md's Band 3 "feature breadth"
paragraph names the GUI-era shape of several; this register is the
kernel-side view with dependencies. Rows move to a milestone plan
when scheduled; the register never schedules anything itself.

**Present today, for contrast**: extrude, revolve (partial/full),
loft, sweep (straight + curved single-arc path), booleans (planar
complete; curved per wired germ classes plane×cyl / plane×sphere /
plane×cone (the ellipse and the circle) —
the C5 SECTION table has two more closed-form classes — sphere×sphere
since VERBS-SPHSPH and the DECLARED-coaxial cylinder×sphere since
VERBS-CYLSPH — but no join arm consumes either; the axis-shaped
declaration channel the second was to sit behind is retired (DESIGN
`[coincidence]`: coaxiality is one `Axis` read twice, or a margin
decided Zero)),
split, constant-radius edge fillets (**nine analytic support-pair
arms**: plane–plane, plane–sphere and the coaxial-revolution seven —
sphere–cone, cone–plane(⊥), cone–cone, cylinder–cone,
cylinder–sphere, cylinder–plane(⊥), sphere–sphere; the two ruled arms
carve between transverse caps (FILLET-H7); closed rims covered since
VERBS-ARMS-1 — the N-link ladder rim and the ANNULUS rim of a full
solid of revolution, the latter for annular profiles and for the
AS-REVOLVED pole-touching ones, whose walls are one face each, and for
a seam-split rim's several arcs since its multi-link band; **convex rims only** among closed chains, while open
plane–plane chains carve on EITHER material side since S-BLEND
BLEND-4 — the concave rolling ball, its corner octant included; a
pole-touching body that has been
boolean-REPAIRED loses the closed-rim door again — see the row below)
+ in-place composition surgery,
**symmetric-setback edge chamfers** (`chamfer_edges`, **plane–plane
supports in open chains of either convexity ending at trivalent
corners, all three edges requested or the chain's edge alone cut off
at a plane end face, and whole rims where a cylinder meets a plane
square to its axis** — see the row below),
merge_coplanar_faces, rigid transform, **shell / hollow** (sealed and
opened, `topo::shell` / `topo::shell_open` — with the reach bound its
own demo measured, in "Scope limits" below: every solid is offset
simultaneously — an all-planar one through `offset_planes_together`,
an axial one through `offset_charts_together`, anything else through
`offset_surfaces_together`), **offset of a surface** (analytic exactly, NURBS
through the certified intensional route — no body-level offset verb
for a body with any curved face, per row 36),
**patterns** (linear / circular / explicit, part-level), **datum
planes / axes / points**, **declared REST joins**,
tessellation/STL/STEP export, STEP import (adoption incl. recognition
+ tier gate).

| verb | what | prerequisites / blockers (as ratified) | notes |
|---|---|---|---|
| **shell / hollow** | offset the boundary inward, remove faces, thicken | Q8: offset surfaces — analytic kinds are CLOSED under offset (a D3 payoff); a NURBS offset is NOT a NURBS → needs the approximating-surface machinery (intensional spec `Offset(S,d)` + fit + certified residual ≤ ε, "exactly mirroring fitted intersection curves"). Also wants open-shell/face-removal vocabulary (D1's manifold-first boundary) | **SHIPPED at #1048** (`topo::shell` / `topo::shell_open`), and its designated demo has now MEASURED its reach — the two teapot rows in "Scope limits" below are that measurement: the sealed arm survived exactly the plane-normal-to-cylinder junction and refused every oblique one until #1081 made the offsets simultaneous (PR-2a for planar corners, PR-2b for a body of revolution's, in its meridian half-plane), and the OPENED arm was wrong on every solid of revolution until #1082 was repaired. **The Utah teapot was this verb's designated demo** (Ev, 2026-08-09) — a vessel is a shelled revolve; the demo has landed (`demos/tour/src/teapot.rs`) and ships an OPENED pot whose belly is the ARC a potter would draw — both halves of #1081 have landed, and the pot's shoulders are turned. **Second consumer, and the first to PAY for the absence in full: the Klein bottle** (`demos/tour/src/klein.rs`, 2026-08-16). A thin 3-manifold whose midsurface is the immersed Klein bottle is nothing but shell, so every wall is authored as its own two offsets by hand — each radius spelled twice as `r ± t/2`, each blend radius twice as `R ∓ t/2` with the sign depending on which side the centre of curvature is on, and the offsets swapping sides wherever the surface turns back on itself. It builds and it is exact; it is the whole row, paid once per wall. **The debt's blockers are now measured per body, and none of them is the C5 plane×torus arm any more** (that arm is implemented — `plane_torus_section`): the two ELBOWS are partial revolves of a disc, and their `shell_open` refuses at the PARTIAL-REVOLVE RIM — the offset meridian cap stops containing the axis; RIMCAP PR-1 (#1674) solves that corner with the carried-datum arm, and the rim EDGE's carrier is now minted as the exact `Curve3::Spiric` it is (the offset-axial door's one kind-changing mint, `offset_axial.rs:mint_carrier`), so the rim is no longer the wall; its EQUATOR SEAMS — a disc's two profile vertices revolved into revolved-point-declared chart seams — re-author onto the corners the moved caps turn about the axis, and each rim's window is read forward of its start; the SEALED elbow hollows, as do the sectioned torus vessel and the elbow opened at ONE cap (whose other cavity cap keeps its spiric rims), each measured at check 7 by the spiric quadrature lane — a spiric-bounded cap's area and wall's flux are elliptic integrals, enclosed by certified quadrature (`geom_brep::props::spiric`; `crates/sweep/tests/spiric_rim.rs`, `torax_axial`, `verbs_shell`); the elbow opened at BOTH caps SHELLS, matching the hand-built annular elbow's topology and volume — the axial gate admits a plane parallel to the axis at any stand-off, so the rim lift takes the same door the cavity did and mints the lifted rims as the plane×torus section's meridian circles (`verbs_shell`); the BULB waits on `cylinder × torus` and `cone × torus`, both blocked on the torus's exact meters conversion. A FULL revolve with a torus wall does hollow (the axial door reads the torus meridian as the circle it is — `torax_axial`'s barrel and belly). **A full torus shells** — solid and hollow alike — since the axial door takes a one-surface seam corner as a point of that surface (`crates/sweep/tests/shell7_seam_corner.rs`, `verbs_shell`). **A hollow operand thickens every boundary** (issue 1056's ruling): the outer shell erodes inward and each void dilates outward by `t`, and the result is one thin solid per operand shell — `k + 1` solids for `k` voids — with the opened arm accepting a designation on a void face as readily as on the outer shell (`crates/sweep/tests/verbs_shell.rs`, the hollow-operand rows). **The verb is per solid and applies to EVERY solid**: on a body of `N` solids each becomes its own thin solids, with its own gates, offset door, clearance, evidence, insertion and partition, and a designation names a face on any of them — so "hollow, hollow, open" is three verbs (`crates/sweep/tests/shell8_multi_solid.rs`; only an operand with NO solid refuses) |
| **offset (surface/solid)** | the standalone Q8 operation | same as shell's core; Q8 says "needed before shelling/offset work (M5+), stated now" | **The SURFACE half is SHIPPED** (VERBS-OFF-A/B/C): the analytic kinds are closed under offset and mint exactly through `geom_brep::offset_surface`; a NURBS base takes the intensional route instead — `SurfaceDescription::Offset` + fit + certified residual, at rest as `Surface::Approx`, whose certificate the validator re-derives per face rather than trusting. The face-level door over it is `topo::replace_face_offset` (VERBS-OFF-D PR-1), and `shell` is its only consumer. What is NOT built is the body-level offset verb for a body with any CURVED face; the ALL-PLANAR case has been exposed since #1081 PR-2a by `topo::offset_planes_together`, which offsets every chart of a body at once and refuses `TogetherNonPlanar` on anything else |
| **chamfer** | the fillet's ruled-surface sibling | **Shipped for plane–plane supports** (VERBS-CHAMFER): `sweep::chamfer::chamfer_edges` at equal setback, over the fillet's own battery, admission doors and composition surgery — a flat strip per edge, a flat patch per fully-requested trivalent corner, a chord where a strip is cut off at a plane end face, and a chord where two strips meet in a mitre at a corner whose faces are symmetric about its unrequested third edge, every face an exact `Surface::Plane`. A whole rim where a cylinder meets a plane square to its axis is shipped too: a cone frustum through the two trim circles, carved by the fillet's closed-rim walks (`band_chamfer_frustum`). What is NOT shipped and what blocks it: **other curved supports**, and a frustum's arc inside a chain of lines and arcs, whose strip and frustum would meet at a junction no carve builds (refused `ChamferArmUnsupported`); **concave chains** — SHIPPED for open chains (S-BLEND BLEND-3): the two admission doors (the corner-configuration classifier, then the open-chain admission) took the convexity clause per verb, since the strip and the flat patch carry no convexity parameter to leave half-derived; a concave closed rim carves as a convex one does, and the fillet's concave OPEN chains carve too since S-BLEND BLEND-4 (#644 — ball, feet, chart and doors folded convexity as one change); **asymmetric parameters** (distance–distance, distance–angle — a widening of the same door, nothing forecloses it); **closed chains** other than those rims; **a recipe-layer `Node::chamfer`**, without which the verb is unreachable from a document and mints no names | The register's own "cheapest entry" call held: the verb is a front door, one blend arm, one corner patch and three parameterized decisions in the shared surgery |
| **constant-radius fillet on CURVED support pairs** | the arms of C8's analytic table that M5 PR 12 did not implement — sphere×cone, cone×plane, cone×cone, sphere×sphere, and the cylinder pairs | **The COAXIAL half is SHIPPED (VERBS-ARMS-2).** Eight arms from ONE derivation: when a support pair carries a symmetry the rolling ball inherits — a common axis of revolution, or a common ruling — the ball's centre is confined to a SHEET (the meridian half-plane through the rim; the cross-section normal to the ruling), where each support cuts a LINE or a CIRCLE and the centre is the crossing of the two OFFSET traces, on the branch that returns the rim as `r → 0`. Coaxial six → TORUS (sphere×cone, cone×plane(⊥), cone×cone, cylinder×cone, cylinder×sphere, cylinder×plane(⊥)); ruled two → CYLINDER (cylinder×cylinder(∥), cylinder×plane(∥)). **No constant-radius arm mints a cone** — that is the variable-radius family, and C8's prose now says so. The closed-rim surgery's gates were re-cut by SHAPE rather than by KIND so the annulus band carries any pair of revolution walls, and `geom-brep`'s tangent-certificate circle arm grew a CONE row so such a band can be described at rest. **Sphere×sphere SHIPPED (VERBS-ARMS-3)** as the ninth coaxial arm and the only one whose shared-axis hypothesis is FREE: two spheres on distinct centres always meet in a circle, and the line through the centres is that circle's own axis, so the `BlendDecision::SupportCoaxiality` margin is zero by construction rather than by luck. It is a pure reduction — the circle×circle sheet crossing ARMS-2 already derived, with both spheres' stored sense bits folded in. Consumer, MET: a lentil (the solid between two unit spheres, bored) whose convex equator fillets end to end through the annulus door, tier-3 valid, the band's spine at `√((R − r)² − c²)` (`crates/sweep/tests/verbs_arms3.rs`). **The two ruled arms CARVE (FILLET-H7)**: the open-chain door admits a ruled link whose ends are plane caps — cut off, their section picked by `BlendDecision::CapTransverse` at the link's extent, a circle where the cap is perpendicular to the ruling and an ellipse where it is oblique — and the band is cut off in each cap's own section of it (an exact stored arc; `crates/sweep/src/blend/open/ruled.rs`). Consumer, MET: the rod with a flat milled along it, both creases in one call at the prism closed form `ΔV = A_section · L` (`crates/sweep/tests/fillet_h7_transverse_cap.rs`); `CylinderCylinderCylinder` on a parallel rod pair on both sides, each spelled as an extrude or as a boolean: the waist's concave bands add the region under the waist at `ΔV = +2·A·L`, the lens's convex bands remove its tips at `ΔV = −2·A·L` (`crates/sweep/tests/a_rod_pair_fillets_its_cylinder_cylinder_creases.rs`). **NOT shipped**: a curved end face (refused typed, `UnbuiltEnd::CurvedEndFace`), and the genuine mid-curve run-out pair below. A CONCAVE curved rim's band adds material and CARVES (the two-sphere snowman's waist, the lily lantern's mouth, a boss's root rim): every arm folds the chain's stored convexity verdict into the side the ball rests on, and the closed-rim surgery is the same walk on either side | Consumer, MET: the calochortus bud's sphere–cone seam — its MOUTH RIM alone fillets end to end, tier-3 valid, with closed-form trim circles (`crates/sweep/tests/verbs_arms2_bud.rs`); so do the same bud's cone×plane lip and cylinder×plane bore. `lily::wall_probes` wall 6 asks for EVERY lantern edge: the co-surface seam meridians (margin exactly zero, normals aligned) are smooth seams the fillet leaves as they are, and the four rims carve (`demos/tour/tests/blend1_r1_wall6_probes.rs`). **The coaxial arms may need no consumer at all** (Ev, 2026-08-16, on the Klein bottle's neck→flare blend): a blend between two coaxial surfaces of revolution is itself one, so it is authorable as an ARC IN THE MERIDIAN before revolving — exact, free, and *better* than a post-hoc roll. That escape closes as soon as the supports are NOT coaxial, which is the canal case below. **`SpineUnsupported` now discriminates**: a pair outside the arm roster names the roster; a pair inside it whose supports miss the shared axis refuses on the `BlendDecision::SupportCoaxiality` margin, and THAT is the canal case (DESIGN frontier (f)) — no approximating surface is involved in anything this row ships |
| **fillet run-out (terminating a blend before the chain ends)** | stopping a band part-way instead of carrying it to a corner or all the way round | **The taxonomy is now honest at both ends, and NEITHER end is machinery** (VERBS-ARMS-3, `crates/sweep/README.md`, #319's second finding). (a) **The valence-4 "seam corner" was never a run-out question**: at the point where a chart seam crosses a latitude rim, the surface is SMOOTH — the seam is where a chart was cut, the two extra incident edges are co-surface seam meridians whose dihedral is zero by construction, and there is no wedge, no ball-rest configuration distinct from the neighbouring rim points. It refuses `UnbuiltEnd::Seam` — a tag naming NO end rule, because none would help — with a recourse that names the request instead: ask for the rim WHOLE. (b) **The transverse cut-off is BUILT (FILLET-H7)** — not a mid-curve run-out but the termination a RULED band has: the band ends where its supports do, at a plane cap, in that plane's own section of it (an exact stored arc about the spine, of a circle where the cap is perpendicular to the ruling and an ellipse where it is oblique, picked by `BlendDecision::CapTransverse` at the link's extent), and so is the plane–plane band's, at any plane end face for either verb (PR 4085's ruling, `crates/sweep/README.md` "Where a straight band ends, and where it turns"). Two of a vertex's three edges meet in a mitre along the two bands' intersection (a line, or a planar ellipse) where the two bands' feet on the third edge coincide (for a fillet, the trihedron isosceles about it; for a chamfer, also supplementary face angles), and that edge ends there. Where the two feet stand apart, the band reaching further is cut off past the mitre by the other band's face of that edge, the OVERRUN, and that edge ends at its foot. A curved end face refuses typed. **The genuine mid-curve run-out is real, PARKED, consumer-gated**, in two named shapes: the **ball-cap stop** (the ball at rest at the final station caps the band with a sphere patch — well-defined at any smooth interior point, the `corner_ball` machinery's smooth sibling; new surgery, no new surface kinds) and the **feather-out** (the radius tapers to zero approaching the station — variable-radius-shaped, frontier (f) adjacent, strictly more machinery). Ball-cap is the presumptive first pick when a consumer arrives | Every consumer the whole ARMS program met wanted the full rim (the bud, the snowman, the lentil, every solid of revolution). A boss on a plate filleted all round is not a run-out's consumer. Its mixed-convexity corners (two of three edges convex, or one) need neither the ball-cap nor the feather-out, both of which would leave the requested corner sharp. The odd edge's band is cut off in the face the other two share, and the other two carry through that cut-off as one tangent-continuous chain, with a torus link for a fillet (`work/band/a-boss-on-a-plate-meets-it-at-a-mixed-convexity-corner-no-run-out-rounds.md`, "The rule"). **The seam tag's recourse is now SERVED, on either material side**: the closed-rim annulus band takes a MULTI-LINK closed chain whose links are one rim's arcs across chart seams — the walk carries through the seam vertices instead of terminating at them, and each side's support may be several FACES of one SURFACE (the half-band walls of an import's half-turn pair). So the whole-rim request the tag names is carved, on all three of a lantern's convex rims and on an unbored hemisphere's equator. **No boundary stays, and the recourse sentence is true at every site the tag fires.** (i) The tag's firing rule is pure incidence and never reads convexity, so it fires at a CONCAVE seam-split rim's vertex too — and the whole-rim request carves there as well: the material-adding closed-rim band is the same carve with the arms' ball resting in the void (the lily's mouth rim, a waisted revolve's waist), so the sentence promises the carve on either material side. (ii) A pole-touching body that has been boolean-REPAIRED (`merge_coplanar_faces`, which every boolean consumer needs) has ONE plane face hosting every arc in its own outer cycle, and the SAME annulus band serves it: `resolve_rim` routes on where the rim sits in its host's loop structure, and each crossing's host foot is minted by the ladder's strut rather than by a seam split, because the merge left the crossing trivalent (#1245 closed). Pinned live at `crates/sweep/tests/verbs_arms3.rs` (the witness reproduced, the refusal and the whole-rim carve), `crates/sweep/tests/blend_seam_split_rim.rs` (the band's own closed forms, and the differential against the one-edge twin), `crates/sweep/tests/review_blend1_r2_probes.rs` (the composed honesty pin: the recourse and the whole-rim answer on BOTH material sides) and `crates/sweep/tests/blend1_r1_probes.rs` (the incidence-only firing rule, a hand Pappus oracle, and the repaired body's routing) |
| **variable-radius fillet** | radius varies along the spine | the canal-surface blend (banked, consumer-gated — DESIGN frontier (f)): a variable-radius spine is generically neither line nor circle | Band-3; re-opens the canal unit with a consumer. The Klein bottle supplies a CONSTANT-radius one for frontier (f) as well: blending the top loop's torus against the body's cone, taken literally, has supports that share no axis, so the rolling ball's spine is neither line nor circle. The bottle sidesteps it with a tangent neck cylinder (2026-08-16), which is the modeller's answer, not the kernel's |
| **draft** | tapered replacement of walls for molding | a certified re-geom pass (attach layer + a pass-owned vertex step — NOT the M6-1 graft shape, which adds/kills entities; DRAFT-DESIGN DR2) + the pull-direction selection predicate (DR3) | design record: `docs/DRAFT-DESIGN.md` — plane-wall v1; the cylinder arm mints cones and is its own later unit, whose content is the certificate on a cone that the plane×cone section's exact rational-quadratic arc still owes (geom-brep C1) |
| **hole features** | counterbore / countersink / tapped | sugar over booleans + patterns per D8 (structural parameters); the recipe-layer node vocabulary | substrate shipped (a placed cutter body `Subtract`ed from the part spells a counterbore today); remaining: the sugar vocabulary (MIRROR-DESIGN P4/P6), face-tied placements (GROUP-BOOLEAN's staged item), and overlapping cutters behind G8's multi-solid-operand residual |
| **patterns (linear/circular) + mirror** | D8 structural-parameter instancing | the patterns half is SHIPPED as body repetition (`docs/DESIGN.md` `[repetition]`: an index `k = index(N)` and one placement reading it, `crates/pncad/src/pattern.rs` and the viewer's `PatternTool`; a profile also repeats with `each k` since PR 7263); MIRROR is SHIPPED as a construction, `Node::Mirror { body, plane }` over `topo::mirror_body` (lily wall 5 retired) | design record: `docs/MIRROR-DESIGN.md` (P1 chart handedness, P2 its own door beside `transform_rigid`, P3 audit boundary; their audit and residuals are `crates/topo/src/mirror.rs`'s module docs); assembly instancing (import side) is the same family's foreign face — fixtures banked in STEP-BANK |
| **helix / thread** | helical sweep | the ≥0.5-turn frontier is EXECUTED and filed (#222: nurbs_span_meter ParamSpan under near-antipode frame roll); joined-path sweeps banked | #222 is the named blocker, not a guess |
| **taper / variable-section sweep** | section scales/varies along path | lily wall 9 — an ABSENCE, not a refusal: the shapes are authorable through `loft_body` by hand-placing every station, and what is missing is the one-op taper along a path-following frame; canal-adjacent (variable-radius tube = circular case) | Band-3 breadth |
| **lofted membrane / sheet bodies** | zero-thickness faces (petals) | D1's manifold-first boundary: sheet/wire bodies are the named non-manifold extension trigger ("add a non-manifold representation later only if sheet/wire bodies demand it") | a real D1 design conversation, not a feature; the lily's petals are authored as solids and the scene carries no probe for this (an absence has no refusal to pin) |
| **spheroid / ellipsoid primitive** | non-spherical quadric | D3 closed-enum extension (new analytic kind: every dispatch site enumerated by the compiler) or NURBS route | lily wall 4 |
| **rib / text** | Band-3 conveniences | text = profile vocabulary + patterns; rib = draft-adjacent | far tail |
| **datum planes / axes** | reference geometry | SHIPPED — `Node::Datum{Plane,Axis,Point}` evaluates to `DatumValue` and serves as revolve axis (`wire.rs:549`), circular-pattern axis (`wire.rs:1274-1282`) and split tool plane (`wire.rs:885`) — **not** as a sketch plane, which the opaque `Profile` payload still carries; it is exported from `pncad::prelude`, frames `GeomPred::DatumDistance`, and carries one generic label in the viewer tree | — |
| **curved boolean breadth** | cyl×sphere, sphere×sphere, torus pairs, cone pairs beyond plane×cone | the banked germ-chord lanes (DESIGN frontier (d)); the SSI lift removed the storage half | each lane is its own unit; the teapot's spout∪body would ride revolve-surface × NURBS classes — far. **The operand gate is PAIR-scoped** (VERBS-GATE): a kind with no wired arm disqualifies an operation only where its BOX may meet a face of the other operand, so a cone or torus face that clears the other body no longer gates anything, and the refusal names the germ PAIR and both faces (`CurvedPairUnsupported`) with the box conservatism stated — overlap is a *may*, not a *does*. **No germ class was added**, so what moved is honesty and reach, not breadth. The widening has one named cost: the gate now admits pairs `point_in_solid` has no ray-crossing arm for (#1011), and the remaining schedule is the banked germ-chord lanes — #1057's two C5 section arms are both IMPLEMENTED now (`plane_torus_section` and `cone_cylinder_section`, the (Plane, Torus) and (Cylinder, Cone) rows flipped), which admits those pairs at the OFFSET/SHELL gate only: the operand gate reads the KIND roster, never `route`, so no boolean wall moves. Measured on the register's own consumers: the Klein bottle's pieces still cannot be joined — the union gets past the coincident annular mate and refuses where half of the loop's start-cap rim lies on the bulb's neck cylinder, a circle the curved pierce door does not take (`CurvedPierceUnsupported { operand: B }`) — and its self-intersection still cannot be trimmed: the subtract stops where the union does, wall 3's refusal by identity (`klein::wall_probes` walls 3 and 4). The lily's tepal seam, asked as sphere×sphere, is ADMITTED by the pair-scoped gate. It used to refuse one door later at the maximal-faces precondition — the lantern's two axis-touching planar caps — and no longer does: the scene REPAIRS those caps first (#1031's pole half, below), so wall 7 now reaches the curved PIERCE arm and still no germ pair is exercised. **The lily's FLOWER WELD is no longer an SSI ask** (VERBS-LILYWELD PR-1, #1059): the flower/arch junction is authored circle-coincident — the lantern's neck cone is cut at the arch tube's own radius, so its rim IS that tube's terminal meridian circle, and `lily::weld_circle` computes both off the two STORED carriers and asserts them equal on every run (the lantern axis is the stem's own tangent, so the meridian circle at that station is the one circle a coaxial cone can be cut to). While the cone was off the operand gate's roster the union refused `CurvedPairUnsupported { op: None, (Cone, Torus) }` there, and the gate was read as the weld's blocker. **That reading was wrong, and measuring it is what refuted it** (VERBS-LILYWELD PR-2, 2026-08-27): widen the gate in a scratch tree and the next refusal is `NonMaximalFaces` on the lantern itself — its two AXIS-TOUCHING planar caps, the F7 defect `merge_coplanar_faces` will not repair, at the time of that measurement; `merge_coplanar_faces` repairs it now (below) — and one door after that the curved PIERCE arm (wall 12's door). The `carrier_eq` rung is never reached and has no consumer: PR-1's own abutment made the weld's declared contact plane×plane, and a cone×torus Rest declaration would be `Contradicted`, correctly. So wall 2's binding blocker was the chain gate → F7 → the curved PIERCE arm. #1031's POLE half has landed (#1131), which was necessary and not sufficient; **the gate-admission deferral is now CLOSED by the measurement it was waiting for** (recorded in `work/verbs/VERBS-1031B.md`, 2026-09-03; VERBS closed 2026-09-04 and the file is recoverable at `git show c1e7ea19501d9e625dbd0de260d01a53a0384b42:work/verbs/VERBS-1031B.md`): on the REPAIRED lantern with the operand gate scratch-widened the sequence runs gate → F7 PASSES → `CurvedPierceUnsupported` (`reduce.rs:1099`). The lily wall-7/wall-2 class is therefore the shared curved-pierce substrate's, not the coplanar pair's, and the banked germ-chord lanes below are where it sits. VERBS-1031B's own boolean-after-merge row lands on that same door from the other end — the teapot cup, once its coplanar pairs are repaired, clears F7 and stops at `CurvedPierceUnsupported` too (`crates/sweep/tests/verbs_1031b_arcwind.rs`). With the cone on the roster (VERBS-CONE U7) the gate and F7 both pass in production. With the cone on the carrier ladder (SPLITDOOR, 2026-10-29) the crossing layer passes the weld circle too — the lantern's neck rim, lying on the arch's torus wall as its terminal meridian circle, is an edge lying on that wall, its cone decided distinct from the torus — and with the section value's cone × torus pose (SECTCONE, PR 7395, 2026-11-22) the interior-loop guard reads the neck cone against the torus wall through the march, and the union BUILDS: one shell, its volume the parts' sum. Lily wall 2 is retired, pinned live by `lily::review_probes::the_weld_builds_through_the_cone_torus_pair`. This is another instance of *stated blocker ≠ binding constraint* — the first caught in a SPEC's own text rather than a probe comment; the measure-before-building rule is what caught it **#1031's POLE HALF has landed** — as a REPAIR, not a gate narrowing. Two structural gate exemptions were tried and both admitted shapes they were claimed to exclude (subdivided chords and inset rings; then `merge_skip`'s L-corner flush caps), each falsified by a fixture already in the repo, and both were withdrawn. What ships instead is in `merge_coplanar_faces`: a full revolve's axis-touching cap is two half-discs joined at the two halves of the disc's DIAMETER, so the pole is a vertex interior to ONE straight carrier; `merge_faces::redundant_subdivision_vertex` decides exactly that (parallel + opposed departures on Line carriers) and the op then removes the seam with `kef` then `kev`, leaving one maximal face and changing no locus. Measured on a plain revolved cone: faces 4→3, vertices 4→3, planar same-key pairs 2→0, tier 2 and tier 3 green; on the lily's lantern (two caps): faces 10→8, vertices 10→8, edges 18→14. **Probe 13 RETIRED** (the merge door it pinned shut is open) and **wall 7 MOVED** to `CurvedPierceUnsupported` on the repaired body. The licence is topological, not poleness, so the repair is general — *delete a seam edge the glue left dangling inside the merged face, with its free end, at any angle* — and #1031's OTHER defect — an ordinary coplanar pair at a full-valence edge — is now MEASURED and REPAIRED (VERBS-1031B). The seam's straightness is no longer unverified: the pair is a LATITUDE annulus (plane normal `(0,1,0)`; the earlier "meridian plane" gloss was wrong), its seam is two disjoint collinear Line segments with all four endpoints at valence 4 and no shared vertex, so `redundant_subdivision_vertex` correctly never fires on it. The gap was not the surgery — the kef/kemr pass COMPLETED and minted the ring — but the ROLE pass behind it: `merge_faces::loop_winding` was line-bounded-cycles only and the merged annulus's outline and ring are both circles, so it answered `None` twice and `MergedFaceRoleAmbiguous` refused. What ships is one arm — the arc-bounded winding the boolean join's ring lane already computed, ported into `loop_winding` as the same `bool_ring_run_winding` predicate: chord Newell plus a per-conic bulge `axis · sa·sb · (Δ − sin Δ)`, with arc-length perimeter metering, and NURBS carriers left as the honest remainder. Measured on the teapot cup: faces 25→19, vertices 26→24, edges 48→36; four full-valence latitude annuli merge and so do the two pole-split base caps (half-A's machinery, unreachable before because the role refusal aborted the whole call); tier 3 green; the re-posed twin identical.  **VERBS-SPHSPH added a germ CLASS — the first since this row was written — and measured exactly what that buys.** The sphere×sphere section is now the exact closed-form radical-plane Circle (`geom_brep::sphere_sphere_section`, THE table's (Sphere, Sphere) row flipped to implemented), the pair-general germ frame names it, and containment serves every trimmed sphere face whose boundary edges are circle arcs of any tilt, read from those arcs with no chart (`topo::sphere_region`). **It does not flip a union, and the unit's opening measurement is why**: a sphere×sphere crossing is found through a seam meridian piercing the other ball's CURVED face, so the pair refuses `CurvedPierceUnsupported` a layer ABOVE any join arm (measured on X and Y offsets; **for the two fixtures measured, whose charts share a premise the sentence has to carry**, a Z offset never transversally crosses a seam at any depth or radius ratio. The premise: both balls are revolved about world Y, so BOTH seam great circles lie in planes `z = const` — normal to the offset — and every point of one seam is therefore at the same distance `√(r² + Δz²)` from the other centre. Wholly outside, wholly inside, or — the measure-zero third case, at `r₂² = r₁² + Δz²` — wholly ON the other sphere, where the seam IS the section circle and the contact is still not transversal. Chart the second ball differently and the conclusion goes: a ball revolved about Z has its seam in a plane CONTAINING the offset direction, and that seam does cross. The spec predicted a deep Z overlap would reach the pierce and that was REFUTED). What trimmed-face containment DOES flip is the partial-sphere-face frontier, and that is worth more than the germ class was: door A of the die — fillet FIRST, then cut — now composes to the exact closed-form volume, a body carrying sphere OCTANTS is a boolean operand, and the two build orders agree. Sphere×sphere ARMS stay blocked on the same curved-pierce ring lane CYLCYL's do. The `(Cone, Sphere)` sentence this row once carried is already gone (re-measured 2026-08-29), and the M9-5 citation of this row's line number no longer exists. **VERBS-CYLSPH added the SECTION table's exact DECLARED-coaxial cylinder×sphere class and the `(Cylinder, Sphere)` germ-frame arm that consumes it, and its opening measurement is a TABLE of three doors rather than one.** A sphere threaded on a cylinder (`R > r`, centre on the axis, walls crossing in two circles) unions to `CurvedPierceUnsupported` — the CROSSING layer — and the guess that row was written with was refuted by the run: the edge is the cylinder's SEAM LINE, not a rim circle, so what refuses is the FACE (a sphere), the SPHSPH reading on the other operand order. A NON-crossing coaxial pose (a ball wholly inside a wider cylinder) takes the containment fallback instead, where the section pass certifies the sphere × wall pair apart and every op builds (`verbs_cylsph_opening::a_contained_ball_builds_through_the_section_pass`). The germ frame is reached by neither, direct or re-posed, so the union's door is UNMOVED and only the third door would have been this unit's to move. The classification is atan2-free and interval-clean (stations in the factored `√((R−r)(R+r))`), it agrees pose-for-pose with the marcher's own `ssi_cs_tangency` door at `R = r` rather than re-adjudicating it, and it is gated on a DECLARED `CoaxialEvidence` never inferred from a measured distance — so no production caller reaches it and the frame arm keeps `FrameError::NoArm` verbatim (the honest answer: the general rung marches this pair). The fitted-chord join window is a deliberate scope cut, so the sentences naming its absent azimuth analog stand where they are true (`boolean/mod.rs`'s variant docs, `chord_join.rs`); the extent scan no longer carries one, its sphere × cylinder pairs being the section pass's. #974's residual one-sign story was MEASURED and it PASSES — the coaxial tangency is one-signed in each direction, opposite per direction, exactly as the internally tangent parallel cylinder pair the lane already admits — so that issue's stated blocker is superseded; what blocks it now is that `TangentLocus` carries a LINE only and none of its consumers has a circle story. |
| **point-section loft ("generalized cone")** | loft whose end section degenerates to a point (apex) | three tiers (Ev's mark-down, 2026-08-10, PR #300-era chat): (1) circle profile + straight axis = the ANALYTIC CONE — mint exact CONICAL_SURFACE (the tube_along_arc exact-intent pattern; #256 always-promote applies), mostly sugar + recognition; (2) polygon profile = pyramid, plain planar walls, possibly already expressible; (3) general curved profile = a NURBS wall with a collapsed boundary row — needs apex-degenerate certification (span meter is honestly zero at the apex, normals undefined, quadrature hulls loose) with the apex as a vertex-loop (the sphere-pole precedent) | no design conversation yet by ruling ("mark it down for the future"); tier 1 is a cheap early pick when a consumer appears |
| **declared conformal / REST joins (curved)** | ball-and-socket, interference fits | **SHIPPED** — C7 (CONTACT-DESIGN, ratified #178) as M9's join lane | listed for completeness; the register's one M9 row. The join builds them, a purely cylindrical declared `Rest` with no planar `Rest` beside it included (`sweep/tests/full_turn_bore_mate.rs`) |

Consumers waiting on rows above: helical parts (#222), the
petal'd lily (sheet bodies), and **the Klein
bottle** (the shell row's UNMEASURED residue — `topo::shell` shipped
at #1048 and no Klein wall has been re-asked against it; curved
booleans both ways; the canal blend —
`demos/tour/src/klein.rs`, whose module docs carry the findings list
and whose `wall_probes` runs every refusal live). The bottle is
deliberately NOT a consumer of the coaxial curved-fillet arms: the
meridian arc is the better answer there, per the row's own note.

**The Utah teapot has been MET** (`demos/tour/src/teapot.rs`,
2026-08-27) and is no longer waiting on shell; it is now a consumer of
three other rows and the source of two "scope limits" entries below.
What it still waits on: **curved boolean breadth** — handle ∪ pot is
torus × cylinder and spout ∪ pot is cone × plane, both
`CurvedPairUnsupported`, so the teapot is FOUR solids (walls 2 and 3);
**taper / variable-section sweep and the canal family** — a spout the
shape of a spout is a swept curved section along a bent spine, for
which no variable-section door exists (the U-turn half of this was
BOOL-6's, and is gone: a bent spine is no longer a stacking wall
unless one of its slabs turns past π; the teapot's own spout is not
attempted), so the scene's spout is a straight
cone frustum tilted into place, a spout the way a LATHE would make
one; and **geometric edge selection by NUMERIC description**: the kind
half of "the knob rim" goes through the kernel query seat
(`topo::query`, SEAT-2 — the bud's and the bottle's selections say
their kind/adjacency halves the same way), while the station-and-radius
half remains each scene's own carrier read — a numeric description no
kind predicate answers, the DECIDED datum-distance door's territory at
the document layer.

## Scope limits and defects met by consumers — NOT missing verbs

Added 2026-08-16 with the Klein bottle, which met five of these in one
model. They are a different KIND of entry from the table above: the
verb exists and is reachable, but it refuses (or mis-answers) inside
what a modeller would call its own territory. They live here because
this register is where "what the kernel will not let me do" stops
being a scattered note — the section schedules nothing, exactly like
the table.

- **`fillet_edges` on a full-revolve rim — FIXED for ANNULAR
  profiles.** The mis-metering half of this entry was FIXED by
  VERBS-RIM (#554): the battery's lever arm is the maximum pairwise
  chord over its own per-link sample schedule
  (`crates/sweep/src/fillet/battery.rs`, `extent_of`), so a closed
  latitude rim meters ~its diameter, its dihedral decides honestly,
  and the false `TangentialEdge` ("the supports share a tangent
  plane", on supports meeting at 30°) is gone — a co-surface seam's
  refusal is now distinguishable from a closed transverse rim's.
  What REMAINED at the time, and what VERBS-ARMS-1 then closed: a
  closed rim is a one-link closed chain, and the surgery's rim door
  refused it typed because the one-edge torus band was not built.
  **It is built now** — the ANNULUS band, `rim_phase_annulus` — so a
  full solid of revolution's plane–sphere latitude rim fillets end to
  end, tier-3 valid, with mass properties against the closed form
  (`verbs_rim_r1_probes::a_passing_closed_rim_reaches_the_surgery_and_builds_its_annulus_band`,
  `crates/sweep/tests/verbs_arms1_annulus.rs`).

  **The bound on that unlock, stated:** it originally covered profiles
  that are ANNULAR (off the axis); the multi-link closed-rim door
  (#1022, BLEND-1) lifted it. A profile that touches the axis mints
  each wall as one face reaching the axis by its wrap edge, so its
  equator arrives as one closed edge, and the annulus band takes that
  rim WHOLE; a rim that arrives as several arcs over half-band supports
  (an import's half-turn pair) is walked through its seam vertices
  (`verbs_arms1_r1_probes::the_unbored_hemisphere_equator_carves_as_one_band`).
  Two annulus rims sharing a SUPPORT FACE carve in ONE call (#935,
  BLEND-2) — a revolution wall or a full-revolve plane cap, whose
  radial seam is the same shape (a widening past the issue's
  wall-sharing framing, measured and disclosed in the fix pass): the
  carve re-reads each later rim's crossing seam keys against the
  partially-carved body immediately before that rim's own phase —
  identity only, every decision still made in the plan against the
  source — and the one-call result is pinned against the sequential
  composition, bit-equal where measured so and one integrator
  summation ulp off where not: wall pairs (one-edge and seam-split)
  and chained sharing cell for cell, with the volume within `4ε`
  relative, at the fixture radii (`blend_tworims`; on the one-band
  lantern the one call and the neck-first sequence differ by one ulp
  of volume, closed as incidental in
  `work/band/a-hostless-rims-one-call-and-neck-first-sequence-differ-by-an-ulp.md`); the four-rim sharing CYCLE to the bit on two
  sequential orders
  (`blend2_r2_probes::r2_p4_four_rims_in_a_sharing_cycle_compose_in_one_call`);
  a CAP pair landing ON one sequential order and one summation ulp
  off the other at the fixture radius
  (`blend2_r2_probes::r2_p3_two_rims_sharing_a_plane_cap_compose_in_one_call`);
  and the wall pair's own equality one summation ulp off in one order
  at an off-fixture radius
  (`blend2_r2_probes::r2_p1_zone_pair_equality_off_the_fixture_radius`).
  The bit-level claim is a per-fixture measurement, not a door
  property. A LADDER
  rim sharing a support with an annulus rim still refuses typed at the
  upfront gate, naming the sequential recourse — nothing proves a
  ladder plan across an annulus carve, and the shape is measured
  unreachable through today's public doors anyway (a pip on a revolve
  cap needs a boolean whose curved-pair box overlap the operand gate
  refuses). Curved support pairs
  whose supports miss the shared axis still refuse `SpineUnsupported`
  at `BlendDecision::SupportCoaxiality` (`battery.rs:781`); cone×cylinder
  itself is an implemented arm now: `klein::wall_probes` rolls the
  bulb's neck→flare blend on the full revolve (the ball rolls outside
  the neck's cylinders and the flare's cone, so the curvature headroom
  sets no limit), and wall 2, its partial-revolve twin, refuses at the
  open rim's end (`UnsupportedChain` on the rim arc: an open chain's
  curved link has no built end).
- **`mesh::planar`'s banked sub-floor case — met by a consumer, then
  CLOSED (issue 555).** That module's docs used to bank one uncovered
  class: a planar face whose boundary points carry off-plane noise ν,
  where a chart coordinate that is an exact zero in real arithmetic has
  a float residue ~ν² landing below spade's `MIN_ALLOWED_VALUE`, so
  `insert` refuses and the face returns `Triangulation` at every δ. The
  docs called it "synthetic today (no corpus body hits it)"; the Klein
  bottle's bulb hit it with an ordinary annular cap at plain
  coordinates, which is what took it off the bank. Whether it fired was
  a roundoff lottery over parameters that do not touch the cap —
  sweeping flare angle against rim radius it fired at (30°, 0.85 m) and
  (34°, 1.00 m), and on re-sweep at (24°, 0.85 m) and (26°, 0.75 m) too,
  so the lottery was denser than first recorded.

  Closed in two layers, because the defect had two halves. The chart
  frame's FAR point has a v-coordinate that is zero by the frame's own
  construction (`u` is that point's rejection from the normal), and the
  projection now WRITES it rather than reading the residue back. Points
  on an anchor→through-chord diagonal are zero by GEOMETRY instead, and
  on ringed or concentric faces they are seated there by symmetry — a
  plate with a hole and a square annulus refused over the same ν band —
  so every chart coordinate additionally passes spade's own
  `mitigate_underflow`, which moves only values already inside the band
  `insert` refuses. `klein::wall_probes` wall 7 is retired from pinning
  the refusal and now requires all four lottery cells to mesh.

- **`sweep_body` CAN round a U-turn — RETIRED by BOOL-6** (issue
  368). The loft's stacking statement compared the LAST placement's
  mean displacement against the FIRST section's plane normal, so any
  path that ended behind where it started refused `ReversedStacking`
  wholesale, no matter how well every consecutive pair stacked. It is
  now a FOLD over the consecutive pairs, each decided against both
  its sections' plane normals, and the Klein bottle's top loop is one
  such sweep (the `klein` scene builds it — off the exact half turn
  only by its interpolated spine's end-tangent tilt, klein's wall 9).
  Two walls remain, both PER-SLAB, and each refusal names the slab.
  On a planar spine whose sections stay normal to it, the wall is at
  per-slab turn π — total turn `(stations − 1)·π` — so it is a
  statement about how coarsely the path is sampled rather than about
  how far it goes. And a slab whose FAR section's plane leans back
  across the slab's step refuses too, whatever the spine; that wall
  is conservative and also refuses some embedded lofts and oblique
  sweeps. (`crates/sweep/src/loft/stacking.rs`, the stacking door's `LoftRead::Stacking` step.)
- **`tube_along_arc` is no longer solid-only.** FIXED by
  VERBS-TUBEWALL: the torus door has a hollow sibling,
  `tube_along_arc_hollow`, taking the outer `minor_radius` plus a
  `wall` thickness. The annular section is built internally the way
  the solid door builds its circle — a second directly constructed
  traversal at the inner radius, handed to the same revolve machinery
  as a hole loop, no second construction and no fork — so a thin tube
  no longer has to be re-said as a `revolve` of an annulus and the
  door's whole point survives the hollow form: the outer wall's radii
  and the frame are still the caller's numbers bit for bit, and the
  inner wall's minor radius is `minor_radius - wall`, ONE IEEE
  subtraction of the caller's own two numbers (which a caller recovers
  by repeating it) rather than a profile→bulge→radius reconstruction.
  A window is an ordinary open elbow of annular section; a full
  period is a torus SHELL whose cavity is born through the shared
  void-insertion door by the revolve's own holed path — the
  VERBS-RING precedent, with the annulus's concentric-circle
  containment carried as the evidence. The three `wall` refusals are
  decided FIRST, before anything is minted, through the door's own
  funnel (`TubeDecision::Wall`, `TubeDecision::WallBore`, `TubeDecision::WallGap` — plain
  linear margins in meters, unlike this door's levered angular ones),
  which is also where that containment evidence comes from. The third
  is the one worth naming: it meters the REALIZED gap between the two
  radii the walls will store, because a thickness far above ε can
  still fall under a large outer radius's own ulp and round the inner
  radius back onto the outer — a class the first two decides cannot
  see. Everything the solid door refuses the hollow door refuses
  identically, through the same shared decides.
  `crates/sweep/tests/verbs_tubewall.rs`.

  **The bound on that, stated:** a hollow tube's cross-section is an
  ANNULUS about the spine and nothing else — one wall thickness,
  concentric, constant along the arc. An eccentric bore, a varying
  wall, or a non-circular section is still a profile-side job, and
  the `revolve`/`sweep_body` doors remain where those are said. And
  the full-period form is a multi-shell curved solid, which leaves as
  STEP like the hollow ring (below): the `hollowtorus` tour scene
  (`demos/tour/src/tubewall.rs`) exports it as one `BREP_WITH_VOIDS`
  and imports it back as one solid with its cavity on every pass.
  Issue #986 — the scene is built; the issue is still open and wants
  closing.
- **`shell`'s former PER-CHART arm survived exactly ONE junction shape,
  and it was not about curvature.** An all-planar body is offset SIMULTANEOUSLY and its
  oblique corners hollow; what is described below is the per-chart door,
  which `shell` no longer takes: a solid neither planar nor axial goes
  through `topo::offset_surfaces_together`, every chart at once. Added
  2026-08-27 by the verb's own designated demo
  (`demos/tour/src/teapot.rs`, wall 1; the table and its sweep are
  `demos/tour/tests/verbs_teapot.rs`). The sealed arm replaces one
  CHART at a time and re-anchors every edge that ends at a moved
  vertex on a carrier that has NOT moved yet, so a junction survives
  exactly when the neighbouring surface is invariant under the moved
  face's own offset motion. On the analytic vocabulary that is one
  pair: **a plane normal to a cylinder's axis, in both directions** —
  the plane's offset is a translation along the cylinder's ruling, the
  cylinder's is a radial shrink the plane is invariant under. A box is
  in the class because every face is normal to every neighbour.
  Everything else refuses `ShellError::Face { ReplaceFaceError::
  ReanchorOffCarrier { gap } }`, where `gap` is the distance in meters
  the neighbour's edge was pushed off its own carrier: a cone frustum
  between two caps, a sphere zone between two caps, **and a right
  prism on a TRIANGLE** — which is what rules curvature out as the
  variable.

  **REPAIRED IN FULL (#1081 PR-2a and PR-2b).** The measurement that
  forced the split: the refusing edge's two faces are BOTH outside the
  moving group, and re-anchoring alone would have shipped a WRONG BODY
  — `shell` visited each of a corner's charts in turn and transported
  it rigidly each time, accumulating `Σ dᵢ·nᵢ` where an offset body
  needs the point satisfying every `nᵢ·x = nᵢ·oᵢ + dᵢ` at once. On the
  hexagon at `t = 0.02` that lands 11.5 mm from the true corner and
  leaves 30 mm of wall where 20 mm was asked for, and no tier catches
  it. `ReanchorOffCarrier` was the gate PREVENTING that body, which is
  why it was not simply relaxed. The offsets are now SIMULTANEOUS, in
  two doors:

  - **`topo::offset_planes_together` (PR-2a)** solves an all-planar
    body's corner ONCE against every moved plane meeting it, by Cramer
    on the first well-conditioned triple, and re-derives each edge as
    the intersection of its two moved planes. The hexagon, the bevelled
    box, the kite and the triangular prism HOLLOW, the hexagon pinned to
    its closed form. Its scope is named by `TogetherNonPlanar`,
    `TogetherPartialSet` and `TogetherCorner`.
  - **`topo::offset_charts_together` (PR-2b)** takes a body of
    REVOLUTION — every surface a plane, cylinder, cone or sphere about
    one axis — and solves in the MERIDIAN half-plane, where a plane
    normal to the axis is a line, a cylinder is a line, a cone is a
    line and a sphere is a circle. A corner is one line/line or
    line/circle meeting, closed form, with every further surface
    verified against it; the azimuth is CARRIED from the seam (a
    conventional datum, D2) or solved as circle-meets-plane where one
    plane contains the axis. The sphere-zone vase, the cone frustum and
    the partial-revolve wedge HOLLOW, each pinned to its own closed
    form, and so does **the teapot's belly**, which is a sphere zone:
    **the pot is no longer squared**. The corner census that shaped
    this door is the measurement worth keeping — a full revolve's rim
    vertex is incident to exactly TWO distinct surfaces, not three, so
    the planar door's 3×3 frame does not describe it at all. Its scope
    is named by `TogetherAxialUnsupported`, `TogetherNotAxial`,
    `TogetherAxialCorner` and `TogetherAxialEdge`.

  `shell` picks the branch structurally, and everything outside both
  goes through `topo::offset_surfaces_together`, which moves every chart
  at once and derives each edge as its two moved surfaces' section and
  each corner as their root. **The honest
  boundary is a TORUS**: it is outside the axial kinds, so a pot whose
  belly bulges about a centre off the axis never reaches the door and
  keeps the C5 table's own `NeighborPairUnroutable` naming the pair —
  which is what the teapot's wall 1 pins now. Nothing in either PR
  widened `intersect::route`. A TANGENT junction refuses too, and now
  at the corner's own transversality meter rather than at a carrier
  lane: a wall meeting a sphere with no angle between them has no
  transversal corner to solve. That is a differential the SAME surface
  pair passes when it is transversal — the pot's own foot-to-belly
  junction is `cylinder ∩ sphere` and hollows.

  Two CONSUMER obligations were being left undischarged, and both are
  discharged here. **The cone's mirror nappe**: `ConeOffset`'s ratified
  header (ordinal 79) says `n₊` does NOT flip across the apex — that is
  the contract, because following the per-point chart normal would
  split the double cone instead of shifting a parameter — and states
  the consequence it puts on consumers, that a mirror-nappe face's
  material moves `−d` along its own chart normal. A `ChartMove`'s
  distance is along the chart's stored normal at the face, which
  below the apex points against `n₊`, so a face below its apex needs
  the caller's number turned over before the mint sees it;
  unturned, the frustum's cavity came back LARGER than its operand
  (0.001058 against 0.000895). **The rim LIFT** in
  `shell_open` transported a rim rather than solving it — invisible on
  a cylinder, 6.2 mm wrong on a sphere — and now takes the same
  simultaneous door with every other chart at distance zero.

  **The nappe has ONE home for the offset lane**,
  `topo::{face_nappe, group_nappe}`: the face's two extreme corner
  stations are decided (a SUM answers `Opening` for a face with corners
  on both nappes), the answer is agreed across the chart's faces, and
  both offset doors, the general door's apex-window gate and
  `ConeOffset::displacement` turn by it. A corner at the apex is on
  both nappes and decides neither, so a face that reaches its apex lies
  on its other corners' nappe. A face with corners on both sides of its
  apex, and a chart whose faces do not share a nappe, refuse
  `NappeStraddles` rather than being minted with one member's sign.

  **What that fixed was live, not latent.** The per-chart door's
  neighbouring caps refuse when the moved rim's gap `|d|·sin α` exceeds
  ε — so below `ε/sin α` the door builds, and unturned it built a
  frustum whose cavity GREW on an inward request. Above that threshold
  the same door refuses at the caps, and a neighbour that could hold
  both moved rims refuses one gate earlier at `NeighborPairUnroutable`,
  `intersect::route` having no cone×{sphere, cone, torus} row. The
  latent half of #1199 was the part above the threshold; the part below
  it was shipping.

  The #1048 corpus is byte-identical across both changes, measured with
  the dump harness rather than asserted — including the two CURVED
  fixtures that moved branches.

  The third door (`CarrierLaneUnsupported`) is out of both PRs' scope:
  its fix is the mapped-description transport family. That row was
  first recorded as "not attributable to tangency alone", and the
  ordinal-100 review SEPARATED the two variables — a dome whose centre
  is lifted clear of the wall's top is definitely NOT tangent and
  reached the identical site. That door is about the neighbour's offset
  not being a rigid translation; tangency is not its variable.

  **Why nothing caught this before:** `shell`'s acceptance corpus
  (`crates/sweep/tests/verbs_shell.rs`) is a box, a cylinder between
  two caps and a tube between two caps — every fixture inside the
  surviving class, and the class was never named. The teapot paid for
  it in shape for two waves, and no longer does.
- **`shell_open`'s rim on a solid of revolution — FIXED.** Added
  2026-08-27 with the junction row above (the teapot's second finding —
  formerly wall 2, now retired into the scene's inline assertions at
  `teapot.rs:973-1029` — plus the same test file) and repaired the same
  week. **What was wrong**: the verb
  RETURNED a body that passed tiers 1, 2 and 3 while each designated
  face carried its own cavity counterpart's boundary re-labelled as an
  interior ring — genus 1 where `topo::shell`'s docs say a cup is genus
  0, and `mesh::tessellate` refusing `Triangulation` at every δ. Not
  the `mesh::planar` sub-floor lottery of #555 (closed — see the entry
  above): swept over five wall
  thicknesses, mouth radii at two scales (41.25 mm and 46.875 mm — 14%
  apart, one cluster — and 1 m) and three chord budgets, every case
  gave the same two wrong numbers, the simplest fixture (a cylindrical
  drum) included. A BOX opened at its top was always correct.

  **The class, as the review re-scoped it**: *a designated face whose
  cavity counterpart's boundary cannot become an interior-disjoint RING
  of it*. "An extrusion's cap is ONE face, a full revolve's is TWO
  half-discs sharing a chart" was FALSE as the mechanism — a revolved
  TUBE's mouth chart is ONE face and was wrong too (rings 1, genus 2),
  and a PARTIAL revolve's cap is one face and does touch the axis.

  **What the fix turned out to be, and it is not a ring placement.**
  Both failure shapes are the REVOLVE's seam arriving inside the
  designated chart: an axis-touching cap is two half-discs meeting at
  an axis apex, so the counterpart's boundary is a D-loop reaching that
  same apex and running back along the outer loop's own seam legs; an
  annular cap is ONE face SLIT along a radial edge its loop walks
  twice, so the counterpart's boundary runs along that slit. Neither is
  a fact about the mouth. `shell_open` now reduces both charts to one
  face carrying disjoint cycles before the glue — `kef`, `kev`, `kemr`,
  no new machinery — after which the counterpart's boundary IS strictly
  inside. The axis-touching mouth comes back as ONE annular rim (one
  ring, genus 0, meshing, closed-form volume); the ANNULAR mouth comes
  back as TWO DISJOINT ANNULI, the face SPLIT the first reading said
  `kfmrh` could not express — built with `mfkrh` promoting the
  counterpart's hole to its own rim face before the glue and
  `ring_move` handing it the designated face's matching hole after.
  What is still refused, typed and naming the shape, is
  `ShellError::OpenFaceRimNotExpressible`: a chart whose faces are not
  one region, a counterpart boundary that still meets the designated
  face's, or more than one hole to pair (the pairing this door derives
  is single-hole; a two-holed designation refuses rather than guesses).

  **The invariant is now stated at rest**, which is what turns the
  class loud wherever it is minted: tier 3's check 9
  (`ValidationError::RingMeetsOuter`) refuses a ring that meets its
  face's own outer loop, in five arms — vertex-on-vertex,
  vertex-on-edge-interior (a vertex of either loop on an edge of the
  other, inside that edge's trim on a line and an arc alike),
  edge-along-edge, and, on a planar face, the
  two loops crossing or touching at a point: two whole circles decided
  by centre distance against the radii's sum and difference, and every
  other `Line`/`Circle` edge pair by its carriers' closed-form meeting
  points tested against both trims. Compared by POSITION,
  not by key: the shapes it catches are minted by surgeries that copy a
  boundary. Key-shared pairs are decided too and carry no exemption —
  tier 1 has no pass that refuses a face's outer loop and its own ring
  sharing a vertex or edge key, so an exemption there would leave the
  umbrella pinch unnetted. Every margin **escalates typed**
  (`ValidationError::RingContactEscalated`) rather than reading as
  "disjoint"; the shell verb's own precondition escalates the same way
  and never proceeds to build.

  **The same arms run between every two rings of a face**
  (`ValidationError::RingMeetsRing`, escalating as
  `ValidationError::RingPairContactEscalated`, each naming both
  rings): a pinch is one vertex per cone, so two loops of one face
  meeting is a crossing wherever it happens. The shell verb's
  precondition compares the new ring with the host's outer loop only,
  so a host ring the new one touches is refused by this check at the
  verb's closing validate, untyped by the verb
  (`work/shell/shell-glue-precondition-skips-the-hosts-existing-rings.md`).

  **What check 9's contact arms do NOT match, enumerated** (an unstated
  blind spot is an unverified claim): `Ellipse`, `Spiric` and NURBS
  carriers in the locus and meeting-point arms, whose endpoints the
  vertex arm still covers; and the meeting-point arms on a face that
  is not planar.

  **The other half of the same sentence is stated at rest too**: a ring
  is a hole *strictly inside* the region its face trims, so a ring that
  stands clear of its outer loop and yet lies OUTSIDE it is refused by
  name as well (`ValidationError::RingOutsideOuter`, carrying the face,
  the ring and the ring vertex the walk placed outside). That is the
  statement an inverted host/guest pick at the rim glue falsifies. The
  instrument is the in-plane parity walk that reads each outer edge on
  its own carrier (`contain::loop_placement`, the face door's reading of one loop: a
  line as its segment, a circle or ellipse arc on its conic inside its
  window) over the ring's vertices, so its region is the loop's region
  on every outer loop of lines and arcs — a polygon, one circle's disc
  (the annular rim of every shelled vessel of revolution), a slot, a
  D-shaped cap whose arc bows past its chord, a half-disc. A pair no
  query could place is reported (`ValidationError::RingNestingUndecided`)
  rather than read as nested — the same escalate-never-guess direction
  the contact arms take.

  **What the nesting half does NOT match, in the same shape**: any face
  on a non-planar surface. On a plane, an outer loop carrying a
  `Spiric` or NURBS edge is read piece by piece on that edge's carrier;
  a ring no vertex of which those pieces place (the edge's reading ran
  out of depth or pieces first) is reported `RingNestingUndecided`,
  never `RingOutsideOuter`, since answering `Out` from a region that is
  not the loop's would refuse valid bodies. And inside the gate: the nesting arm reads every vertex of the ring, so
  a ring with a vertex on each side of its outer loop is
  `RingOutsideOuter`, and one on the outer loop at every vertex is
  `RingMeetsOuter`. A ring arc bowing past the outer loop between
  inside vertices is a `RingMeetsOuter` wherever both loops carry only
  `Line` and `Circle` edges; where an edge is an `Ellipse`, `Spiric` or
  NURBS carrier that crossing passes (a vertex standing on a vertex is
  still seen; why the nesting arm does not answer a crossing itself:
  `validate::ring_side`'s doc).

  **Two rings are read against each other the same way**: on every
  pair of rings of a planar face the contact arms clear, each ring's
  vertices are read against the other's region by the same instrument,
  and a vertex of one inside the other is refused
  (`ValidationError::RingInsideRing`, naming both rings and the
  vertex), since the face covers neither hole; a pair neither reading
  decides, where a query refused, is
  `ValidationError::RingPairNestingUndecided`. A lone-vertex ring is
  read as its one vertex: on another ring, inside it, or on another
  lone vertex's point, it is refused. A ring that is one whole-turn
  circle on one vertex is a loop the walk refuses, so a ring whose box
  meets it is undecided unless a vertex places the pair.

  **Why nothing caught it, and the transferable lesson.** Not "the rim
  lift never had a consumer": `offd2_r1_probes::probe_opened_vessel_cup`
  already opened a revolved vessel through this very path and blessed
  it, checking only the things that were right — tier 3, the shell
  count, the volume — and never the rings, the genus or the mesh. A
  probe that checks only what is right is not evidence about what is
  wrong. That row now checks all three. Fixtures:
  `crates/sweep/tests/verbs_shell.rs` (both rim shapes and the
  validator's planted red, built through the public doors the verb used
  to compose), `demos/tour/tests/verbs_teapot.rs` (the sweep, flipped)
  and the two review probe suites beside it. Consequence for the demo:
  **the teapot ships OPENED**, and leaves as STEP as one shell.
- **A hollow ring leaves as STEP and comes back.** The one-call
  hollow ring SHIPPED (VERBS-RING retired `FullRevolveHoles`: a full
  revolve of a holed profile builds the multi-shell solid through the
  shared void-insertion door — the register's old defect row here),
  and the STEP writer writes its cavity as the void it is: one
  `BREP_WITH_VOIDS`, the cavity an `ORIENTED_CLOSED_SHELL(.F.)`, which
  the importer reads back into one solid with the same shell roles.
  This ring, the full-period `tube_along_arc_hollow` shell and the
  hollow bodies the tour builds with `shell` do the same, and the tour
  round-trips each of them (klein's wall 6, retired; the `ring`,
  `hollowtorus`, `torusvessel`, `fivewall` and `teapot` scenes). A
  cavity is no refusal of its own any more, but its walls' curves still
  have to export: a cavity whose torus wall meets a cap in a spiric
  edge refuses `UnsupportedCurve` ("spiric: export tolerance not met")
  at the kernel's ε (`sweep/tests/spiric_rim.rs`,
  `the_census_refusals_through_public_doors`).
- **The PATHS lattice has no tangent straight leg to an anchor.**
  After a declared-tangent joint off an arc, the only straight
  continuation is `.line(len)` — `.to(anchor)` belongs to a fillet's
  arrival side — so a G1 line following an arc is placed by LENGTH and
  its far end is derived. The Klein bottle's inner tube wall is placed
  that way, and the revolve then reconstructs its cylinder radius from
  the swept endpoints: two walls that are geometrically the same
  cylinder come out with radii differing by tens of ulps. Same drift
  class the `tube_along_arc` door was built to retire, met from the
  profile side.
- **Geometric edge selection is document-layer only — RETIRED by
  SEAT-2 (VERB-SEAT-DESIGN §1).** The kernel query seat exists:
  `topo::query` carries the whole-body materializers
  (`all_edges`/`all_faces`, deterministic arena order), the EXACT
  kind predicates (`edge_carrier_matches`, `face_surface_matches`,
  `edge_adjacent_matches`) and the DECIDED datum-distance door
  (`pose_distance_sign`, the `SelectionRead::PlaneDistance` funnel), so "the
  cone×cylinder corners" on a body built by calling `revolve`
  directly is the materializer filtered by the adjacent-kind
  predicate (`klein::corner_edges` is that filter now — no arena
  back-pointer walk, no second implementation), and the document
  layer's `select_where` runs the same predicates over its name
  table.
- **There is no contact detection.** A boolean glues every carrier
  pair its margins decide one (plane, sphere, cylinder, torus) and
  records it (D10), so no consumer needs a detector or a declaration.

## The standing frontier

The kernel's standing frontier entries, moved here from `docs/DESIGN.md`
(its D1 at commit `95c77e152a`, cited elsewhere as "frontier (c)" through
"frontier (f)"; (a) composition surgery, (b) the SSI generic-`T` lift
and (e) the NURBS extent test are discharged, the last since a NURBS
face's pairs on the containment fallback are the section pass's, as a
torus's are). Each refuses typed with a message naming its blocker
(DESIGN [failure.taxonomy], row 2); the tracker schedules them.

- **(c) the oblique analytic-chart classes** — a carrier with no
  closed-form image on an analytic chart (a spline carrier, a sphere's
  general circle) stores its projected image (C4), so the
  oblique-trihedron octant faces store their rows; a torus's
  Villarceau circle and a cone's tilted section mint their exact image
  (`Pcurve::FocalSection`), and a circle not shown off a cone or torus
  that is none of its circles, or whose class reading is in band, has
  no general lane yet and refuses lever-only "not yet"
  (`NoGeneralLane`, `PcurveCheck::ChartClass`; unit E4 in
  `work/pcert/plan.md`), as does a line or ellipse whose class reading
  is in band (unit E2); a spiric on its torus's mirror through the
  cutting plane mints the wall image with its azimuth sign opposed
  (`SpiricImage::Wall`, tagged `WallTorus::Mirror`). C4's exemption
  excuses no class; a face whose class has no general lane yet is
  refused typed rather than left uncached, and a face is left uncached
  only at a scalar with no fitted door.
- **(d) cyl×sphere germ chords** — a fitted carrier's chart image
  exists as `Pcurve::Projected` and certifies at rest, and a chord takes
  its arc from the germs it joins, reading no window; what is missing
  is the C5 table's cyl×sphere arm for the chord's carrier
  (`chord_join::section_case` has no curved×curved arm) and a frame for
  the germs' rotational-sense test (`boolean::join::pair_section_frame`).
  Every cone pair but plane × cone, and every torus pair, refuses at the
  join alongside it.
- **(f) the canal-surface general blend** — an approximating surface
  for fillet chains whose rolling-ball spine is neither a line nor a
  circle (`BlendError::SpineUnsupported`). Parked, not scheduled: no
  acceptance shape consumes it, and building reviewed machinery with
  no caller is the dead-code pattern. It re-opens with its first
  consumer (variable-radius fillets).

Unlettered standing entries: reflex-corner tilted crossings; the torus `Rest`
lane (#968) and full-period walls in the cylindrical `Rest` lane
(#1415, #1416); the coincident-plane classes beyond the
structural/anchored repertoire, where the anchor-exhaustion arm is
load-bearing rather than unreachable. Two latent-and-loud limitations
are recorded so they are not rediscovered as bugs: a meridian-tangent
circle is in-lane but uncertifiable (no constructor mints one), and
genuinely-oblique trihedral corners build through tiers 1–2 and report
`VolumeUncomputable` — a gap in the props inventory (no sphere-face
quadrature lane), not in the body.

- **Curved booleans: which arms are wired** (the per-arm list DESIGN `[topology]`'s frontier points to). A face kind with
  no arm refuses typed `CurvedBooleanUnsupported` /
  `CurvedPairUnsupported` naming the pair, never falling through to a
  containment verdict a curved boundary can defeat. The wired germ join
  arms are a plane against a plane, cylinder, sphere or cone, and two
  spheres or two parallel cylinders along their radical plane
  (`boolean::join`'s dispatch); where a plane cuts a cone in a parabola
  or a hyperbola, the section's arcs are rational-quadratic NURBS the
  Boolean has no crossing layer for, and that pair refuses naming the
  conic. Cone and torus operands answer where their face
  pairs are certified with no event on them; every other curved pair
  with an event on it refuses typed at its section frame or at the
  join. On the containment fallback a NURBS face's pairs answer, as a
  cone's or a torus's do, where the section certificate clears them.
