# Designer A, round 2

**Position.** Door: the `ScalarLanes` method, with B's general door as what to build when a second user exists outside geom-brep. Sentence: B's structure, but "itself well determined" has to be in. [R] read, [I] inferred; nothing new was measured.

## 1. The door

**B's version still has a hole, but not a new one.** The question's bound would grant `Decide`, and `Decide` brings `structure_bracket`, so a question can still compare two ends and return a `bool`. Any `T: Decide` code can do that today, in about 40 files. [R] So B's door is no worse than the present, and **my main round 1 objection does not defeat B's version**. What B's condition 1 buys is that a question cannot name `Bounds`. It does not make "brackets never decide" structural, as B says. That needs `structure_bracket` dealt with, which is a separate row.

**There is no second user in topo.** I checked the two places B names against the code and the census. [R]
- **`solid_contain`:** the torus root slack and `reach_margin` are census unit U1, "Re-posing: none needed. Each formula is already well conditioned … so the charge is a pad and goes". `RayHit::pair_as` and the `PlaneCross` slack are U4, re-posed from the line's foot.
- **`census`:** `gap_from_ends` and `reach_from_end` divide by the sine between two lines. They are U5, "a pose decided first". `Stretch::closest` is a U1 pad.
- **The one real topo case is already closed without this door.** A volume's sign (census Q11) was settled by PR 9016: each scalar certifies through its own interval re-derivation, and a dual reads its base through `AtRestPolicy::roles_at_base`. It re-derives a whole body, not a pose, so the general door would not have served it. My first report listed Q11 as a likely user; that was out of date.

The remaining candidates are the torus walk (Q5), the needle cone (Q1) and `chart_singularity`'s area sum, which U16 reads at `Interval`. All are in geom-brep, where a lane method can reach them.

**So which has the better claim?** The lane method:
- It is the route already approved for exactly this kind of answer (PR 7898), so it adds no new concept.
- Its repeated per-scalar bodies can share one private lift.
- The general door would be a new geom-core mechanism, with a question type, a sealed bound, a return-type rule, a ledger entry and a gate, for one known user.

**B is nearly right that the bound names the same scalars.** Only duals over `Probe` and `Sym` differ, and neither is in your trace. But it still tells a reader something: this code reaches a certified reading through the scalar's lanes. `Decide` alone does not say that.

**What would move me:** one site outside geom-brep that is still ill-conditioned after its re-posing and takes a pose, not a body. Then B's door, with both its conditions, is the right general form and the lane method should become a call to it.

## 2. The sentence

**I cannot accept B's wording as it stands, because read literally it excludes the gap.** A pose decided first *can* bound the gap's rounding: refuse whenever the cores come nearer than the slope's lever allows. B lists that very option in the first report and rejects it, because "it refuses most pipes near a bend's tangent, which is natural geometry". So "bounded neither by … nor by a pose decided first" is false for the case we agree on.

"Itself well determined" repairs this. It separates two cases:
- **The answer is singular at the pose** (the least turn's pole). Refusing there is right, and the README's present rule stands.
- **The answer is a good number, and only the way of reading it is singular** (the gap). Refusing there would lose real geometry, so the reading moves to the enclosure.

**Final wording**, after "…whose enclosure is the bound.":

> *A selection is made over the enclosure where it is itself well determined but its reading stays ill-conditioned after re-posing: the reading's rounding, as the length it is decided as, is not bounded by the run's admission rule. Generic code then hands the question to the scalar's lane and takes back the selection alone (DL5.3).*

The first sentence is the principle and the second is today's means. If you choose B's door, only the second changes.

## What I would still hold against B

1. The general door has no second user yet, and the two topo files offered as evidence do not supply one.
2. The sealed bound does not make "brackets never decide" structural.
3. The criterion needs "itself well determined".

**On B's points I accept:** if the general door is chosen, both conditions belong in it, including that `S` holds no number, and so does the ledger entry. My "no entry" was wrong.

**Confidence:** no topo user among the sites named, sure; lane method over general door, likely, since both are sound and it is cheap to generalise later; "itself well determined" needed, sure; exact wording, likely.
