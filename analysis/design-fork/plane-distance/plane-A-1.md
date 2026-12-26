# Report: what a selector's distance from a plane means

## Recommendation

**A selector asks about all of the entity's points, in the words PR 11282 gives to measures. An entity has a set of offsets from the face, one for each of its points. The rule compares the least of them, the greatest, or, where one number is meant, both.**

Write `offsets(x, from f) = { s(q, ⟨f⟩) : q ∈ x }`. Here `⟨f⟩` is the whole plane that the reference face `f` lies on. `s` is the signed distance along `f`'s outward normal, so it is negative inside the material. `x` is the entity as it ends: a face with its edges, an edge between its ends, a vertex, or a whole body.

| Rule | Holds of `x` when | In words |
|---|---|---|
| `offset(from f) = v` | min = v and max = v | all of it lies at v |
| `min offset(from f) > v` | the least is above v | all of it is above v |
| `max offset(from f) < v` | the greatest is below v | all of it is below v |
| `min offset = v`, `max offset = v` | that end is at v | it comes down, or up, to exactly v |
| `max offset > v`, `min offset < v` | that end is past v | some of it is above, or below, v |

A bare `offset > v` can't be written. In PR 11282 the bare word needs one number and refuses where there is none. In a selector it could mean "all of it" or "it is level, and above". The author writes `min` or `max`.

**It is the measure's question with a different kind of answer** (sure).
- A measure has to give a number, so it refuses where the bare word has none.
- A selector gives yes or no. A wall that runs from 0 to −1 certainly does not lie at −0.5, so that is a definite no and never a refusal.

**When it refuses:** only where the geometry leaves the yes or no open.
- An end that decides the answer lies in the sliver band (between ε and K·ε from the stated value).
- The kernel can bound the end only from both sides, and the two bounds answer differently.
- `offset = v` is already no once either end is definitely off v, even if the other end is undecided. `FaceLean` follows the same rule.

