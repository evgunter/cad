# Designer A: a joint whose two walls part by less than the band, and are not parallel


## Recommendation

**Build the body. Whether such an edge is a crease or a tangency should not be asked in order to store the edge or to pass the body.** The edge is the curve the construction already knows (here, one ruling on both walls). It is certified by lying within ε of each wall. Tier 3 asks of its wedge only that it be clear of 0 and of 2π, and a wedge within 1e-5 of π is as clear of both as a wedge can be.

**The rule for Ev:** *a body refuses over an angle only where the angle decides something the body claims.* Near π, "crease or tangency" decides nothing it claims: both are legal, with the same cells and the same point set. Near 0 or 2π it decides whether there is material between the sheets, so there it is asked, and an undecided answer refuses.

The refusal came from making the edge's *description* depend on a class, and the class on a meter. PR 9727 corrected the meter. The dependence is the flaw. Ev has already ruled it out twice (below), and the tree has not caught up.

Confidence: **sure** that the description must not hang on the class and that the body should build. **Likely** on the parts marked so.

## Premise check

1. **Largely decided already, not an open fork.** Three ratified texts cover it, and PR 9727 cites none of them on this point:
   - `[edges]`, from PR 5216 (Ev: "yay, this looks great!"): a curve known in advance takes a *structural selector* (the description names the closed-form curve itself). It "owes no transversality margin, and a construction never classifies its own joins by measurement". "Whether the surfaces cross or touch is read, not stored." Ev's own seed for it: "in the profile we know about the join point and so when we extrude we should get a line that is what we want".
   - PR 7903 (Ev, 2026-11-30): blend contact curves take structural selectors, and nothing falls back to a witness.
   - `[verdicts.consumers]`, from PR 5113 (Ev asked for the general principle and accepted it): "an edge's rest locus" is listed by name as a **lane choice**. In band it takes the general form, whose certificate does not rest on the answer. It never refuses for being undecided.

   `swept::rest_by_wedge`, which raises `SliverJoin`, is documented in the code as "Interim under DESIGN `[edges]`". SELECT unit 2 replaces it. **So the refused sketches meet an interim mechanism, and PR 10099 sharpens the mechanism that is due to go.**
2. **"Main builds such a body" holds only at some angles.** Main has the same gap elsewhere, which is the unexplained third at 8 and 9 decimals. The refusals I printed there all come from `WedgeRead::Wedge` in band (1.6e-9 to 2.3e-9 against the band 1e-9 to 1e-8). Main levers at the wall's extent or radius, so its gap is at turns of about 1e-8. PR 10099's gap runs up to √(2Kε·|κ_rel|). Any meter that must answer crease or tangency has a gap. Moving it does not close it.
3. **PR 9727's argument has one step that does not hold.** It says a crease "is correct to within ε only if every body within ε of this one has that edge too". That is stability of a *label* under perturbation. "Geometry has to be correct to within ε" asks that the stored walls and edge be within ε of what they describe. Here the edge lies on both walls to rounding, and each wall is where the user drew it. Ev's comment on 9727 (means "were made into rules when they shouldn't have been") points the same way.
4. **Case 2 is the same flaw, not a second one.** An untouched edge changes legality because its stored form is judged by the present width of its faces. `[one-way]` says a finished fact is carried wherever its support is unchanged. An edge's support is its curve and its two surfaces, and not how far the faces run.

## The design as a final state

1. **Description.** A joint, strut, hinge or rim that a construction knows is `Intersection { pair, structural selector }`: the walls' shared row, or each wall's closed-form image. No dihedral is read to write it.
2. **Its certificate** is that the curve lies within ε of each wall along its whole length, read through each wall's chart image. The contact class is a *reading* anyone may ask for, answering crossing, touching or **not told**. It is no condition of the certificate. Today `certify`'s shared-row arm refuses "not told", although it discards the class it reads.
3. **Tier 3, check 4** decides the side, not the class:
   - *Outward normals agree* (dot product decidedly positive): the faces leave the edge to opposite sides, so the wedge is clear of 0 and 2π. Legal, whatever the turn or bend.
   - *Outward normals oppose* (a blade, cusp or slit): legal only where the two sheets are shown to part past the band on the material's side over the narrower face's run. This is where PR 10099's run and second-order reading belong. *Likely, and separable:* the bend should be **signed** there, `max over s ≤ R of (sin θ·s + ½κ·s²)` with κ positive where the sheets open. The unsigned form can refuse a blade that opens by curvature, though at θ = 0 it is a legal cusp.
