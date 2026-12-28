**Verdict: APPROVE-WITH-FIXES.** I found no crossing pair certified and no valid body newly refused. The one fix that matters is a false statement: a boolean does make a body that needs the arc's half.

## Findings

**1. MINOR, sure, demonstrated: "No body is known to need it" is false.**
`work/embedgate/a-cut-corners-curved-half-…md:16`, and the PR body under "What it does not read".

- **`A`:** the outline (−1,−1), (1.2,−1), (1.2,1), (0.8,1), then a hollow arc of r = 0.2 up to (0.6,1.2), then (−1,1.2), over z ∈ [0,1].
- **`C`:** its top is `y = 1` for x > 0.8. For x < 0.8 it falls along an arc of radius ρ tangent at (0.8,1). It spans z ∈ [0.25,0.75].
- **`A ∖ C` refuses** at ρ = 0.3 and 0.15, at rest and turned: `EmbeddingUncertified { Uncertified, shared: Vertex, arm: Departure }`.
- The other five ops build at the closed-form volume.
- With this PR's reading switched off it refuses the same at three of those four poses; the fourth hit my time limit. So this is a pair still lost, not a regression.
- I infer from the two face keys and the shared-vertex refusal that the pair is the pocket's floor or roof against the hollow wall. I did not print the surfaces.
- The recipe belongs in the tracker row, and its P2 should be looked at again.

**2. MINOR, sure, by inspection: the pages that state what is conceded were not updated.**
A cut half now adds its corner's offset to the depth (`one_depth`, `injective.rs:26845`). Three texts say otherwise or leave it out:
- `crates/topo/README.md:888`: the shared vertex's error "is held within ε separately".
- `injective.rs:26957` (`held_to_facts`): "not summed with it".
- The module doc at `injective.rs:329` and `:460`: a cut corner is conceded "under that piece pair's separator", and the list of carrier concessions names a sum only for the rim's cylinder.

The code is the stricter side, so the text is what needs changing. The README is a design page. This looks like rewording after a code change, but check that against the sign-off rule.

**3. MINOR, sure, demonstrated: three things the change relies on have no row.**
- **The `x.face != y.face` guard** (`:29912`). Removing it leaves all 1,098 `injective::` tests green. By inspection it changes no verdict: only planes are cut, and a plane signs nothing of itself across. So it is a saving of work, or dead, while its comment reads as a soundness condition.
- **The sine across a cut half** (`parts([t.sine])` in `tangent_side`). Dropping it for `Part::Cut` leaves the new row and the 75 neighbouring rows I ran green.
- **The moved corner off the carrier.** The new row's two edges always start at one point, so no row reads a corner that was moved back for the strip. With the move removed the new row stays green; only the older plane rows go red. My own sweep covers it (below).

**4. NOTE, sure, demonstrated: the PR body undersells its evidence.**
It says the 108 results were counted on a prototype and "the rows here ask the 12 pairs and the pocket". `a_box_along_an_inflection_ruling` asserts all 108 results sound (nine spans, two poses, six ops, no pinned refusal). It passes on this head at ε 1e-9, 1e-6 and 1e-12.

**5. NOTE, likely, by inspection: one corner has two tolerances.**
Read as `Part::Whole`, a corner may stand ε off and ε deep. Read as `Part::Cut`, the two share one ε. A corner a hair either side of straight therefore changes allowance. This is conservative, and it is not said where a reader would look.

## The claims

1. **The two halves hold the face: held.** What neither quadrant holds is the triangle at the moved corner that `present_cut_corner` already discloses.
2. **Parted from the whole other face: held, by inspection.** All of that face lies on its carrier, so its own pieces, cuts and rims do not matter.
3. **The fact is the half's own: held.**
   - The filter matches edge, end and face. Every edge not decided to leave against the half is asked, and at least one must exist.
   - Asking the opposite way, asking every edge, or dropping the facts each turn the row red.
   - A face passed twice at the vertex is not cut at all, since a cut needs exactly two walls. That is by inspection.
