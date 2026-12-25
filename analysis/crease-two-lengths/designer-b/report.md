# what makes an edge a crease when part of it lies within the band

## Recommendation (likely; the core rule: sure)

**An edge's class is decided by two numbers: the farthest its faces lean to the convex side anywhere along it, and the farthest they lean to the concave side. Each is read against the ordinary band.** It asks nothing about ends, dips, order of closing, or how long a stretch lasts.

Terms. The *margin* `m(x)` at a point of the edge is how far the faces part there, signed, + for convex. `P` is the largest `m` along the edge and `N` the largest `−m`, neither below 0. *Zero* means ≤ ε, *decided* means > 10ε, and the *band* is what lies between.

| | N zero | N in band | N decided |
|---|---|---|---|
| **P zero** | tangency | undecided | concave crease |
| **P in band** | undecided | undecided | undecided |
| **P decided** | convex crease | undecided | mixed: refuse, or cut at the flat turn (PR 10571) |

This is the sentence Ev approved on PR 9884 ("part decidedly on the convex side and are nowhere more than ε on the concave side"), with the end/between distinction removed. That PR's body disclosed the distinction as refusing "more than it must".

**One condition comes with it (sure that something must hold it).** The class says nothing of whether the material is sound where the faces are *folded* (outward normals opposed: a blade or slit of no thickness). At a vertex the tied-vertex reading holds a fold. Between the ends only the refusal of dips does. So check 4 must ask it as a question of its own (section 3).

## 1. The premise, corrected

- **The defect is not in how the approach is computed. The rule itself cannot be computed consistently.** "Concede at an end, refuse between" makes the verdict depend on whether a hump between a vertex and a dip reaches 10ε. Take margins 0 → h → 5 → 100 (in ε). At h = 9 the dip belongs to the end's approach: crease. At h = 11 it lies between: refused. **The more the faces part, the less it is a crease.** Every box with 10 inside `h` straddles that. To be consistent it would have to prove which side of 10ε the hump is on, which the band exists to leave open. Mending `Approach` (another stop, the lean asked twice, a finer cut) keeps the inversion.
- **Finding 2 has the same root.** `parted` extrapolates the end's order to where the first *decided* piece begins, which is a place the cut chooses. With nothing to extrapolate, the example edge is a crease from its first read, with or without the knot.
- **The order at an end carries no information the rule needs.** It separates `m = 0` on the first stretch from `m = 10⁻⁵ε·x`, a distinction finer than ε ([tolerance.epsilon]).
- **The square–circle–square row.** The class rule lets its seam read as a crease. Since PR 10745 a body no longer needs a class where the normals agree, so step 3 of `restfront/a-joint-a-hair-off-tangent…` would also let the body stand. The class is still needed there for the fillet and the mark, and because "mixed" is false of that seam.

## 2. Why this is right, as a final state

- **No cut in the definition.** `P` and `N` are extremes over a set of points. Knots, pieces and station schedules can only affect how tightly they are enclosed.
- **A certified box speaks for its members.** Read each number by subdivision: zero once every piece's upper bound is ≤ ε, decided once any piece's lower bound is > 10ε. Halve, in whole rounds, each piece that could still raise a number not yet decided. A member's bounds sit inside the box's on every piece, so by induction it halves a subset of the pieces, spends no more, and reaches the box's answer. This needs inclusion-monotone arithmetic and the same first cut.
- **Monotone in the geometry.** More parting on the crease's side never loses a crease.
- **One record at every cut.** A crease records two answers: N zero, P decided. A longer spline arm only raises P, while the lean is read at the reach. So the claim on `WedgeWalk::contact_read` (review A, m1) becomes true.
- **Special cases that go:** `Approach`, `parts`, `parted`, `EndFactor`, `ContactRead::EndOrder`, `Ends`, `CreaseCloses`, `closes_at`, `Tier3Facts::closes`, and the test that delays "mixed" beside an unread end. A closed rim and an apex need no words of their own.

**Experiment** (my Python model of this reader on Bernstein forms, not the kernel: `d2/two.py`, `two65.py`, `fade.py`):

| Tried | Result |
|---|---|
| Brief's box `h ∈ [8,15]`, and members 8, 9, 11, 13, 15 | all crease |
| Brief's knot example, whole and cut at 0.25 | crease both ways |
| Ends at −0.9ε, −2ε, −20ε | crease, undecided, mixed |
| 25,000 drawn covers, 55,638 box–member pairs where the box decided | 0 disagree |
| 150,000 recuts of members | 3 differ |
| Creases checked against 33 samples a piece | 0 false |

