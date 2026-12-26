# designer-1 report: selecting edges by how their faces meet

## Recommendation (likely)

**Build it, as one set-valued atom that reads the kernel's existing whole-edge verdict and decides nothing of its own.** An author can say which of five ways an edge's two faces meet, by the material wedge θ around the edge:

| Class | θ | What it is |
|---|---|---|
| Cusp | 0 | tangent, outward normals opposed, material thins to the edge |
| Convex | (0, π) | a crease with less than a half turn of material |
| Smooth | π | tangent, normals aligned |
| Concave | (π, 2π) | a crease with more than a half turn of material |
| Slit | 2π | tangent, normals opposed, void thins to the edge |

The atom takes a set of these, as the kind atoms and `FaceLean` do. "The creases" is {Convex, Concave}; "everything a fillet would act on" is everything but Smooth.

**The reason.** How an edge's faces meet is already a fact of the whole edge that every kernel reader asks of one reader (`topo::edge_wedge`: tier 3's check 4, the blend battery, loop joints, the split finish). DESIGN `[topology.conventions]` now ends edges so that each has exactly one answer, and Ev accepted "'Select the convex edges' needs an answer for each edge" as a reason for that rule (PR 10571). The author is the one reader of an edge who cannot ask. That gap, not a missing "sharp" filter, is what the three rows are evidence of.

## Premise check (corrections first)

