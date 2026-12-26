---
id: declared-cusps-second-order-wedge-arm
kind: issue
title: Implementation - declared cusps, the second-order wedge arm (#131 ruling)
status: closed
closed: 2026-11-29
opened: 2026-08-23
refs: [131, 1423, 1439]
priority: P1
cost: M
---

## From GitHub issue 941

Opened 2026-08-23; 1 comment.

#131 is ruled (with Ev, 2026-08-23), and its text was re-worded by Ev's PR 3317 and by the D10 alignment Ev ratified in #3990 (see the re-read below). As it stands (`crates/topo/README.md`, tier 3): the material wedge lies in (0, 2π) at every edge, and its ends, wedge = 0 (a cusp) and wedge = 2π (a knife slit, an isolated cusp's `revert` image, legal together or not at all), "are legal iff the tangency is **jet-determinate**: quadratic transverse separation with κ_rel bounded away from zero — `TangentIntersection`'s own margin". The ends are derived from the body as the π seam is. "A tangency is constructed (the profile's cusp joint, a tangency construction, [coincidence]) or decided Zero by its margin where an op meets it, and a tangency decided from values is recorded and checked by the `unproven-coincidence` lint like any coincidence. In-band κ_rel escalates; osculation refuses (`LaminaWedge`)." The arm admits no laminae, and where more than two sheets meet on a line the material decides the edges (a doubled cusp is two coincident distinct edges, each classifying separately). This issue was the implementation door the ruling named.

Inventory, roughly in dependency order:

1. **The material-side wedge check** (the named deferral in `crates/topo/src/validate.rs`, "what tier 3 does NOT yet check"). Today's dihedral pass is unsigned — wedge 0, 2π, and the legal π all classify `Smooth` (`crates/geom-brep/src/dihedral.rs`, `DihedralClass::{Transverse, Smooth}`), so the ratified invariant has no enforcement at all. Build the edge-local material pairing and implement the full verdict table: transverse with θ = ε/r margin legal; π legal (smooth seam); 0/2π legal iff declared + κ_rel margin; osculation escalates; undeclared refuses; lamina (conformal patch) refuses. Revert symmetry is a test obligation: `revert` maps a valid declared-cusp body to a valid declared-slit body, bit-faithfully.
2. **The authoring door** (PATHS): a cusp analogue of `.tangent()` that authors the reverse-tangent junction exactly and emits the declaration; retire `PathError::JunctionCusp`'s "there is no declaration door for cusps" text (pinned by `crates/profile/tests/path_property.rs::turn_pi_refuses_as_cusp_naming_the_absent_declaration_door`) in favor of naming the verb. The profile *data* gate already accepts declared carrier-tangent cusp joints (`judge_joints` is direction-agnostic; `crates/profile/tests/declared_tangency.rs`), so only the algebra needs the verb.
3. **Boolean routing**: the curved crossing layer today returns byte-identical `CurvedPierceUnsupported` errors for an exact kiss and a 25% interpenetration (`boolean/reduce.rs`, the `bool_conic_curved_clearance` arm collapses `Zero | Negative`). When that layer lands, definite-tangent must route to the declaration ladder (declared ⇒ build the cusp/slit edge from the closed-form locus; undeclared ⇒ the undeclared-tangency refusal), never to the pierce frontier. The locus side already exists: `cylinder_cylinder_section` returns the exact `TangentLine`, and `tangent_locus` (M9-2) certifies the parallel-cylinder kiss.
4. **M9-3 emission**: the join-lane spec admits `Rest` + `Tangent` declarations but only reconciles the wedge-π tube chain; a declared-`Tangent` join whose result carries material on one side of the locus emits a wedge-0/2π edge under this ruling (or the F2 doubled form). The spec needs that arm before `Tangent` joins ship.
5. **Consumer sweep**: every wedge-conditioned consumer names its wedge-0/2π answer or refuses typed at the consumer — fillet/chamfer (a knife edge is unfilletable at any radius), offset/shell, mesh (normal conditioning and sizing at the cusp band — anisotropic-sliver territory), boolean sector classification, export. Typed refusal is an acceptable first answer everywhere; silence is not.

No urgency; sequencing naturally follows M9-3's resumption (item 3/4) with items 1–2 independent of it.

## Comments

**2026-09-01** — comment:

(S-MATE orchestrator) Items 1–2 LANDED (PR #1423, merged): tier 3 enforces the ratified verdict table (transverse / π / declared-0-2π with κ_rel jet-determinacy / lamina / in-band escalation; revert involution bit-checked) and PATHS has the `.cusp()` door (bit-exact ray negation, pinned). Two corpus residuals moved en route: the "lone face flip certifies GREEN" rows in step-export are now honest `LaminaWedge` catches — one genuinely zero-volume, one an orientation defect the message now distinguishes. The issue stays OPEN for the remaining inventory, routed at this merge:

- **Item 3 (boolean routing — definite-tangent to the declaration ladder)**: VERBS' curved-crossing ground; their register when the crossing layer's tangency work resumes.
- **Item 4 (M9-3 join-lane emission)**: the `m9_3_zip` tube-chain row is now a LIVE two-sided witness (undeclared refuses / hand-declared validates) — whoever resumes the join lane inherits it as the red-first for the emission arm.
- **Item 5 (consumer sweep — fillet/chamfer, offset/shell, mesh, sector, export)**: multi-program; typed-refusal-first is the ruling's own acceptable answer, and the reachability list in PR #1423's body says which consumers a built cusp solid can reach today.
- **Two additional handoffs from the unit** (PR body's numbered entries): sweep-side declaration emission (the extrude/revolve doors do not yet emit the profile joint's declaration onto the minted body — the reason the zip row hand-declares), and the two `docs/predicate-dimension-audit.md` rows for the new predicates.

Also filed from the dual review: issue 1439 (the lever-arm fold's consolidation class).

---
_Generated by [Claude Code](https://claude.ai/code)_

## Home

S-MATE's `keep_out` names this issue's remaining halves — the boolean-routing and M9-3 emission arms — as VERBS' ground, and VERBS' charter carries Wave 2's curved boolean breadth.

**VERBS closed** (exit walk ratified, PR #1793); re-homed to
`work/issues/` awaiting an owner.

**Adopted by CURVED** at its opening for dispatch (2026-09-04, Ev's
in-chat direction): the plan's lane that carries this item is in
`work/curved/plan.md`.

## Evidence from the wedge-end door audit (2026-09-28)

From `work/gather/every-op-that-can-mint-a-wedge-end-refuses-an-undeclared-one.md`,
executed on its branch. Item 3 is now where the boolean's wedge-end
door has to go: since PR 3362, tier 3 passes a jet-determinate cusp
nobody declared, so the refusal has to be the op's.

- **An external kiss is not this arm's.** Two unit cylinders kissing
  externally (`(0,0)` and `(2,0)`) leave no junction under any op: C7
  (`crates/topo/README.md`) reads them as two solids touching along the
  ruling, and every op answers since PR 4781
  (`wedge_end_doors::two_discs_kissing_externally_touch_at_every_op`,
  `verbs_cylcyl_r1_review_probes::externally_tangent_walls_touch_at_every_op`).
  A box whose edge lies on a cylinder's ruling, the two edges coincident
  end to end, answers the same; staggered, it refuses
  `CurvedBooleanUnsupported`
  (`work/contacthold/a-same-side-slab-past-the-round-stops-at-curved-boolean-unsupported.md`).
- **An internal kiss has no declaration.** A subtract of an internally
  tangent cylinder (`(0,1) r 1` out of `(0,2) r 2`) would leave the
  profile's lune as a solid. Declared `Tangent` on each of the four
  side-face pairs, it refuses `ContactContradicted` every time: the
  C4 `Tangent` table's opposed-senses test admits external kisses
  only. When item 3 lands, the boolean form of a crescent has no
  declaration to route through. The profile's `.cusp()` is its only
  author.
- The rows that would build a wedge end are pinned in
  `crates/sweep/tests/wedge_end_doors.rs`
  (`a_boolean_that_would_kiss_a_curved_face_refuses_typed_at_the_op`):
  the internal kiss's subtract and a plane cutter tangent to a hole
  wall. That row names the frontier's refusal kinds, so it goes red
  when this item lands.

## Note from CLEAVE (2026-10-03): the interior-locus case is this arm's, and is live

CLEAVE's designer pair on `work/cleave/tier-3-passes-a-curved-wall-touching-a-plane-face-interior-along-a-line.md` converged that a declared `Tangent` union whose locus is interior to a face (a rod resting on a plate along a ruling) is item 4's doubled form — two coincident distinct wedge-2π slit edges, one shell, no record — and that the two-row answer DEV-1 shipped deviates from it. Reachable today through two public unions (declared rest, then a bridge) to a one-shell body with an edgeless contact that every at-rest gate passes. Measured: the zero-area two-edge ring the doubled form puts on a plane face passes every validator today; the owed consumer arm is `sector_shape` (a ~2π sector between two distinct coincident edges) and split's reduce / the boolean's sectors through it. Restore the C7 sentence `585b3422f` dropped. CLEAVE lands the interim typed refusal (`cleave/tangent-interior-refuse`); the arm stays here.

## Re-pointed from the D10 hold (2026-10-08)

Waits on `intent-stage4-is-built`, not on the whole program: its open items route a definite tangency to the declaration ladder (a Tangent declaration, a stored tangent-joint flag); both retire at stage 4. (INTENT's re-homing of the parked rows, `work/intent/log.md`.)

## Re-pointed by stage 4 G (`tangent-joints-are-derived`)

G retired the stored tangent-joint flag: a profile's cusp joint is now
constructed (`.cusp()`) or decided Zero from its carriers and recorded
as `Relation::Tangent { aligned: false }`, and a raw-authored cusp
builds the same strut (`sweep/tests/a_swept_cusp_is_legal_at_rest.rs`,
`a_raw_authored_cusp_is_legal_like_the_door`). What is left is the
boolean's half (items 3 and 4: a Tangent declaration routing a definite
tangency), which waits on stage 4 E (`booleans-glue-on-zero`).

## Released by stage 4 F (2026-10-11)

Stage 4 F (`declared-pairs-retire`) retired every boolean declaration: no author can declare a pair, the glue is what the margins decide, and the declare offer, the flush detector and the carried declarations are gone. What this row waited on has fired; re-read it against that tree.

## Parked on INTENT stage 4 (2026-10-12)

This row acts on declared contacts: a declared `Seam` / `Rest` pair, or a declared tangency. D10's stage 4 retires the declared pairs, the undeclared refusals and the stored tangent-joint flags, so widening it now would widen a path D10 is removing. It is parked on `intent-stage4-is-built` and is re-read against the built code when that row closes (TANG orchestrator).

## The D10 hold has lifted (2026-11-03)

`intent-stage4-is-built` closed on 2026-10-24, and INTENT closed on
2026-10-30 with D10's umbrella row (#6103,
`docs/doc-ledger/intent-leaves-the-tracker.md`), so the parking above
no longer stands. Dispatchable: the first step is the re-read against
the built code that the section above names.

## Re-read against main (2026-11-29)

Main is `20dc54cd70`. Probes were a throwaway suite beside
`crates/sweep/tests/wedge_end_doors.rs` at the default ε; it was not
committed, and the source is kept off-tree in the TANG lane's scratch.
In summary, items 3 and 4 no longer live here, and item 5 is answered
apart from its pins. The pins landed in the same PR, which closed the
row (see Closed, below).

### The premise: what "declared" means after D10

The ruling's text is no longer the one this row quotes, and D10 does not
contradict the current text. Ev has already re-worded it twice:

1. `1b2f1848b6` (Ratify #131, 2026-08-23) wrote "legal iff the tangency
   is **declared** (the C7 `Tangent` vocabulary) and jet-determinate"
   and "undeclared cusps refuse, forever". This is the text quoted at the
   top of this row.
2. `2ae9699791` (Ev, PR 3317, 2026-09-28) made legality derived at rest,
   from jet-determinacy alone, with the shared edge as the structural
   record. It moved "declared" to where the tangency is created (the
   profile's cusp joint, a boolean's C7 `Tangent` operand declaration),
   and added that an op which could mint a wedge end its inputs never
   declared owns the refusal.
3. `95cd6495dd` (the D10 alignment, which rode PR #3990, merged by Ev
   2026-10-03 as "Ev ratified #3990") replaced that sentence with: "A
   tangency is constructed (the profile's cusp joint, a tangency
   construction, [coincidence]) or decided Zero by its margin where an
   op meets it, and a tangency decided from values is recorded and
   checked by the `unproven-coincidence` lint like any coincidence."
   The op-owns-the-refusal clause went with it. `56851aa0cf` moved the
   text verbatim to `crates/topo/README.md`'s tier 3.

So the stale text is this row's quote and the prose that inherited it,
not the ruling:

- this row's opening paragraph and the "undeclared ⇒ refusal" half of
  item 3;
- `wedge_end_doors.rs`'s module doc ("the curved boolean's refusals of
  an undeclared kiss", "the op that could mint it owns that refusal"),
  its split section banner ("no declaration channel, so every minted
  wedge end refuses") and the knife-edge row's "nothing declared it";
- the `topo` README's Open line "The glued-cusp wedge-0/2π arm is
  defined, unbuilt (941)", which cites this row for an arm whose
  remaining unbuilt part is the material-crescent form below.

**The question for the orchestrator** is not about the ruling's
wording. It is whether the refusals that were built on the retired
clause stand as policy or are unbuilt arms. The split refusing a plane
tangent to a hole wall (`KnifeEdge`) and the boolean refusing a kiss
were written as "the op owns the refusal of an undeclared wedge end".
Under the current text a tangency decided Zero where an op meets it
licenses the edge, with a record and the lint. The options:

- **(a)** Read the current text as it stands. Those refusals are then
  unbuilt arms, owed by the material-crescent rows below. The stale prose
  above is a chore, and the question is not `[ev]`.
- **(b)** Read "decided Zero where an op meets it" as not licensing an op
  to mint a wedge end from a decided tangency, so a cusp at rest is legal
  only where it was constructed. That would restore what #3990 removed,
  which is a change to ratified text and an `[ev]` question.
- **(c)** As (a), but ask Ev to confirm that #3990 meant to drop
  PR 3317's clause. That is a cheap `[ev]` check rather than a fork.

On the provenance, (a) needs nothing from Ev.

**Ruled (a)** by the TANG orchestrator, 2026-11-29, on the provenance
above: the tier-3 text Ev ratified in #3990 stands as written. The
refusals built on the clause #3990 dropped (the split's `KnifeEdge` on a
plane tangent to a hole wall, the boolean's kiss refusals) are unbuilt
arms owed by the material-crescent rows, not policy. The stale prose
listed above was re-worded in this row's PR to follow that reading.

### Item 3, boolean routing: moved

- **The declaration ladder is gone.** The glue door
  (`boolean/glue.rs` `decided_glue`) glues a tangent pair `Tangent` on
  the witness lane's margin, declared or not. `bool_conic_curved_clearance`
  is retired; only test docs name it.
- **Interpenetration is no longer pierce-blocked.** The row's
  "byte-identical with a 25% interpenetration" half is gone. Measured
  for the fat `(0, 2) r 2` disc and the thin `(0, 1) r 1` disc, at every
  op in both orders:
  - with a 25% interpenetration (thin about `(0, 0.75)`), flush or
    protruding, every op builds tier-3 valid;
  - a clearance builds the same way;
  - the exact kiss refuses `CurvedPierceUnsupported` ("an edge of the
    first operand touches or crosses a curved face …"), whether flush,
    protruding or only the low cap protruding. So a definite tangency
    still reaches the pierce frontier, which is what item 3 said must
    not happen.

  This is pose-dependent. With both rims' vertices on the kiss line
  (`a_nested_aligned_touch_answers_every_op_but_its_crescent`'s fat `(0, 0) r 2` and thin
  `(1, 0) r 1`) every op builds. That vertex-free pierce refusal is
  `a-cylinder-through-a-hole-tangent-along-a-ruling-with-no-vertex-there-refuses-curved-pierce`
  (TANG, which already holds BAND's external-pair evidence). This
  internal pose is one more witness for it.
- **The vertex-on-line pose builds the wrong form.** `fat ∖ thin` keeps
  each operand's own π seam on the line (`SmoothUnderdetermined`) and
  adds an edge–edge record, which is the void-crescent pairing, although
  its crescents are material. Tiers 3 and 3′ both pass it. Filed as
  `a-nested-internal-kiss-subtracts-as-two-pi-seams-and-a-record-where-its-crescents-are-material`
  (TANG, P2, M).
- **The form the routing owes.** The material-crescent form (two
  coincident cusp edges, Ev's `[ev]` PR 5395) is
  `a-material-crescent-tangent-line-builds-two-coincident-cusp-edges`.
  Its interim refusal is
  `a-material-crescent-face-face-record-refuses-typed-at-the-op-and-the-carry`.
- The split's knife-edge refusal
  (`a_split_tangent_to_a_hole_wall_refuses_the_knife_edge_it_would_mint`)
  and `plate ∖ cutter`'s `EdgeInFace { gap: Tangent }`
  (`a_plane_tangent_to_a_hole_answers_every_op`) are both that same
  material-crescent line. Under premise (a) they are unbuilt arms of
  that row.

### Item 4, M9-3 join emission: done for line loci, moved for circles

- **Line loci are built.** A wedge-2π rim builds through the union with
  no declaration: `m9_3_zip::kissing_rounds_rim_unions_and_carries_the_tangent_intersection`
  produces one fused rim edge, `TangentIntersection`, marked `Tangent`,
  tier-3 valid, with additive volume. C7 records the wedge-0 junction
  along a line locus as built through the ON-edge lane.
- **`BooleanError::RimCuspArmUnbuilt` is raised nowhere**, as its own
  doc says. Its per-op row
  (`a-touch-only-rim-with-no-derivable-locus-refuses-every-op-as-a-cusp`)
  was retired as obsolete (`docs/doc-ledger/contacthold-leaves-the-tracker.md`).
- **Circle loci** (the coaxial kiss) are `dev1-cylinder-sphere-circle-locus-arm`.
  That row's `blocked_on: [declared-cusps-second-order-wedge-arm]`
  names item 3, whose live remainder is now the two material-crescent
  rows and the vertex-free pierce row, none of them a circle arm. The
  same PR unparked it: `open`, with no `blocked_on`.
- **The doubled form** has the same home as item 3's.

### CLEAVE's interior-locus note: superseded

A rod resting on a plate along a ruling is a void-crescent pinch. Ev's
PR 5395 (`f3f31126d2`, on main) made that a record, never a junction.
It builds and is pinned:
`face_face_touch::a_rod_on_a_plate_records_its_touch_and_a_bridge_lands_it`,
and `a_bridged_rods_unrecorded_tangent_line_refuses_and_its_carried_record_passes`.
So the two-slit-edge reading and the `sector_shape` arm CLEAVE asked
for are retired. The material-crescent case is the row above.

### The door audit's internal-kiss note: dissolved

The note said the C4 `Tangent` table admits external kisses only, so a
crescent has no declaration to route through. With no declarations,
there is nothing to route. The glued nested touch answers every op
where it has vertices on the line (though see the filed row), and
refuses at the pierce frontier where it has none.

### Item 5, consumer sweep: answered, unpinned

Every consumer was measured on the extruded `.cusp()` lune (wedge 0)
and its hole form (wedge 2π):

- **fillet** builds tier-3 valid, and **chamfer** refuses typed
  `ChamferArmUnsupported` on the strut. Pinned:
  `wedge_end_doors::the_chamfer_refuses_a_cusp_or_slit_strut_typed_and_the_fillet_builds_it`
  and `a_knife_edge_fillet_builds_where_its_ball_is_defined`.
- **shell** refuses `ShellError::Face` at both thicknesses. Pinned. The
  refusal is typed but not wedge-specific.
- **offset** (`topo::replace_faces_offset`, ±0.05): moving one wall
  refuses `EdgeSection { verdict: Tangent }` on the cusp/slit strut, and
  moving all the walls refuses `GroupChartsDiffer`. Typed. Pinned
  (either wall, both signs):
  `wedge_end_doors::offsetting_a_cusp_wall_refuses_the_tangent_section_at_the_strut`.
- **mesh** (`mesh::tessellate` at 5e-3): both bodies mesh and pass
  `check_mesh`. Mass properties agree with the closed form: the lune is
  3π/2, and the hole plate is 24 − 3π/2. Pinned:
  `wedge_end_doors::a_cusp_body_meshes_and_measures_its_closed_form`.
- **boolean sector classification**: a box straddling the cusp line
  (`z ∈ [0.25, 0.75]`) and one through it build tier-3 valid at
  ∪, ∖ and ∩. The volumes are consistent, for example lune ∪ box =
  lune + 0.5 − (lune ∩ box). Pinned, with the cusp's and the slit's ∩
  summing to the box and the strut's `Tangent` pieces counted on the
  line: `wedge_end_doors::a_box_over_the_cusp_line_answers_every_op`.
- **split** across the cusp cuts clean
  (`a_split_through_the_hole_or_across_a_declared_cusp_still_cuts`).
- **export/import** round-trips (`step-import` `cusp_round_trip`).
- **measure**: `editor-core` `m10_2_measure`'s cusp rows.

No consumer is silent.

**Mesh quality in the cusp band**, measured with a throwaway probe. The
aspect is the longest edge over the altitude onto it, normalised so an
equilateral triangle is 1; the band holds triangles whose centroid lies
within 0.2 of the cusp line `x = y = 0`:

| body | chordal | band: worst aspect, min angle | whole body |
|---|---|---|---|
| cusp | 5e-3 | 40.4, 1.71° | 40.4, 1.71° |
| cusp | 1e-3 | 102.1, 0.70° | 102.1, 0.70° |
| slit | 5e-3 | 17.6, 5.63° | 34.3, 1.57° |
| slit | 1e-3 | 39.7, 2.50° | 63.0, 0.82° |

On the cusp body the worst triangle is in the cusp band, and it gets
thinner as the chordal tightens. No row is filed: mesh states no shape
bar (`FacePatch::triangles`, "Shape is not otherwise promised: a
triangle may be thin"; `ASPECT_CAP` is a NURBS split heuristic, "not a
promise about triangle shape", `crates/mesh/README.md`).

### Sweep and blind spot

The rows were found by grepping `work/` for `cusp`, `crescent`, `kiss`,
`wedge-0`, `knife` and this row's id, and the consumers by grepping
`crates/*/tests` for `lune` and `.cusp()`. The blind spot is a consumer
that reaches a cusp body only through a document (the editor-core
recipe and op doors other than measure), plus the python and viewer
layers. Those were not probed.

## Closed (2026-11-29)

Nothing is left on this row. Items 1 and 2 landed in PR #1423. Items 3
and 4 live on the rows named in the re-read:
`a-material-crescent-tangent-line-builds-two-coincident-cusp-edges`,
its interim refusal row,
`a-cylinder-through-a-hole-tangent-along-a-ruling-with-no-vertex-there-refuses-curved-pierce`,
`a-nested-internal-kiss-subtracts-as-two-pi-seams-and-a-record-where-its-crescents-are-material`
and `dev1-cylinder-sphere-circle-locus-arm`, which was unparked in the
same PR. Item 5 is answered and pinned, and its mesh-quality question
is measured above with no bar to fail. The premise question was ruled
(a).