4. **One ε: held on the cylinder, by demonstration.** The offset is measured to the carrier at the corner as moved, and the depth is taken from the same corner. The plane, sphere and torus formulas are distances. A cone's is one only up to its gradient, which is divided out, and its side facts are never read. A spline has no carrier here and is refused. I read those and did not run them.
5. **The shared function: no difference found.** The guard, pieces, order and once-only reading of the old stage are kept. Switching that stage off turns `a_ledge_over_a_wall_hung_from_its_plane_is_parted_on_the_tie_alone` red, so it is still covered.
6. **The arc's half:** see finding 1.
7. **Bodies: no wrong verdict.** See below.

## What I ran

**A random sweep of the row's fixture**, against my own `f64` measure of how deep the wall's arc enters the face:
- 12,000 draws, each in both orders. They varied turn, wall radius 0.05 to 3, edge length, offset within ±ε, and tilt. A third of the draws also bent the corner off straight, and another third added separated edge ends as well.
- About 9,200 readings certified, none deeper than ε; the worst was 0.998 ε. No verdict depended on face order.
- An earlier run showed four readings over ε. Those came from an error in my measure and from inputs past ε, both since corrected.

**Bodies:**
- Three radius pairs, four spans, generic turns, six ops: 72 of 72 build at the closed-form volume at each of 1e-9, 1e-6 and 1e-12.
- The box's top moved by −20 ε to 1000 ε: no wrong volume.
  - At 1e-9, `A ∖ B` at −20 ε refuses on the pair budget.
  - The other refusals there, and all of those at 1e-6 and 1e-12, come from the boolean before the gate.
- Boxes tilted 15°, 40° and −60° about `y`: every op refuses in the boolean's classification (`ClassificationInvariant`), before this code. That may deserve its own issue.

**Mutants, on the new unit row:**

| variant | result |
|---|---|
| carrier not asked | red |
| no fact asked | red |
| every edge asked | red |
| the opposite way asked | red |
| the two errors not summed | red |
| offset subtracted from depth | red |
| cut pieces read as whole | red |
| second face's pieces never set aside | red |
| face guard removed | green |
| sine dropped | green |
| corner not moved | green (older rows red) |

The PR's two body rows pass at all three ε. With the change off the pocket row goes red; the other body row had not finished at my limit. Both body rows stay green when the errors are not summed, so only the unit row guards that.

## Ratings

- **Idiom and structure: 4.** The stage was shared and not copied, and the change is small.
- **Test quality: 4.** Refusals outnumber certifications and each named mutant goes red. Finding 3 lists the gaps.
- **Honesty of docs and comments: 3.** The limit is disclosed openly, but "no body is known" did not survive one try, and the concession texts are stale.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q6, Q7. The first two matter most.

- **Q4, sure.** `injective.rs:26859`: `tangent_side`'s doc still explains a parameter `half`, which is now `part`.
- **Q1, likely.** "Offset plus depth within one ε" is now written twice: `one_depth` (`:26850`) and `rim_cylinder_read` (`:27232`). "Value over gradient norm" is also spelled again beside `on_surface` (`:26397`). The rule for one ε has no single home, and finding 2 is the prose side of that.
- **Q1, sure.** The `place` closure is now in both `first_order` and `part_or_stand_aside`.
- **Q7, likely.** `Part` mixes two things: which way to ask facts (`Half`) and whether to sum errors (`Cut`). `part_or_stand_aside` takes `[Part; 2]`, so its type admits a `Half` it has no meaning for.
- **Q1, unsure.** "Two faces and not one" is spelled `two` in `first_order` and `x.face != y.face` in `cut_apart`.
- **Q2, likely.** `cut_apart`'s doc is now much longer than its body, and "why the fact holds for a half" repeats `held_to_facts` and `Tangent::toward`.
- **Q3, unsure.** `every_pair_an_inflection_rulings_fact_names_is_embedded` skips results that do not build (`:276`). A gate refusal therefore shows only through the pinned count of 12, not as a refused pair.

## Not checked

- Torus, sphere and cone walls against a cut half, by running.
- Whole suites, the PR's red counts, clippy and the gate scripts. `work.py lint` passes.
- `sweep`'s `all` binary: I ran the PR's rows and the inflection box in a small binary of my own.