1. **The filed demand is weaker than the rows say.** Since PR 6344 the blend leaves a requested smooth edge as the identity, silently (Ev's ruling there).
   - `demos/tour/src/rocker.rs` (`crease_narration`) now asserts that filleting all 8 described edges gives the same body as filleting the 2 creases.
   - The snowman's `(Sphere, Sphere)` set also fillets correctly (`adjacent-kinds…` row, "Measured at the document door").
   - So no demo's *body* needs the atom today. The 2026-12-23 P1 reason, "two demos already want it and work round it", holds only for the selection as a value.
2. **What still breaks without it** (reasoned from the code, not run):
   - **The stored selection is not what the author meant.** A selection is answered once and kept (SELECT-DESIGN preamble). The rocker's fillet stores 8 names for "the keyhole's creases". If a later edit makes an outline seam stop being tangent, that edge is rounded by a fillet written for the keyhole, with no refusal. The verb's identity rule hides the over-selection instead of removing it.
   - **Convex against concave cannot be said at all.** The verb's rule does not supply this. "Break the outside edges, radius the inside ones" must be localised by position today. `docs/guide/selecting.md` already marks "asking for the convex edges" as *Not yet*.
   - **Every reader of a selection that is not a blend** (a count, a highlight, a future verb) sees the seams.
3. **Stale statements in the rows.**
   - `selector-has-no-sharp-edge-atom…` names `fillet3_convexity_sign` / `convexity_at` as the comparand. The reading is now `topo::edge_wedge` (PR 6913), which the battery itself calls.
   - `adjacent-kinds…` quotes six edges; `snowman.rs` now pins `(3, 1, 2)`: one waist rim, two meridians.
   - `select-gs-q2-ground-no-longer-holds` is right: of GS-Q2's two grounds, only demand was left.
4. **GS-Q2's provenance is weak.** It was agent-recommended text on PR 286. Ev's words were "not very confident in my judgments here (going quick, it's late) but your suggestions seem good". Ev never argued against a convexity atom; it was deferred for want of a predicate and a call site. Building it still changes what a ratified page decides, so it is Ev's.

## The design as a final state

**What a description can say.** One atom, `GeomPred::EdgeWedge(WedgeSet)` (the name is cheap to change; "wedge" is the kernel's word). It conjoins with the other atoms, and non-edge names never match. The reserved names `Convex` / `Reflex` go: the kernel says Concave (`geom_brep::Convexity`), and two words for one thing is a flaw.

**What it means on every edge a finished body can have** (sure, from `WedgeVerdict` and `geom-brep` README C7):

| Edge | Answer |
|---|---|
| Transverse crease | Convex or Concave, by the whole-edge verdict. A crease that goes smooth or within band along part of its length keeps its sign (C7). |
| Tangent join of two surfaces (the rocker's fillet arc into a straight side) | Smooth, a decided tangency. |
| Both sides on one analytic surface record with one sense (a wrap edge, an authored cut, a revolved ball's meridian) | Smooth, read by identity with no margin (`one_surface_seam`). The atom is exact here. |
| A spline face's wrap edge | Whatever the fold reads; it can be a crease where the chart closes at a corner. |
| Tangent with opposed normals | Cusp or Slit (`WedgeVerdict::End`). |
| Change of sign (`Mixed`), conformal contact (`Lamina`) | Not on a finished body (`[topology.conventions]`; tier 3). If one is read, it refuses naming the edge, and never panics or matches. |
| Unread (`None`: no certified curve) | Refuses naming the edge. Tier 1 rules it out on a finished body. |

**Where the kernel cannot tell** (`InBand`). SELECT-DESIGN §2's rule as it stands: refuse naming the candidate, only where the undecided reading could change whether the edge is in the set asked for. So it never refuses for the full or empty set, and never for a candidate that an earlier atom already settled. Atoms are asked in the order written, so a kind pair ahead of the wedge keeps the read to the 8 edges and off the other 43. Today's means may be coarse (an undecided edge could be any class). The principle is `FaceLean`'s.

**Which layer owns it** (sure).
- The reading is the kernel's and exists: `topo::edge_wedge`, read as a choice, since membership turns on the sign.
- `topo::query` gains the body-seat twin: the class enum, its set, and `edge → Result<class, unread>`, beside `face_lean`.
- `editor-core` owns only the name-flavoured part: the `GeomPred` atom and a `SelectRefusal` naming the candidate.
- `pncad-py` binds it.
- The viewer owes nothing until its filter vocabulary exists (`work/vseam/pick-priority-filter-vocabulary.md`). "Select all edges" keeps meaning every edge.
- `rim_of`'s `CoSurface` refusal stays: a door that returns a set must refuse there. It stops doing a filter's job in the demos.

**No new margin, predicate name or `sel_*` site.** The selector makes no numeric decision; it reads one the kernel already made. So "selected as a crease" and "left alone by the fillet" are one reading at one band and cannot disagree. A crease the selector returns is never one that the blend then calls smooth or unsettled. This is why GS-Q2's worry ("a wrong margin design shipped into a public API") no longer applies.

**Worked example.** The rocker plate, 51 edges:
- `curve_kind(Line) ∧ adjacent_kinds(Cylinder, Plane)` answers 8 today: the keyhole's 2 creases and 6 outline seams.
- Adding `wedge({Convex})` answers the 2. The 6 are decided Smooth by the reading the fillet already uses to leave them alone.

The snowman:
- `adjacent_kinds(Sphere, Sphere) ∧ wedge({Concave})` answers the waist.
- The meridians are Smooth by identity; nothing is measured.
- The Python scene drops its boolean-seam-role narrowing, and the audit's star on that row goes.

## Alternatives, and why each lost

- **Leave it unbuilt; the verb's identity rule is enough.** Coherent, and it is today's state. It lost on premise point 2: the selection value stays wrong, convex against concave stays unsayable, and the one whole-edge fact every kernel reader has stays closed to the author. This is the alternative Ev could most reasonably prefer; the case for building is semantic, not a broken demo.
- **An exact atom, "the two sides rest on different surface records"** (the `adjacent-kinds…` row's suggestion). It lost for three reasons.
  - It names a representation and not geometry: the rocker's seams are between two different surfaces and tangent, so it does not answer that row.
  - A spline wrap edge can be a crease on one surface.
  - The recommended atom is already exact, with no margin, on exactly the edges this one would exclude. So it buys totality nowhere and adds a second word for part of the first.
- **Three classes (Convex, Smooth, Concave), with cusp folded into convex and slit into concave.** Close, and what the blend's side choice does internally. It lost because "convex" would then include a tangency, and "the creases" (transverse meetings, which a fillet rounds; a cusp refuses `KnifeEdge`) could not be said. With five and a set, both groupings are sayable. Cusp and slit bodies are real (`wedge_end_doors`). Easy to reverse either way; I lean five (likely, not sure).
- **Two atoms, `Convex` and `Reflex`, as reserved.** A union is two calls (§2), so "the creases" would be two selections concatenated, and Smooth would have no word. The set form is the general one and matches `FaceLean`.
- **A dihedral-angle threshold** ("sharper than 30°"). The angle varies along an edge; only the class is a fact of the whole edge, and SELECT-DESIGN already holds that an angle matters only by what it moves. Nothing asks for it. It could be layered later without touching this.
- **Make `AdjacentKinds` skip smooth edges, or make "all edges" mean creases.** Each would give one word two meanings. A meridian really does have a sphere on both sides. The atoms stay orthogonal and compose.

## Ratified text that changes

- `docs/SELECT-DESIGN.md` §1:
  - "Convexity is reserved, not built (GS-Q2)" becomes the atom's paragraph: the principle (an edge of a finished body has one class, and the selector reads the kernel's one decision of it), then the five classes as today's means.
  - §1's "Decided" bullet gains: a decided atom may read a decision the kernel already makes for its own readers, and then adds no site of its own. GS-Q1's `sel_*` naming covers decisions the selector itself makes.
- This changes what GS-Q2 decided, so it is an `[ev]` PR on that page. One question: "May an author select edges by how their two faces meet (cusp, convex, smooth, concave, slit), read from the kernel's own whole-edge verdict and refusing where that verdict is undecided?" Yes: build. No: close the three rows as answered by the fillet's identity rule, and drop the *Not yet* in `docs/guide/selecting.md`.
- Five against three, and the atom's name, are easy to change later; I would log them and not ask.

## Design principles it follows from

- `[one-way]` / one source of truth: one reader of the contact class (C7: "every user of the class asks that reader").
- `[loud-failure]`: an undecided reading refuses and names the edge.
- `[topology.conventions]`: an edge ends where its crease changes sign, so the class is well defined per edge.
- `[identity]`: the selection is answered once and stored, so the stored set must be the one meant.

## Confidence

- Build the atom: **likely**. The residual doubt is whether the demand is strong enough for Ev, not the design.
- Layering and reading the existing verdict with no new margin: **sure**.
- Refusal rule: **sure** (it is §2 as it stands).
- Five classes against three: **likely**.
- The frozen-selection hazard: **likely**, reasoned and not run.

## For the orchestrator

- I ran no probe and created no worktree or target; everything is from reading. Nothing was pushed, filed or changed.
- **Not checked:** that every edge of the rocker and snowman reads decided, and not `InBand`, at the document's band through `select_where`. The blend's tests imply it for the 8 and the 3, since it reads the same door.
- **Defects off the question** (not filed, since I was told to change nothing; they belong with the build PR or the REFS rows):
  - `crates/editor-core/src/names/geompred.rs` module docs still say "No 3D edge-convexity predicate exists in the kernel" and "the demand evidence is a COMMENT". Both are false since PRs 6344 and 6913; PR 6344 corrected SELECT-DESIGN but not this.
  - `crates/pncad-py/tests/test_north_star.py` (`TestSnowman` docstring) cites `work/tquery/adjacent-kinds…`; the row is in `work/refs/`.
  - `adjacent-kinds…`'s six-edge census and `selector-has-no-sharp-edge-atom…`'s comparand are stale (premise point 3). Its P1 note should be restated on the grounds in premise point 2.
  - `demos/tour/src/snowman.rs` and `bodies.rs` (`bud_rim`, `Seeds::TwoSided`) use `rim_of`'s refusal or a hand-rolled two-surface test as a filter. Those become the atom when it lands; a demo change, no kernel change.