The recut differences are not zero, and should be told to Ev. When I put the maximum within 0.01ε of 10ε, 16 of 2,001 recuts differed: enclosure slack at a threshold, giving "undecided" against an answer. It shrinks with depth and no finite reader is free of it.

## 3. The fold

The rule on the sine alone would accept an edge whose faces fold flat onto each other midway and open again. If they bend toward each other there, they pass through each other. PR 10571 measured that check 4 passes such bodies once cut, and `crates/topo/README.md` says no gate asks the embedding certificate yet. So nothing downstream catches it.

- **Final state.** This is a question about the *wedge*, not the class, and the README already states it (PR 10745: where the normals oppose, the blade's thickness, curvature signed, is past the band and neither sheet passes the other by more than ε). Check 4 asks it wherever the normals are not decided to agree and the margin is not decided. A vertex stays the tied-vertex reading's.
- **Until that is built**, check 4 leaves an edge undecided if it is folded, or not decided flat, in the band away from a closing end. **Do not spell "away from an end" as "past the first decided piece": that is the same defect again.** A spelling that keeps box and member alike: over every piece not decided past the band and not decided flat, up to the end it closes at, the margin is decided to fall steadily toward that end. A box that proves this proves it for each member. (likely; not tried)
- An ordinary lens tip passes, and a flat dip never reaches the question.

## 4. Who relies on the class

I read these at 42b0fae60c7 and ran none.

| Reader | Under this rule |
|---|---|
| `blend/battery.rs::resolve_link` (fillet side) | Needs one sign. Per PR 10403's own table, its arms take pairs of constant dihedral, so an edge with a dip is refused for its shape. An arm along a varying dihedral must ask for the margin its ball needs at every point. |
| Must-carry, the `TransverseNotIntrinsic` demand, `ContactMark` | Such an edge is an `Intersection`, marked `Transverse`. Right: a `TangentIntersection` would claim a tangency along all of it. |
| `certify::sample_wedge` | Already asks the whole edge. Where a numerically *found* curve lies near a dip stays the residual and tube checks' question, and they may refuse. (likely; tube path not traced) |
| `injective.rs`: carrier arm, `held_to_turns`, `lens`, `one_arc_node`, `closing_crease` | They re-sign each cell by an enclosure that excludes zero, so a dip refuses and is not passed. A flat dip therefore stays uncertified there until the plane-through-the-edge separator of `a-joint-a-hair-off-tangent…`. Reviewer B's finding 6 (`TurnContradicted` within a conceded lean) stands: a side whose lean is within ε must not be called a contradiction. |
| `rim_wedge.rs::rim_edges_convex` | Needs "never more than ε past the plane", which is `N` zero. (reviewers' reading, not re-derived) |
| Check 4 | Needs the fold question. **The only reader that needs what refusing dips gives.** |

**Nothing needs the end's order, or the refusal of flat dips.**

**`CreaseCloses` and the lens node.** Remove it. That unit must find pairs of faces tangent at a vertex with two, one or *no* shared edge, so it has to read tangency at the vertex from the two normals there anyway. With both rims shared, the relative curvature form is zero along each rim, so its sign in the sector is one mixed coefficient *at the vertex*. That differs from the crease's sign, which PR 9884 lets be opposite beside the vertex by up to ε. So the unit reads the coefficient once, past the band, as the row's "must refuse: a curvature inside the band" already requires, and may compare it with the crease's sign. Two numbers, so nothing is decided twice. The row's second bullet (take the sign from `Tier3Facts::closes`) should be rewritten, and EMBEDGATE told. (likely)

## 5. Ratified text to change (each needs Ev)

1. **C7, "An edge's ends are its vertices…"**: replace with the two-number rule. Drop "read at the next order", "orders one and two", and "A stretch within the band that lies between the ends leaves the class undecided". Keep the sentence that what lies within ε of a vertex along the edge is the vertex's: it is about breakpoints. The principle under PR 9374 question 4 survives, that an edge closing at a vertex is still a crease; reading one order down was its means. In "Stations can refute…", a smooth station no longer refutes a crease, wherever it lies.
2. **DESIGN `[edges]`**: "So does any locus that reads definitely transverse at some stations and definitely smooth at others, unless…" becomes: *so does one that is decided convex at one place and concave at another*. Provenance: PR 4907, where Ev agreed to refusing such edges as "making them illegal and then if they come up later investigating then how to handle this case better". The square–circle loft is them coming up. PR 10571 answered the turning half; this is the other half.
3. **DESIGN `[topology.conventions]`**: "A change is between two decided readings". A smooth reading is decided too, so this would ask for a vertex where a crease fades to smooth. Say: a change is from one side decided past the band to the other. Fading has no definite place, which is the reason given to Ev on PR 10745 for putting no vertex at an undecided stretch.
4. **`crates/topo/README.md`, "How the wedge at an edge is read"**: "It is a crease where no move within the band could… turn their surfaces tangent beside it" is false at every dip and every closing end. It is the meter *at a point* (PR 9727). Say so, and leave how the points make one class to C7.

## 6. Alternatives

- **A. Keep PR 10403's rule and repair the cut dependence.** Lost: the inversion in section 1 is in the rule. It could be made box-safe by refusing whenever the hump is not proven under 10ε, but more parting would still lose the crease.
- **B. Concede a dip only if it is an isolated touch, by its order there.** Refuses a crease that is exactly smooth for a centimetre. Lost: it tells `0` from `10⁻⁵ε`, it must locate the touch, and telling a dip from a long smooth stretch means reading a length, i.e. a minimum angle, which PR 9884 rejected. *Its best case*: a user may see "smooth for 1 cm, then creased" as two things. If Ev wants that, the door that knows its sections should place the vertex, and no reader should infer it.
- **C. Require the margin decided everywhere, ends included.** Refuses every box-corner fillet mitre (PR 9374, question 4).
- **D. A vertex at each dip.** PR 10571's text says no: "a crease that goes flat and returns to its own side has not changed".
- **E. Drop the class, since bodies no longer need it (PR 10745).** The fillet, the mark and the embedding certificate still ask for it.

**Reversibility.** Good: nothing is stored. Tightening later adds a refusal in one reader. The one-way risk is accepting folds, hence section 3.

**What a yes accepts that some may dislike.** A 10 m edge smooth for 9.99 m and creased for 1 cm is a crease. PR 9884 already accepts it where the smooth part touches an end.

## 7. For the orchestrator

- **PR 10403 should not land as it is.** Its evidence, rows and lens measurements carry over. Rows that expect a flat dip refused flip; rows on folded dips stay.
- **Depth.** A tangent dip off a halving point needs more than `DEPTH = 10`: depth 14 (29 reads) at a peak margin of 10⁹ε, and 19 (39 reads) at 10¹²ε. It is refused at 10. Only one or two pieces halve a round, so let `READS` be the cap. The square loft's dip may fall on a halving point, so it alone would not show this.
- **Wide boxes still need the identity.** An end that is exactly zero by construction can enclose hundreds of ε over a parameter box. Keep today's `conceded`/`Identity`, as a way to *bound the lean*: a coefficient proven zero contributes none, and the rest is bounded without it. That is where an order survives, as means. A dip with no such identity splits down to narrow boxes. (likely; my model has no identities)
- **Ask the whole-edge reader first, and the stations only where it has no method** (the turn bound). That removes the re-read in `corner_of`, the double log (review B, 3), and the escalation that never clears where a station always sits in the band (B, 10). The sign follows from the faces' senses (`convexity_of`). (likely)
- **PR 10099 is unaffected in kind**: it changes `m(x)`, not how the points combine. A lean and a parting stay two readings, from above and from below.
- **Suggested questions for Ev**: (1) the two-number rule with text changes 1 to 4; (2) that a fold inside an edge is the wedge's question, held by check 4. The rest is means.
- **Rows.** `a-margin-that-dips…` closes with the build. File the fold reading as its own row beside RESTFRONT's blade reading; the build must not land without its interim. File `DEPTH` if it is not taken with the build. I filed nothing.
- **Brief.** 42b0fae60c7 is not in `/home/user/cad`'s objects, only in the crease-ends checkout. The session scratchpad is shared between designers: I saw one file name there that was not mine, did not open it, and moved to `d2/`.
- **Not checked**: any kernel build, the tube near a dip, a real folded-dip body, `Sym`, `editor-core`.