**Shape** (names are today's means): `GeomPred::Offset { from: StableName, is: OffsetIs }`, with `enum OffsetIs { At(Formula), Min(Cmp, Formula), Max(Cmp, Formula) }`. In Python: `GeomPred.offset(face, v)`, `min_offset(face, cmp, v)`, `max_offset(face, cmp, v)`. `PlaneDistance` goes.

## The principle, and why this is right as a final state

- **`[intrinsic.meaning]`, `[intrinsic.contingent]`.** The answer is a function of the entity's points and the reference plane. Where a construction stores a plane's origin can't reach it. PR 6972's choice of a wall origin stops mattering, and `entity_point` is deleted, so no later reader can lean on it.
- **`[intrinsic.epsilon]`.** "At v" means that every point is within ε of v. Today it can hold of a face that has one point there.
- **`[one-way]`.** One vocabulary and one kernel read serve selectors and measures. If the selector kept "distance", it would keep the word whose double meaning Ev questioned on 11282 at 01:41.
- **It survives subdivision.** `offset = v`, `min > v` and `max < v` hold of an entity exactly when they hold of every piece of it. A split or an extra seam therefore can't change what they pick. The other forms are about an end of the entity, and lack this (see Costs).
- **It needs fewer refusals.** A spline face is refused today for having no stored frame, and a whole body for having no point. Both have offsets. A body gets an answer, and a spline gets one wherever its bounds decide.
- **It removes an impossible state.** The prepared atom holds a general `PoseValue` with an `unreachable!` for a direction. It should hold the plane.

## Worked example

A 1 m cube, with the floor's outward normal pointing down. "0.5 above the floor" is written −0.5.

| Rule, from the floor | Today | Proposed |
|---|---|---|
| at −0.5 | the four walls, because their origins sit mid-wall; none, had PR 6972 kept its first origins | nothing: no face lies there |
| at −1 | the top | the top |
| all of it nearer than −1 (`min > −1`) | floor and four walls | the floor only, since the walls reach −1 |
| some of it nearer than −1 (`max > −1`) | can't be said | floor and four walls |
| comes down to the floor (`max = 0`) | can't be said | floor and four walls |

By kind:
- **Vertex:** one point, so nothing changes.
- **Straight edge:** its two ends.
- **Circular edge parallel to the reference:** one number, unchanged. This is the boss-plate case the code cites.
- **Circular edge across the reference:** centre ± radius. Today it answers with its centre, which is not on it.
- **Cone:** today it answers with its stored origin, which need not be on it.
- **Sphere or torus:** the point facing the reference where the trimmed face holds it, otherwise an extreme on the boundary.

## Costs

- **"The hole centred 20 mm from the wall" stops working** (sure). Today a rim or bore answers with its centre or axis, by accident of the stored frame. Under the proposal a 5 mm rim is written `min = −25` and `max = −15`.
  - The proper form is 11282's `project(x, onto axis)` as the subject.
  - I found no caller that needs it, so I would mark it *Not yet* in SELECT-DESIGN and not build it.
- **A round wall built as two half faces is two candidates.** From a side wall, `min offset = v` can pick only the half that holds the nearest line. The "all of it" forms aren't affected. LEVER's row for picking a round wall whole is the general cure.
- **Signs stay easy to get wrong.** Inside the material is negative, as in 11282.

## Alternatives, as final states

1. **Only the three "all of it" readings: the present shape with a new meaning.** This is the close second.
   - For: it is smaller, always survives subdivision, meets every caller I found, and `min`/`max` could be added later.
   - Against: `offset > v` would mean "every point" in a selector, while the same text refuses in a measure. "Reaches the floor" can't be said. The kernel has to find both ends for `= v` anyway, so leaving the others out saves nothing.
   - If Ev prefers it, spell the arms `min >` and `max <`.
2. **A point the face intrinsically has (its area centroid).** It is stable. But it still calls a wall "0.5 above the floor", it need not lie on the face, and it moves when an unrelated hole is cut. It is a proxy, which `[intrinsic.meaning]` rules out.
3. **Refuse every entity that has no one offset.** Any rule over all the faces of a box would refuse at the first wall. The question does have an answer there: no.
4. **Read only faces parallel to the reference, and never match the rest.** `offset = v` already gives this. As a rule for all comparisons it would silently drop a slanted face that lies wholly above.
5. **Leave it, and fix the origin convention.** That is today, after BOXFINISH's ruling. The answer stays a convention, and stays wrong for a slanted face.

## Premise check

- The brief is right on faces, and the fault is wider. Edges have it too: a line's stored origin is equally arbitrary, and a spiric edge (a plane section of a torus) answers with its torus's centre.
- **`entity_point` has one caller, the selector** (sure, by grep). That settles the row's "Not checked".
- **The mate and pose side is sound here** (sure for planes and axes, by reading). `eval/wire/pose.rs` turns a planar face into normal and offset, and a cylinder into its line, so the origin drops out. The points it reads (centres, apexes) sit behind a check that the carrier has one. I did not read that check's table.
- What does lean on stored origins is `eval/measure.rs`, which 11282 and `a-measure-is-read-where-its-faces-carriers-are-stored` cover.
- `face_frame` and `edge_frame` honestly report a stored frame. `docs/guide/selecting.md` should add that a plane's origin is any point of the plane.

## Ratified text

- `docs/SELECT-DESIGN.md` §1 says "an entity's signed distance from a plane, compared with a stated length". This came with PR 286. Ev approved that PR as a whole ("not very confident in my judgments here (going quick, it's late)").
- The reading by stored origin was not in what I read of that PR. The code comment says that the design "under-specifies this". So Ev never ruled on it (likely: I read the PR's body and comments, not its full diff).
- §1's sentence should change to the rule above. GS-Q6, measuring from the body's own face, stands.
- **Does it need Ev?** Yes, briefly: it changes what a ratified clause decides. Two questions:
  1. Does a selector use the measures' `offset`, with `min` and `max`? (yes)
  2. Are all the `min`/`max` forms offered, or only the "all of it" ones? (all)

## What to build, and its order

- **One read in `topo::query`**: an entity's least and greatest offset from a plane, each bounded below and above. LEVER's `min offset` and `max offset` take the same read, so agree with LEVER who builds it.
- The parts exist:
  - `face_cover(..).range_along` bounds from outside, and its docs call it exact on segments and conic arcs.
  - `geom_brep::extent::decide_between` decides on two bounds, as `FaceLean` does.
  - The inner bound has to be written: points of the face, plus the trimmed-face test on spheres and tori.
- **It depends on 11282.** That PR is unmerged. Ev's last comment (06:29, "yes this sounds good!") reads as agreement, but does not say which question it answers. If the words change there, they change here. The meaning doesn't depend on them.
- **One corner to settle with LEVER.** 11282's bare offset decides `max − min` as zero and then compares the mean. Mine asks that both ends be within ε of v. They can differ only within the sliver: a spread of 1.5ε centred on v passes mine and not theirs. The two should share one test, and I'd argue for "every point within ε" as `[intrinsic.epsilon]`'s own words.

**Tests, from reading only; nothing was run.**
- `test_selectors.py`: the `Greater −1` row goes from 5 faces to 1.
- `lib_sel1_geoselect.rs`: `an_unreadable_candidate_refuses_typed` flips, since a body now has an answer.
- These should hold with the arms respelled: the keyhole creases and bud base rim in `test_north_star.py`, the rows in `test_document.py`, and `lib_g14_split_walls`. In the last, the kept chords span −2.5 to −1.5 against the stated −1.25, and the dropped ones −1 to 0.

## Confidence

- An entity is all its points, and a wall is a "no": **sure**.
- The measures' words, and one shared read: **sure**, given 11282.
- All `min`/`max` forms over alternative 1: **likely**.
- No bare `>` or `<`: **likely**.
- Bounds tight enough on every analytic face: **unsure**. `FaceLean` still has a *Not yet* for loose bounds, and a loose bound here refuses and never answers wrongly.

## Off the question

- **A conjunction's refusal depends on the order its atoms are written.** With one atom undecided and another definitely false, one order refuses and the other says no. A false atom settles a conjunction in any order (`[intrinsic.contingent]`). SELECT-DESIGN §2 states the order rule. The earliest commit I found for that phrase is `aba416bf39`, agent-authored, 2026-12-24. It belongs in `work/refs/`; I have not filed it.
- `selector-has-no-sharp-edge-atom-…` and `adjacent-kinds-cannot-tell-…` cite `datum_distance`, which no longer exists. Their call sites now use `plane_distance`.
- `pose_distance_sign` has no other caller and can go with the atom. `pose_distance` stays, for the mate solver's lever.

I made no worktree or target directory and changed nothing in the tree.