4. **What tier 3 keeps** gains a third answer beside a crease of known turn and a tangency: *the faces go on to opposite sides, turn not told*. It must not be folded into `EdgeClass::Seam`: `injective`'s `tangent_along` takes a seam to have zero first-order rate, which is not shown here. Such a pair can be parted at first order by the plane square to the faces through the edge.
5. **Whoever needs the class asks, for its own purpose:** a fillet (is there a corner to round?), a loop's joint kind, a split or glue at a vertex. Those that change cells still refuse in band (structural acts). A fillet on this edge refuses, and the body does not.
6. **A curve that must be found numerically** (a witness) still needs its margin, since the margin selects the curve. "Certifiable as neither fails loudly" stays true there and only there. *Likely:* that margin should also not read the faces' present width, or a cut elsewhere could unmake a spline edge. I have not designed that lever.

**Makes true:** the stored edge and the body's legality at a near-π joint do not depend on how many decimals were typed, or on later cuts elsewhere. **Makes impossible:** an edge whose legality changes when no one touches it, and a construction that refuses its own known curve.

**What it leaves possible:** a joint of 1e-6 rad stays an edge between two walls, neither smoothed nor reported. That is right under `[intent.geometry]`: the numbers say so. A lint could say "nearly tangent; use `.fillet`". `[tolerance.recourse]` puts such advice at K·ε, and it need not be decided now.

**Do these edges become mergeable faces?** That is asked separately. Check 12 asks whether two planar faces are one plane, over a ball holding both faces. It is a structural question and keeps its own band.

**Worked example.** A line into an arc of radius 1, corners typed to 6 decimals, so a turn of about 1e-6 rad.
- The walls part by θ²/2κ = 5e-13 m and cross again 2e-6 m along. The ruling where they are truly parallel is 1e-6 m (1000ε) from the edge.
- *Under PR 10099:* no crease (5e-13 is inside the band) and no tangency (1000ε off), so `SliverJoin`.
- *Proposed:* the ruling through the drawn corner lies on both walls. The outward normals agree. It builds.

## Probe (local, reverted)

On this worktree's main I made three small edits: the shared-row certificate accepts "not told" on analytic walls; `rest_by_wedge` states the shared row first; check 4 passes an in-band or mixed wedge whose outward normals agree. Then I ran LEVER's typed-sketch scan at ε = 1e-9.

| decimals | valid profiles | main `2f52809662` (brief) | PR 10099 (brief) | this design on main |
|---|---|---|---|---|
| 4 | 140 | 140 | 93 | **140** |
| 5 | 147 | 147 | 0 | **147** |
| 6 | 169 | 168 | 0 | **169** |
| 7 | 125 | 123 | 1 | **125** |
| 8 | 45 | 23 | 21 | **45** |
| 9 | 177 | 123 | 121 | **177** |

