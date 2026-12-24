# Designer C: a joint whose walls part by less than the band


## Recommendation

**Whether such an edge is a crease or a tangency can stay undecided, and an undecided class refuses no body.**
- A body is refused only where its two *faces* fail to part, that is where the material wedge is within the band of 0 or 2π.
- The edge stores which curve it is, which the construction knows. It stores no class.
- An operation that needs the class (a fillet does) reads it when it needs it, and refuses there if it is undecided.

**The reason.** Check 4 and PR 10099's meter measure how far the two *surfaces* part. A body needs its two *faces* to part. At a joint near π the faces leave the edge in opposite directions, so at a distance `s` they are about `2s` apart, however alike their tangent planes are. Nothing about the solid is undecided.

In the kernel this is four statements:
1. **Description.** A swept joint is `{ pair, structural selector }`, certified by lying within ε of both surfaces and nothing more. The same holds for every edge whose curve has a closed form.
2. **Tier 3, check 4.** It asks one question: do the two faces part past the band over the shorter run? If not, refuse.
3. **Class.** One reader, using PR 10099's meter, answers `Crease(turn)`, `Tangency` or `Undecided(parting)`. It is computed on demand and never stored in the description.
4. **Sketch joints.** The same rule applies to the profile's joints (premise check, item 3).

Confidence: sure on 2 and 3; likely on 1's scope; likely on 4.

## Premise check

**1. The question comes from a mechanism Ev has already retired, which is still in the code.** (sure)
- PR 5216 (Ev, 2026-10-16) decided that a curve known in advance takes a structural selector.
- `[edges]` says such a curve "owes no transversality margin, and a construction never classifies its own joins by measurement".
- Before the README's prose pass it said that a sweep carries "the ruling its profile vertex sweeps out, whatever the joint's contact order".
- Ev, on that PR: "we shouldn't _decide based on measurement_ which case we're in".
- `SliverJoin` comes out of `sweep::swept::rest_by_wedge`. Its own doc calls it "Interim under DESIGN `[edges]` (D2) … New code does not copy it", to be replaced by SELECT's unit 2. PR 10099 sharpens the measurement that was to be removed.

**2. DESIGN's tier 3 already admits these bodies.** (sure) `[topology.tiers]` asks that the wedge be in (0, 2π), and that the side be settled, which "first order settles … wherever they leave along different directions". Opposite directions are different. Check 4 refuses more than its tier promises.

**3. The brief's table hides the larger refusal, one layer up.** (measured) "Valid profiles" is 45 of 180 at 8 decimals because the *profile* refuses the other 135. The three I printed are this same joint: `Gate::PathJunctionTurn`, "whether the path turns at this junction is undecided".

**4. Why main refuses about a third at 8 and 9 decimals.** (measured) It is the same question at first order: `sin θ` times the arm lands between ε and 10ε. All but a few refuse as `SliverJoin` on `WedgeRead::Wedge`, and the rest as `Op(DescriptionUncertified)`. Main has this defect too, at smaller angles.

**5. Case 2 is probably on main already, without PR 10099.** Intersecting the extruded body with a small brick over the joint refuses `ResultInvalid(NotFinished(EdgeCertification))` for 1 of 74 bodies at 5 decimals, 3 of 81 at 6 and 12 of 57 at 7. The refusals are measured. I infer the cause: the stored `Intersection` is certified again over the smaller faces. They vanish when no class is asked.

**6. PR 9727's argument for "the body refuses at every description" does not survive.**
- It said the stored curve sits 1e-7 from the only tangency, so it is too far from what it describes. That holds only of an edge that *claims* to be a tangency. A structural edge claims to be this ruling, within ε of both surfaces, and it is.
- `crates/geom-brep/README.md` C2 already says so: an edge "is placed by its distance from the surfaces, and not from the curve where they exactly meet", and of the other figure, "nothing refuses on it".
- PR 9727 did weigh falling back to the conventional description, and measured that it certifies at every reach. It declined because that "weakens D2's must-carry", the rule the structural selector replaces.

## Probe

