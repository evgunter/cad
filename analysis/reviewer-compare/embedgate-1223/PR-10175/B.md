**Review report, PR 10175** (head ce410eaf0e)

**Verdict: APPROVE-WITH-FIXES.** I found no way to a wrong certificate. One new refusal can fall on a pair that was not read as wrong.

## Findings

**1. MAJOR. `Narrow` refuses two faces that part, because of a short edge elsewhere at the vertex (claim 5).** `tied_faces.rs:522`, `:622-637`. Likely. Demonstrated on `Sector::read`; not on a whole body.
- An open rim's Zero has to hold over the rim's own edge (`above`). A Zero *inside* the sector (a cut ray, or a wedge's `least`) is read at `arm` alone, and `arm` is the least extent of all four corner edges, including edges that bound no part of the sector.
- With both rims 1 m, arm 0.1 mm, relative curvature 100/m or 10/m at the rims and 0.1/m between, the answer is `Err(Narrow)`. The faces part by 5 cm over the rims' length. With arm 1 mm or 1 m the same form is kept `Positive`.
- The same input at a rim straddles and keeps no fact, so the two readings treat one situation differently. The refusal text ("stay within the tolerance of each other beside it") is then untrue.
- It needs strongly unequal curvatures and two open rims. The arm length scales as √(2ε/κ): at ε 1e-6 and κ 0.1/m it is about 4.5 mm.

**2. MINOR. `Cross` is reported for faces that do not cross (claim 5).** `tied_faces.rs:622-637`, the arm `rim == Sign::Zero => Ok(mixed)`. Sure; demonstrated on `Sector::read`.
- If the first rim reads Zero and the mixed value is decided, that value is taken as a side without asking `least()`.
- Forms `sin²(θ−d) + lift`, nowhere negative, over a 1 rad sector give `Cross` at every d I tried from 1e-7 to 3e-5, at lift 0, 1e-10 and 5e-10. At d = 0 they give `Narrow`.
- They would be refused either way, but a near-touch along a ruling is told "pass through each other", a defect. In a 60,000-pair random run, 21 `Cross` answers had no opposite sign in my samples. I put them down to this and did not trace each one.

**3. MINOR. The narrowing's stated bound is not what is computed (claim 3).** `tied_faces.rs:19-24`, the row's "Built" note, and the PR body ("the most the wrong side could reach along that rim, over the edge as trimmed, is within ε"). Sure; reader run, geometry computed by formula.
- The length is the edge's reach, but the curvature is taken along its *tangent*. An edge that bends within the face leaves that direction.
- Two unit cylinders at right angles, open rim leaving along the zero direction, 0.5 m long with geodesic curvature 1: the fact is kept `Positive, [Crease, Zero]`, while the second face is 6.4 cm on the wrong side at the rim's end. The faces really cross there, and tier 3 passes them.
- No certificate follows. `arc_pencil` on such bent rims (four bends, two reaches, `held_apart` true and false) refused all 16 times. The text should claim only the tangent's sagitta, or the reading should include the bend.

**4. MINOR. "The question, finding none, refuses there and names the vertex" is not true at a node shared alone.** `tied_faces.rs:30-31`, `README.md` ("If tier 3 has no such fact, it refuses"), PR body. Sure; by inspection. `vertex_pencil` returns `None` with no fact, so the pair goes on to `Split` with arm `Departure`. PR 9909's ruling asks for a refusal naming the vertex. Either build it or mark it *Not yet*.

**5. MINOR. Three checks have no row that goes red (claim 8).** Sure; run.
- `one_pencil` over the corner in `vertex_pencil` (`injective.rs:25162`), which is the residual bound the proof rests on. Dropping it passes the focused rows at all three ε and the sweep witness.
- The tangent-plane test (`tied_faces_plane`), ignored.
- `arm` read from above instead of below.
- The last two also pass 1,507 topo lib rows (tier3, validate, injective, clearance, link) at the default ε, and the two sweep rows.
- The along-the-edge residual is caught only at 1e-6, as the PR body says.

**6. NOTE.** The body's reason for the narrowing (valid bodies with a micrometre-long open rim) applies equally to two short open rims with no crease. Those are still refused `Narrow`. The ratified text allows it, but the body should say so.

**7. NOTE.** Only the pencils hold their side to tier 3's. Earlier separators in `first_order` certify a tied pair without looking at the fact. That is sound, since each proves its own side, but "the question holds what it proves to that fact" is broader than the code.

## Claims

1. **Holds, apart from 2.** 60,000 random pairs of plane, cylinder, cone, sphere and torus, both senses, sectors to 6.1 rad: no kept side disagreed with sampled heights. 100,000 random corner overlaps, including about 11,000 with two sectors, matched sampled membership.
2. **Holds.** About 4,000 random node pairs across six seeds, 536 of them truly crossing: 469 certified, none crossed, none certified against a wrongly stated side. Fixtures with both normals one way answered differently by order; `arc_pencil`'s docs disclose that.
3. No wrong certificate; see 3.
4. **Holds** by derivation (the residual over `r` bounds metres because ρ + r ≥ r) and in 170 certified node-alone pairs. See 5.
5. Fails in 1 and 2. The crescent's `Narrow` is right.
6. **Holds.** Mutants on close order, the inner Zero and in-band `floor` go red.
7. **Holds** by inspection: same operations, same order; link rows pass.
8. 24 of my 28 mutants go red at the default ε, one more at 1e-6.
9. The re-aimed rows hold what they claim. Text: see 3, 4 and 6. `work.py lint` passes.

## Ratings

- **Idiom and structure: 4.** One form, one reader, and `Blank` keeps "did not answer" apart from "wrong".
- **Test quality: 4.** Rows state what turns them red and mostly do; the pencil's main residual does not.
- **Honesty of docs and comments: 3.** Deviations are disclosed, but 3 and 4 state guarantees the code lacks.

## Style

- **Q1, likely (matters most).** The `deep` closure and its `held_apart` guard are written twice, `injective.rs:25003` and `:25167`. The sign, residual, depth and side sequence is parallel in `arc_pencil` and `vertex_pencil`, so a fix to one can miss the other.
- **Q1, unsure.** `Tie`/`TiedVertex` and `TiedPair`/`TiedFaces` are two parallel fact families, each with its own graft, turn and mirror code in `rest_facts.rs`.
- **Q5, sure.** `tied_vertex_errors` now also runs all of `tied_faces_errors` as its last line; its name and doc header do not say so.
- **Q7, likely.** `TiedFaces::arm()` is public and I found no reader. A fact described as "a sign, never a size" invites misuse by carrying one.
- **Q2, unsure.** `WedgeForm::least` is documented as the form's extreme. It is the value at the turning direction of the unnormalised form: right sign, not the least unit value.

**Exercised:** Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only around the pencils.

## Not checked

- Whole suites, `mesh`, `editor-core`, `step-import`, and the PR body's test counts.
- A whole body reaching finding 1 or 2.
- Mirrored, turned and grafted bodies beyond the existing lens row and its mutants.
- "No body main accepts is refused", beyond the reader; I ran no comparison with main.
- `every_withdrawn_tolerance_stays_withdrawn` was red here. It is already filed as red on main.
- All runs were on a scratch build with switchable mutants and debug info off; the tree is restored and nothing was pushed.