- My unedited run on this main gave the brief's "main" figures at 4 to 8 decimals. I did not capture its 9-decimal total.
- All 160 bodies of one rotation at 5 to 9 decimals also passed the full finished-body gate, two splits (one across the joint's edge), a subtract and a union.
- **Not run:** any test suite, `Interval` or `Sym`, ε other than 1e-9, revolves, STEP, shell or offset, and case 2's row. The probe labelled these edges `Seam`, which point 4 says not to do, so the embedding result is encouraging and not proof.
- Patch: `/tmp/claude-0/s/029925361838/scratchpad/desA/probe.patch`. Test: `zz_probe.rs` beside it.

## Ratified text to change

| Text | Change | Provenance |
|---|---|---|
| `crates/topo/README.md`, tier 3: "Two faces part only where no move within the band could take the edge off either face, or turn their surfaces tangent beside it" | Replace: tier 3 decides the wedge clear of 0 and 2π; the parting is today's means where the sheets face each other | PR 9727 question 1, agent text. Ev said yes, doubting it was a principle. **This reverses that yes for wedges near π, so ask Ev plainly** |
| `crates/geom-brep/README.md` C2: the walls "either cross or touch. A row that does neither refuses" | Drop as a condition; the class is a reading | Present wording from a prose pass (`a94b23380e8`). I found no Ev words for it; the clone is shallow, so check. It conflicts with PR 5216 |
| `docs/DESIGN.md` `[edges]`: "A locus certifiable as neither fails loudly" | Say it is about a witness | The surrounding clause is PR 5216's; the sentence follows the witness rule and reads as general |

`[verdicts.consumers]` and the `[topology.tiers]` line "wedge at every edge is in (0, 2π)" stand, and are the clauses this follows from. PR 9727 question 2 (the parallelism lever) then matters only for tangencies that must be found numerically.

## Alternatives, and why each loses

- **PR 10099 as approved.** Refuses every sketch typed to 5 or 6 decimals in the scan, over a label nothing in the body uses. Legality depends on later cuts.
- **Main as it is.** The same defect in another range of angles, and the class is levered at the farther face.
- **Keep the class, and store the conventional pair (`OnPair`) when neither fits** (the older LATHE row's idea). It builds, but it brings back the form Ev removed in PR 5216. The form still flips with face width, so every door that changes a width must ask again. It is the nearest interim, and wrong as a final state.
- **Let the tangency certificate accept it, since the walls part by less than ε.** The description would name the parallel-normals curve while the edge sits 1000ε or more away: a false description. PR 9727 rejected this rightly.
- **Re-read the description at rest when a width changes** (LEVER's thought). Keeps the dependence and repairs it repeatedly. With nothing stored that depends on width, there is nothing to re-read.
- **Snap the joint to tangent, or refuse in the sketch.** Snapping moves what the user wrote (`[intent.geometry]`). Refusing early is the same needless refusal sooner.

**Reversibility:** good. A lint or a stricter tier-3 finding can be added later without touching stored bodies.

## What the orchestrator needs in order to act

- **Do not merge PR 10099 in its present role.** Its run, bend and `section_run` code is useful for the opposed-normals arm and for readers that do need a class. Its use to choose descriptions and to refuse near π goes. PR 10486's writing doors mostly lose their question. Both need re-scoping, not only a fix.
- **The build is SELECT unit 2 plus check 4's change.** It should come forward, and needs a seam with SELECT, LEVER and CARVE. Steps: (a) the certificate drops the class condition; (b) sweeps state rows; (c) check 4; (d) splits, joins, offsets and import carry or recover the selector instead of calling `reask_pair`.
- **Case 2 needs one more lane.** Its edge lies between two planes, and a line on a plane need not be a chart row. Ev admitted any closed-form image on a plane (PR 7903), but `analytic_shared_row` takes rows only. *Unsure* how much work that is.
- **Import must match,** or a body we export will not re-import. `must_carry_rung` in `step-import/src/adopt.rs` refuses these joins today. The same closed-form recovery answers it.
- **Readers of the stored form that would go wrong once one form covers both classes** (found by reading, not filed since I was told to push nothing):
  - `topo/src/loop_joints.rs`, `wedge_of`: a stored `Intersection` is returned as a corner, unread. Already wrong for a shared row that touches.
  - `topo/src/boolean/edge_join.rs`, `pair_locus`: an `Intersection` is taken as transverse, and two on one pair of planes as one line "by structure". Two rows between nearly coincident planes can be two lines, so it must compare selectors.
  - `topo/src/offset_axial.rs`, `tangent_pairs`: finds tangencies by the `TangentIntersection` variant.
- **Existing rows this answers:** the LATHE row in the brief, and `work/select/a-seam-decided-pi-refuses-where-only-its-bend-is-undecided.md`. The two RESTFRONT check-4 rows close as "not asked near π" and stay live for opposed normals.
- **One question for Ev:** "May a joint within the band of tangent, but not tangent, stand in a finished body as an ordinary edge, with tier 3 asking only that its wedge be clear of 0 and 2π? This replaces your yes to PR 9727's first question."
- **Missing from the brief:** the SELECT program, PRs 5216, 7903 and 5113, and that `rest_by_wedge` is marked interim. A designer who did not find these would treat the refusal as ratified.
