# designer-4: what the plane-distance selector means

## Recommendation (likely)

**The selector asks the question Ev has just ratified for measures (PR 11282, "yes this sounds good!", 06:29), compared against a value. It reads the set of offsets of the candidate's own points from the reference face's plane carried on past its edges, and the author says which end of that set is compared.**

- **The numbers.** For a candidate `c` and reference face `a`: `{ s(q, ⟨a⟩) : q ∈ c }`. `⟨a⟩` is `a`'s whole plane, and `s` is the signed distance, positive on the outward side of `a`. This is PR 11282's `offset(c, from a)` unchanged.
- **The atom.** `min offset(c, from a) cmp v` or `max offset(c, from a) cmp v`, with `cmp` the existing within / above / below, decided through the same funnel.
- **The bare word.** `offset ≈ v` is `min ≈ v` and `max ≈ v` together. I lean to making it sugar for the two atoms rather than a third variant.
- **Where there is no one answer.** There is no refusal for that. Each atom names an end, and each end is one number.
  - A cube's wall, asked "offset ≈ 0.5 from the floor", is a decided **no**: its min is 0 and its max is 1, both far from 0.5.
  - This is the one place a selector differs from a measure. A measure is asked for a number and refuses where there is none; a selector is asked yes or no, and "every point is at 0.5" is plainly false.