Local branch `designer-c-probe`, commit `b35200d624c`, in my worktree; nothing pushed. With `CAD_PROBE_OPEN` set, an analytic edge near π (`sin θ` < 1e-3) is asked for no class and stored by incidence alone, as `OnPair`. LEVER's sketches, ε = 1e-9, `f64`, each body checked by `validate_geometric`:

| decimals | valid profiles | main builds | no class asked |
|---|---|---|---|
| 4 / 5 / 6 | 140 / 147 / 169 | 140 / 147 / 168 | 140 / 147 / 169 |
| 7 | 125 | 123 | **125** |
| 8 | 45 | 23 | **45** |
| 9 | 177 | 123 | **177** |

- I also put half of the sketches (two of the four rotations) through a union, a subtraction and an intersection with a brick over the joint, and through four splits. No door lost a body, and all 16 of main's `EdgeCertification` refusals went.
- The splits that still refuse do so on both sides alike (`SliverSector`). The three I printed ask which side of the *split plane* a face lies on, which is another question.
- **Limits.** The probe reads such an edge as a smooth seam, where the design says "undecided". It did not run a fillet, an offset, a STEP round trip, the embedding question, `Interval` or `Sym`, or the 5e-7 strip of case 2.

## The final state

**Check 4.** For points at equal distance `s` from the edge, one on each face, read their distance to second order, and take the greatest over `0 ≤ s ≤ R`, with `R` the shorter face's run.
- It is about `2R` at a smooth joint and `√2·R` at a right angle, with no step anywhere between.
- Near 0 or 2π it becomes `|θs ± ½κs²|`, the thickness of the blade or slit.
- The curvature is **signed** here, because the question is thickness. PR 10099's unsigned form answers another question, whether a small move could make the surfaces tangent. (likely)
- Past the band: legal. Otherwise: refused, as a lamina or as undecided.
- The fact tier 3 keeps is `Open`, `Cusp` or `Slit`.

**Example.** A line 0.05 long runs into an arc of radius 0.2, typed to 6 decimals, so θ ≈ 1e-6.
- The surfaces part by at most θ²r/2 = 1e-13. PR 10099: no crease and no certifiable tangency, so refused.
- The faces part by about 0.1. Here: legal, and the edge is the ruling through the typed point.
- A fillet of that edge refuses, saying that crease or smooth is undecided there, with the recourse to make the joint tangent or turn it more.

**The three cases.**
- *Typed sketches*: build.
- *The strip cut down*: builds. Both surfaces and the curve are unchanged, the description names no class, and so no cut can make it stale.
- *The LATHE row*: builds. The row already says "nothing about the body is undecided".
- A cusp, a thin blade or a shallow lens whose faces part by less than the band still refuses.

**Witness edges** (curves found numerically) still need a margin, since the crossing angle is what locates them. That margin should read the surfaces and the curve only, never how wide the faces are, so that a proof over an edge stays a proof after a cut elsewhere (C2: "the proof at rest is the proof that was first made").

**What goes away:** `must_carry_*`, `reask_pair`, `reask_chart`, `OnPair` and `TangentIntersection` as stored forms, `TransverseNotIntrinsic`, `TangentNotIntrinsic`, and `SliverJoin` and `SliverRim` on the π side. SELECT's units already retire much of this.

**Readers that must ask for the class, or stop needing it:**
- the blend (`battery.rs`): already refuses `WedgeUnsettled`;
- `loop_joints::wedge_of`: today takes a stored `Intersection` to mean a corner;
- `edge_join`: matches the stored class, and should match the selector;
- offset and `replace_face`: derive the moved curve from the moved surfaces' closed form, and refuse if it cannot be selected;
- the embedding question: `tangent_along` and `closing_crease` in `injective.rs` read `EdgeClass`. They already meet edges with no class, beside splines, but near π they should be given `Open`.

**What it leaves possible.** Two bodies within ε of each other can store rulings up to about `√(2ε/κ)` apart. Each is within ε of its own surfaces, so both are right.

**Reversibility.** Good. Refusing later is one more check, while a stored class would have to be migrated.

## Ratified text to change

