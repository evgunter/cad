# Designer C: a point's distance to a surface, and who reads it

Read on branch `honeone/cone-is-one-nappe` (main with PR 10985's text). Code reading only; one six-line arithmetic check, in Python, for the worked example.

## Recommendation (likely)

**1. What the distance is.** A point's distance to a surface is its Euclidean distance to the kind's locus as `[surfaces]` defines it: the one sheet, with its singular points put back (the closure). So: the half cone with its apex (settled, PR 10985), the spindle sheet with its two apexes, a spline's patch over its whole domain. It is never the distance to the algebraic variety the sheet is cut from (double cone, whole spindle circle), and never a value of the implicit function.

**2. What the reading answers.** One reading in `geom`, one exhaustive match over the kind, answering *two lengths that bound that distance, from below and from above*, with a foot (a point of the locus that the upper length is measured to), the normal there, and the side. Where the kind has a closed form the two lengths are one number (plane, sphere, cylinder, half cone, ring torus, spindle sheet). Where it has none they differ (a spheroid and an elliptic cylinder, whose nearest point is a quartic's root; a spline, whose foot is searched). A kind never refuses for having no closed form: it answers the bounds it can prove. A refusal is typed and is about work (a spline's search or walk that could not run), never about kind.

**3. What each reader takes.** A reader takes the bound on the side its verdict needs, and no reader chooses a form:
- *on the surface* is decided on the upper bound (Zero only where the upper bound reads Zero);
- *off the surface* is decided on the lower bound (definite only where the lower bound is past K·ε);
- between, it is in band, whatever the two forms say separately;
- *how far clear* (a cull, a clearance, a reach) takes the lower bound;
- *which side* takes the side, with the lower bound as its margin.

**4. The implicit residual decides nothing.** It stays as what a solver or a certificate's arithmetic evaluates (a smooth function whose zero set is the locus, with its gradient), and its value is a type that no margin door accepts, so holding it against ε does not compile.

**5. One fact is decided once in an operation.** A vertex that one step of a Boolean read as on a face is carried as held; the next step reads that record and does not ask again.

Reason, in one sentence: ε is a length in space (`[tolerance.margins]`), so what is held against it must be the geometric distance or a proven bound on it from the side the verdict needs, and a bound from the wrong side or a first-order stand-in can decide differently from the distance at the band's edge, or far from it.

## Premise check

The brief's four findings hold on this tree, with these corrections.

- **The tree already holds most of the answer, twice, and the row does not say so.** `Curve3::on_carrier` (`geom`, `curves/on_carrier.rs`) is exactly rule 3 for curves: On by the gap at a foot (an upper bound), Off only by a lower bound on the distance from the whole carrier, and a typed `Straddle` escalation where the two straddle the band. And `carrier_distance::Nearest` (`geom-brep`) already has the answer type of rule 2: `least`, `most`, `foot`, `normal`, written when the elliptic cylinder arrived. The surface reading is that pair, moved to `geom` and made total. So this is less a new design than finishing one that exists for curves and for one surface kind. (sure)
- **The census is stale on kinds.** `Spheroid` and `EllipticCylinder` are surface kinds on this tree. Their `implicit_residual` arms are, by the module's own proof, a bound and not the distance (outside, between δ/3 and δ; inside, at least δ). So "a kind whose residual only bounds the distance" is not hypothetical: every decider listed in SELECT's row already holds such a bound against ε as if it were the distance. Outside, that reads a point up to 3ε away as Zero. (sure of the bound, from `implicit.rs`'s module doc; likely for the consequence, not measured)
- **The spindle is worse than "second order", and it is not only one reader.** Past an apex, the linearized residual and the exact whole-circle form (`chart_distance`, `Meridian::signed`, `pose::culled`) agree with each other and are both wrong at first order. Only `geom::sheet_distance`, read by `contain` alone, is the distance. Worked example below. (sure of the algebra; checked numerically)
- **A signed sheet distance exists.** `sheet_distance`'s doc says a signed one "would change sign" at the apex. I think that is wrong: a lemon and an apple are each a closed surface, and for a point at `ρ ≥ 0` the sign of `√((ρ−R)² + h²) − r` is inside or outside everywhere. It can only flip where that expression is zero, which at `ρ ≥ 0` is on the sheet. So the side is total on every analytic kind (each divides space in two), and only a spline has none away from its foot. (likely)
- **The question as asked ("exact form or linearized form?") is one level too low.** The part of the code it is evidence of: the kernel has no type for "a length that bounds a distance from one side". Every spelling returns a bare `T`, `Margin::of` takes any of them, and whether a value is the distance, a floor, a ceiling or a first-order stand-in is in a doc comment.

## Worked example (spindle, at ε = 1e-9 m, K = 10)

A lemon whose meridian circle has radius r = 10 mm; a point on the axis, δ beyond an apex. True distance: δ. Both the linearized residual and the exact circle form read about δ·a/r, with a the apex's height above the centre.

| apex height a | δ = 8ε | δ = 50ε | δ = 1000ε |
|---|---|---|---|
| 1 mm | 0.8ε: Zero (truth: in band) | 5ε: in band (truth: off) | 100ε |
| 0.1 mm | 0.08ε: Zero | 0.5ε: **Zero** (truth: definitely off) | 10ε: in band |
| 0 (a horn's cusp) | ~0 | 1e-4 ε: **Zero** | 0.05ε: **Zero** |

At a cusp the form is δ²/2r, so a point reads on the sheet out to √(2rε), about 4,500ε here. Today `vtxfac` and `reduce` would read that vertex held on the face (residual), and `contain` would then read it definitely off (`sheet_distance`): two steps of one Boolean, apart by thousands of bands. Under the recommendation both read 50ε from one function and neither glues.

The cylinder, sphere and torus case is the sliver the rows describe: a vertex 10.3ε inside a tube of radius 100ε reads 9.77ε linearized (in band) and 10.3ε exactly (off), which the census says `vtxfac` turns into a silent "not held". Under the recommendation there is one number.

## The answers as final states

**A (recommended): Euclidean distance to the sheet, read as two-sided bounds; deciders take their side; the residual cannot be margined.**
- Makes true: `[one-way.readings]` for a point and a surface; a new kind owes "bounds on its distance, each proven", which is always payable (the spheroid already pays it), so the compiler lists the arm and nothing blocks on a quartic solver. Tightening a kind's bounds later (an exact spheroid foot) changes a means inside one arm and no reader.
- Makes impossible: deciding the implicit function against ε (no margin door takes it); an untyped `None`, a default zero, a poison or an `unreachable!` for a kind, since the match is exhaustive and every arm answers bounds or a typed work refusal; a reader choosing sheet or variety.
- Cost in behaviour, stated because it is a property of the final state: where bounds are not tight, more points read in band (a spheroid outside, between ε/3 and ε). That is a refusal with a lever, where today it is a possibly wrong Zero.
- The signature, one sentence per scalar: at `f64`, the bounds at the point; at `Interval` and `Sym`, an enclosure of each bound over the box; at `Dual`, the bound and its tangent, with the kink conventions of `[scalars]` where the nearest point jumps (an axis, an apex).
- Reversible: yes; tight kinds can expose the single number as sugar over the pair.

**B: one exact signed number per kind, typed refusal where none is written.** A is B wherever the bounds meet, so B is A's sugar and not its rival. Alone it loses: a spheroid, an elliptic cylinder and a spline would refuse every on-surface question where a bound decides it, and "signed" is not total (a spline patch has no side).

**C: the implicit residual is the one form; everything decides it.** One way, cheap, smooth. It loses on meaning: the band would then be a different set per kind and per radius (ε(1±ε/2r) on a sphere, three bands on a spheroid, √(2rε) at a cusp), and it would depend on which implicit function the kernel chose for a locus, which `[intrinsic]` forbids a verdict to depend on. "Each point of these faces is within ε of that surface" (`[one-way.region]`) is a claim about distance.

**D: keep several forms, each site arguing that first order is safe where it reads** (the second way SELECT's row offers to close itself). Coherent only as many readings of one fact, which `[one-way.readings]` exists to forbid; the spindle and spheroid cases show the arguments would be per kind as well as per site.

**E: distance to the whole variety.** Contradicts `[surfaces]` (one sheet) and PR 10985.

## Consequences by reader (rule 3 applied; names from the census, not all re-read)

- On-surface deciders (`vtxfac::held_reads`, `reduce`'s curved arms, `slit`, `contact_verify`, `one_record`, `held::check`, `certify`'s sampled checks, `variety`, `end_root`, `composite/walk`, `solid_contain::face_holds`, `contain`'s curved carrier, `offset_axial`'s edge-on-surface, `props`' carrier-on-surface, step-import's recognition at the file's band): the one on-surface decision, a surface counterpart of `Curve3::on_carrier`.
- Clearance readers (`pose::culled`, `chart_distance`'s one-sided incidence, sweep `blend::reach::surface_distance`, `clearance/part_distance`, `solid_contain::clear_of_carrier`): the lower bound.
- Side readers (`read_cover_side`, the point-in-solid sign): the side, margined by the lower bound.
- Solvers and box methods (`ssi/*`, `pair_section/*`, `injective`'s `Psi`, `within_band`'s floor): not readings (`[one-way.readings]`, "what decides nothing about a carrier"). They keep the implicit function. `MissMeter` is already rule 3's lower bound in certification arithmetic and should be the Interval means of the same arm, not a second home (unsure: I did not read how far its canonical form and the point reading can share).
- The second decision in a Boolean (rule 5): PR 10706's `Held::settled` is the right shape and should cover every held point, in band or not: "reading a record already decided" is not a reading. With one reading the two steps could no longer disagree, so rule 5 is about not holding one fact in two places, not about soundness.

## Ratified text I would change

- `[one-way.readings]`, "of one carrier and a point (its residual, distance, foot and chart coordinates)": the residual is listed as a reading beside the distance. Under A it is not one: it decides nothing. Reword to distance (as bounds), foot, side and chart coordinates, and add the rule that on is decided from above and off from below. I could not check who wrote the phrase: `git log -S` on the blobless clone did not finish, so its provenance is open.
- `[verdicts.apart]` already states half of rule 3 ("works from a lower bound on their distance ... answers shown apart or not shown"). The new sentence is its mirror for *on*, and belongs beside it; I would not write it as a new principle.
- `[surfaces]`, "Its chart, implicit residual and normal agree at every point": keep, and add that a point's distance to a kind is to this locus with its singular points. PR 10985 says it for the cone only; the spindle and every later kind follow from the same sentence.
- Not ratified, but it reads as a contract: `implicit.rs`'s module doc says each residual "classifies directly against the run's linear ε" (cited there as the M2 PR 1 review's contract). Under A that sentence goes.
- `crates/geom/README.md` does not exist, so the reading has no design page to land on; it needs one, with its row in DESIGN's companion table.

## What needs Ev, and what does not

Two questions, each a rule: (1) rules 1 to 3 as one rule: a point's distance to a surface is to its sheet, read as proven bounds, on from above and off from below; (2) rule 4: the implicit residual is not a length and decides nothing. Rule 5 follows from text already ratified. Not for Ev: the crate and names, the migration order, and how each arm is spelled against rounding (`radius_gap`, the posed axis foot), which is a means inside one arm and ONEROUND's ground.

## Confidence on load-bearing claims

- Both whole-circle forms under-read a spindle past its apex at first order: sure.
- A spheroid's and an elliptic cylinder's residual is a one-sided bound: sure (module doc's proof, not re-derived).
- Every analytic kind has a total side; a signed sheet distance is continuous: likely.
- A spline can answer bounds as a spline curve does (gap at a searched foot above, certified piece walk below): likely, by analogy with `Curve3`; I did not read `topo`'s `spline_region`, which holds today's version and would move down.
- The exact form loses nothing a solver needs: the kink of `ρ − r` is on the axis, not on the surface, so the Dual lane near the surface is smooth either way: likely.

## For the orchestrator

- **Not checked:** provenance of the ratified phrases above; the census's reader list against this tree line by line (I confirmed `vtxfac`'s `Margin::of(implicit_residual(..))`, `contain`'s single `sheet_distance` call, `chart_distance`'s `unreachable!`, `carrier_distance::distance`'s `None` arms, and `Held::settled`); PR 7948, 11370 and 11948 were not read. I assumed 7948's answer on signs over an extent does not change what a point reading is.
- **Errors in the brief or its sources:** `boolean::contain` is `crates/topo/src/contain.rs`. The census predates the spheroid and the elliptic cylinder as kinds. About 120 files name `implicit_residual`; SELECT's row lists far fewer deciders, so rule 4's type change is also the sweep that finds the rest.
- **Defects off the question:**
  - `geom::sheet_distance`'s doc claim that a signed sheet distance cannot exist (HONEONE, or whoever owns `geom/src/surfaces.rs`); likely wrong, see the premise check.
  - `carrier_distance::reach` answers through `elliptic_section(..)` for the cone, spheroid, spindle and spline arms, so those kinds get `None` by falling through a helper written for another kind, not by an arm that names what is lacking (`[one-way.readings]`, Total); owner of `geom-brep/src/curve_face/`.
  - `carrier_distance::foot` reads a cone's foot from `implicit_residual` and its gradient on "the nappe the point is nearer, whichever a face holds", which PR 10985 makes wrong; that belongs to `work/honeone/cone-nappe-is-decided-in-five-places.md` if it is not listed there.