- **What still refuses.**
  - An end inside the band of `v` (today's `InBand`).
  - A curved face whose bounds on that end do not decide the comparison.
  - As `FaceLean` already rules in `docs/SELECT-DESIGN.md` §1, either refuses only where it could change membership.
- **The name.** `PlaneDistance` / `plane_distance` becomes `Offset` / `offset`. In Ev's form "distance" means point-to-point between parts as they end, which this is not (`[one-way]`).

**Principles.**
- `[intrinsic.contingent]`: a plane's stored origin does not matter to the face.
- `[intrinsic.meaning]`: read the entity's points, not a point that usually sits among them.
- `[intrinsic.epsilon]`: an end of the offset set moves by less than ε when every point does. A centroid does not.
- `[one-way]`: one vocabulary for one set of numbers, shared with measures.
- Precedent in the same ratified page: "The whole face answers, and only the face: not the surface past its edges, and not a sample of it."

## Premise check

1. **The defect is wider than "a face not parallel to the reference".** `entity_point` hands back the carrier origin for every non-vertex kind.
   - Contingent: a line edge's origin (any point of the line) and a cylinder face's (any point of the axis).
   - Intrinsic but off the entity: a circle's centre, a sphere's centre, a cone's apex, and a spiric edge's torus centre (its own doc says so).
   - A spline face refuses for want of a "canonical frame", though it has perfectly good points.
   
   The part of the code this is evidence of: **the selector treats an extended entity as a point, and no such point exists.** Choosing a better point is a patch.

2. **`GeomPred`'s own doc concedes the gap**: "the design under-specifies this; the reading here is the smallest one that invents no convention". SELECT-DESIGN §1 says only "an entity's signed distance from a plane". So Ev ratified the phrase and never the carrier-origin reading; that reading is agent text.

3. **`entity_point` has exactly one caller** (the `Prepared::Distance` arm of `candidate_matches`). Nothing else leans on it. Under the recommendation it is deleted.

4. **Errors in the brief.**
   - `pncad-py` has no `datum_distance`; the door is `GeomPred.plane_distance`. The old name survives only in tracker rows (`work/refs/selector-has-no-sharp-edge-atom…`, `work/pydoor/python-cannot-state-a-variable-comparand.md`), which cite it stale.
   - The viewer does not use the atom at all.
   - The issue's `eval/wire/pose.rs:666-674` has moved; the read is `read_off_body`.

5. **The pose and mate side is sound, and shows the missing rule.** `read_off_body` reads a carrier origin only through `Carrier::has`:
   - a point only off a carrier that has a centre or apex;
   - an axis only as `axis_through`, which drops the slide;
   - a plane only as `plane_through`, which keeps normal and offset alone.
   
   The pose types quotient out exactly the freedom that the origin is contingent in. The selector bypassed that table.

6. **Vestige.** `Prepared::Distance` holds a general `PoseValue`, and `pose_distance_sign` returns `Option` for a direction, guarded by an `unreachable!`. `prepare` only ever builds a plane. The signature claims more than is meant (`[unrepresentable]`); it goes with the rewrite.

## Is a selector's question a measure's? Yes, minus one thing

- **Same set, same ends, same carried-on reference.**
- **Same reason for carrying on.** "Faces 3 mm above the beam's top" must find the boss's top, though the beam's top ends where the boss stands.
- **The difference** is only yes/no against a number, as above.
- **Consequence for the code.** There is one kernel function for the two ends of an offset set, in `topo::query` beside `face_lean`, with a lower and an upper bound on each end. The selector and `eval::measure` both call it. That is the layering `geompred.rs` already states: "one implementation, two doors".

I recommend the SELECT-DESIGN text say that the decided distance atom **is the measure `offset`, compared**. Then what may stand after `from` follows the measure's rule. Today's means is a planar face of the body. A cylinder, an axis or a sphere becomes sayable when the measure builds it.

There is corpus evidence that the wider reference is wanted. The rocker's keyhole creases (`test_north_star.py`, `TestRocker`) are fenced with three plane atoms where "within r of the keyhole's axis" was meant, and an older axis-datum form once said that. This is a *Not yet*, not part of the decision.

## One sentence per kind the signature admits

| Candidate | What the offset set is | How it is read |
|---|---|---|
| Vertex | One number; min = max | As today; today's vertex tests are unchanged |
| Edge | The offsets of the trimmed curve's points | Line: its two ends, exact. Circle or ellipse: closed form. Spline: bounded |
| Face | The offsets of the face's points, not the surface past its edges | Planar: its boundary's extremes. Curved: boundary plus interior extremes, bounded from both sides as `FaceLean`'s run is; refuses typed where the bounds straddle `v` |
| Body | The union over its faces | See below |

- **Spline faces stop refusing wholesale** (`Unreadable`). They answer wherever the bounds decide.
- **Body.** Today it refuses `WholeBody` because "a body has no point". Under the set definition it has an answer, so the refusal no longer earns its place. I would admit it (likely, minor).

## Worked example: unit cube, reference = floor (outward normal −z)

Offsets: floor 0, top −1, each wall the interval [−1, 0].

| Written | Today (walls' origin at mid-wall) | After PR 6972's origin move | Proposed |
|---|---|---|---|
| `offset ≈ −1` | top | top | top |
| `offset ≈ −0.5` | 4 walls | none, or depends on which end the segment starts | none: walls are a decided no |
| `min < −0.5` and `max > −0.5` ("crosses mid-height") | not sayable | not sayable | 4 walls |
| `max ≈ 0` and `min ≈ −1` ("spans floor to top") | not sayable | not sayable | 4 walls |
| `max < −0.9` ("wholly beyond 0.9") | top | top plus walls, by accident | top |
| `min ≈ −1` ("reaches the top plane") | top | varies | top and 4 walls |

No answer depends on a stored origin, on which end a segment starts at, or on the frame.

Existing uses read as follows.
- **`test_document`'s "behind the top by 0.9 → floor"** becomes `max < −0.9`.
- **The rocker's slab** becomes `min > 0`, `max < KEY_SLOT`, `min > −KEY_W`. It is correct today only because those line edges are parallel to the reference planes.
- **The bud's base rim** (`offset ≈ 0`, a circle in the plane) is unchanged.
- **The guide's cube example** (`≈ −1 → top`) is unchanged.

## Alternatives, as final states

- **A. An intrinsic point** (area centroid of a face, midpoint of an edge).
  - Makes true: equivariant, and it restores "≈ 0.5 finds the walls".
  - Why it lost:
    - It is a proxy (`[intrinsic.meaning]`). An L-shaped wall, an annulus and a wall with a window all answer at a point that says nothing of where the face is, or that is not on it.
    - A centroid is a mean. Moving a thin face's boundary by under ε can move it by far more than ε, which `[intrinsic.epsilon]` rules out as something to decide against ε.
    - It still cannot say "wholly above" or "reaches".

- **B. Every-point only.** Keep one atom, read as "every point of the entity is ≈ / > / < v".
  - It is the subset {bare ≈, `min >`, `max <`} of the recommendation. It is coherent and has the fewest words.
  - Why it lost:
    - "Crosses", "reaches" and "rests on" stay unsayable. The walls-at-mid-height intent that started this issue is one of them.
    - `>` would quietly mean `min >` while `<` means `max <`: one word with a hidden end. PR 11282 removed that fault from `gap`.
  - If Ev wants the smallest surface, this is the fallback. It is forward-compatible with the recommendation.

- **C. A measure's bare word, refusing where min ≠ max.**
  - Why it lost: any filter over "all faces" of any real body refuses on the first non-parallel face, so the atom is unusable as a filter. And the refusal is false: nothing is undecided about a wall not being "at 0.5".

- **D. Quantifiers (`all` / `any`) in place of ends (`min` / `max`).**
  - For > and < the two are the same thing.
  - For ≈ they differ: `any ≈ v` is "touches or crosses the plane at v", while `min ≈ v` is "rests on it".
  - Each says something the other needs a disjunction for. I chose ends because Ev chose `min`/`max` for these numbers three comments ago, and a second vocabulary for one set is against `[one-way]`.
  - Unsure on this axis alone; it is cheap to reverse.

- **E. Leave it, and pin the origin conventions** (what BOXFINISH did).
  - Why it lost: this is the present state. It makes a construction detail an API promise. It already fails for a cap (origin moved by PR 6936) and for any tilted query, and for cylinder and line carriers no convention is even stated.

## Ratified text I would change

- **`docs/SELECT-DESIGN.md` §1, the "Decided" bullet** (ratified on PR 286, where the phrase "an entity's signed distance from a plane" was approved; the point-reading never was).
  - State the principle: a decided position atom reads the entity's own points, all of them and only them, as the measure `offset` does, and compares the end that the author names.
  - Mark as today's means: the reference is a planar face of the body.
  - This needs Ev. It decides what the clause means, and it couples the selector to PR 11282's form.
- **`docs/guide/selecting.md`** and the `GeomPred` docs follow, as descriptions.
- **No change to `[intrinsic]`**; this is an instance of it.

## Confidence

| Claim | Confidence |
|---|---|
| The selector should read the whole entity, never one point | sure |
| It is the measure's `offset` set with a named end | likely |
| No-one-answer is a decided no, not a refusal | sure |
| The bare word as sugar rather than a variant | likely, an implementer's call |
| Admitting bodies | likely |
| `entity_point` has one caller | sure (grep over `crates/`) |
| The pose side is sound | likely: read `read_off_body` and `Carrier::has`, not every mate consumer of a `Pivot` or `Point` |

## For the orchestrator

- **Dependency.** PR 11282 is open; its question 1 and 3 answers arrived as one "yes this sounds good!". If that PR's form shifts, this recommendation shifts with it. The `[ev]` PR here should cite it as built on.
- **Not checked.**
  - Whether LEVER's rebuild of PR 11261 already has a kernel-level "ends of an offset set over a face" that the selector can share, or still reads an `ExtentBall`. A ball bounds the set but is not its ends. The shared function may be REFS's to build in `topo::query`, and LEVER should be told so the two do not build it twice.
  - I ran no probe; everything is from reading.
- **Off the question, to file under `refs`.** The public read-back doors `face_frame` / `edge_frame` (Rust and Python) hand out the same raw carrier origin for a plane and a line.
  - Callers I read use only the component along the normal, which is the plane's offset and so sound: `test_north_star`'s `wall(at, axis)` and `lib_g14_split_walls`' `x0_wall`.
  - But the door lets a caller read the contingent in-plane part, where `PoseValue::Plane` deliberately does not ("no reader sees a point in the plane").
  - `crates/viewer/src/placement.rs`, `pncad-py`'s `pick.rs` and `demos/tour` call it; I did not read what they take from it.
  - Suggested row: "the frame read-back of a plane or a line exposes a point the carrier does not have". It is a `design: true` issue, not folded into this fork.
- **Stale tracker text.** The two rows naming `datum_distance` should be corrected when next touched.
- **Housekeeping.** I created no worktree or target directory; nothing to clean up.