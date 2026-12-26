# Designer A, round 3

**1. A corner cites its two pieces, each by its line: `Between { step, from, to }` (likely). I move back, to B's amended form.**
**2. B's amendment is right, and the face is the right reach (likely). It needs two additions.** By reading only; nothing was run.

## 1. The corner

**What moved me.** I left `Between` because a stretch in it renames an untouched corner. B's amendment removes that. Then two facts count against the body vertex. It inherits a silent fault, and it says how the corner was made, not where it is.

| | `Between`, by lines | The body vertex's name, plus `Seam` |
|---|---|---|
| corner filleted on the **body** | refuses: the arc is between them | refuses: the vertex is gone |
| corner filleted in the **source sketch** | refuses | **moves in silence**: a fillet takes no piece from the legs (N1), so the drawn vertex "where `b` starts" is now the arc's end |
| side notched far from the corner | unchanged | unchanged |
| keyed bore, two slot sides on one arc | no tie: the sides are two walls, so two lines | no tie |
| circle cut by one straight side | no tie: `(arc, side)` and `(side, arc)` | no tie: a `Crossing` that `Enters` and one that `Leaves` |
| closed edge | `(e, e)`, the same form | needs the second form: no name may cite `ConventionalVertex` (N2) |
| upstream of a union | unchanged where the two lines are | unchanged, but `Merged` where another member has a vertex at that point |
| two cuts whose walls meet there, reordered | unchanged | renamed: `Crossing { edge, face }` holds the first cut's edge and the second's wall |
| which corners bound a run | read off the names, if no side of the loop is divided | needs the evaluated pieces |

- **The two-cuts row** is my derivation from `Crossing`'s fields and the rule that a cut passes on what it continues. I did not find a test of it.
- **What a tie needs.** The loop must pass from line `a` to line `b` twice in the same direction. A straight side and a circle meet once each way, so they never do. A flat on a round bar has two sides of one name (both `Seam(flat, wall)`), and its four corners still differ, since the end faces come between. It takes two curves that cross four times, as an ellipse and a circle cut through each other: *rare*. There `Crossing` ties too, two entering and two leaving. The body vertex does better only where that shape was *drawn* piece by piece, and there each piece has its own line, so `Between` does not tie either.
- **What a person loses at a tie:** a selection of one such strut refuses as `Ambiguous`, and is repaired by a feature that tells them apart. Nothing moves in silence.
- **Where `Between` is worse.** The order comes from the face's outward side. Today a mirror marks no name (N1, *Not yet*), so a mirror put in upstream reverses every pair: a polygon's struts refuse, and the two struts of a D-shaped loop **swap in silence**. The rule in N1 (a mirror marks its copy) makes every line new, and so makes this loud. Link that gap beside the rule. *unsure* how the face read meets a mirrored body today; test it.
- **Bounds.** With a side divided, `(a, b)` does not say which stretch of `a` ends there. The reader must then answer "not known", never yes for both stretches. So `coincide` still wants the evaluated `ProfilePieces` in the end, and names alone serve the common case.

**Is either fine?** Nearly: they agree on every common edit of the body, and differ on the source-sketch fillet, which is common, and the closed edge. Neither is easier to reverse once documents are saved, since both persist. `Between` can gain a discriminator at a tie later and leave every other name alone. The body vertex would have to be respelled.

## 2. A stretch is stated where another edge of the face lies on the line

**Right, and moved by a case.** Take a hole with sides `a b c d`, read as "the hole at `b`". A rib is added across it, cutting `a` and `c`. The face now has two holes, and the loop holds one stretch of `a`. Under my rule its wall is still `[a]`, so a selection of all of `a` holds on half of it in silence. Under B's it refuses, as PR 10510 asks.

**The face is far enough.** A line's name cites the faces it is between, so another edge on it borders this face or a piece cut off from it. In the second case the face itself was divided, and the profile's own read of it answers first. Reaching for the whole body would rename walls for a cut on a piece of the face that the author did not pick, against NS3.

**Two additions:**
- **A merged edge that lists the line counts as on it.** With `a` in two stretches and one of them grown into `Merged{a, x}`, the lines differ, so B's wording leaves the other as bare `[a]`. PR 10510's `denotes` refuses there, since a part runs on past the edge. `NameTable::sets_listing` already answers this.
- **A closed edge has no ends to state, so it is cited bare.** A ring with a flat ground across its top has two circles of one name on one face. They are two loops, so the step id tells their walls apart. (The hole read by that name is `Ambiguous`, since the body ties the two; the outline read is not.)

**What it renames that it need not:** a wall in one hole when the *other* hole's stretch of that line comes or goes, as when that half is filled in. The wall did not change, and its selection refuses. That is the cost PR 11176 already states, now reaching across loops. It is loud, and needs a side divided between two loops, so I accept it.

**For Ev:** one question with the wall rule, beside PR 11176: *a wall is named by the edge it came from, and says which stretch where the face holds more of that edge; a corner is named by the two edges it lies between.* If Ev chooses "always state the stretch" there, walls follow and corners do not change.