1. **`[edges]`**: "A locus certifiable as neither fails loudly" should be limited to witnesses. The sentence dates from 2026-07-15 (`0a4e127a7bc`, agent co-authored), three months before the structural selector, so the redesign wins. The clause on edges transverse at some stations and smooth at others dates from PR 4907. Ev took it there as costless, to be looked at again if a case came up. By this rule a mixed edge that is open at every station is legal. Put it to Ev as a named consequence.
2. **`crates/geom-brep/README.md` C2**: drop "along its whole length the two walls either cross or touch … A row that does neither refuses". It contradicts "owes no transversality margin". It traces to the band lane's shared-row work of 2026-11-04 (`18d346cfdec`, `5450c612f48`); I found no Ev ruling on it, but searched only the log. "Prefer-intrinsic" and "A tangency has to be stored as one" (C7) go too.
3. **`crates/topo/README.md`**, "How the wedge at an edge is read": state the principle for the faces. PR 9727's formula stays as the means of reading the *class*.
4. **`crates/profile/README.md`**, "Profile tangency": "The sliver band refuses" becomes: a joint that runs on is legal with its turn undecided, and only a joint that folds back on itself is held to the band.

**What this does to PR 9727.** Question 1's answer survives as the definition of a crease. What changes is its consequence, that an edge which is neither refuses the body. PR 9727 said that the operations affected were not known, and the census has now answered that. Question 2 (the parallelism lever) then matters only to tangencies found numerically.

## Alternatives, each as a final state

| Answer | Why it loses |
|---|---|
| **PR 10099 as it is**: refuse | Refuses sound solids at ordinary typing precision, and a cut can invalidate an edge it never touched. No recourse suits someone who typed micrometres. |
| **Main**: farther face, no curvature term | Calls a crease what a 1e-13 move erases, and still refuses about a third at 8 and 9 decimals. |
| **Keep the stored class, and store the pair where it is undecided** (the LATHE row's idea) | Closest rival, and what the probe ran. But the class is still written down and still depends on face width, so a cut moves an edge from one form to another and every door must rewrite it. It is a fair step on the way, not an end. |
| **Every door that changes a face's width rewrites the class** | Keeps two records in step by hand, and has no answer for the undecided range. |
| **Widen "tangency" to take these edges** | Certifies a curve as the tangency when the tangency is up to `θ/κ` away, about 1e-6 here. That claim is false. |
| **Snap the joint to exact tangency** | Moves the user's points by about 1e-6, a thousand times ε. |

## Questions for Ev

1. Should a finished body be refused at an edge only where its two faces do not part past the band, so that an edge whose faces run on past each other is legal even when crease or tangency is undecided? (Carries text changes 1 to 3, mixed edges named.)
2. Should a sketch's joint follow the same rule?

## For the orchestrator

- **PR 10099.** Keep it held. Its meter and run reading serve the class reader and the thin ends. Its use in must-carry, check 2 and check 4's π side should not land. **PR 10486** needs the same cut: most of the doors it touches write a class.
- **Order.** The full answer needs SELECT units 2 and 6. An interim that matches the probe: near π, an undecided class stores the pair, and check 4 raises nothing. It cures case 1. Case 2 also needs check 2 to stop certifying a stored class over the faces' width.
- **Capability owed.** `Structural` has one form, `SharedRow`, and `harmonic_row` admits a straight line only where one chart coordinate is held. A line in a plane must count however the plane's chart lies. I did not check whether extrude's plane walls already meet that.
- **Assumed, not checked:** STEP import can state the same ruling, since lying within ε of both surfaces is all it must show.
- **To file:** the `EdgeCertification` refusals of item 5 (SELECT, or CARVE as the boolean's side), with the probe as repro; the profile refusals of item 3 (PATHS or PROFILETAIL).
- **Related open rows:** `work/select/a-seam-decided-pi-refuses-where-only-its-bend-is-undecided.md` is this defect on the bend and closes with it. `work/select/the-shared-row-contact-class-is-levered-by-the-edges-length.md` asks which lever a structural edge's class should use, and becomes moot.
- **Adjacent, not covered:** two *planar* faces whose merge reading is in band refuse at check 12 (`MergeUndecidedAtRest`). That asks whether two faces are one, and may deserve the same scrutiny.
