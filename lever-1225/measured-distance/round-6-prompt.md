# Round 6: Ev's own form. Try to break it

After your round 5 the PR proposed `offset(b, from a)`, `least offset(b, from
a)` and `clearance(a, b)`. Ev:

> hm, i guess i would've expected more like min offset / max offset / min
> distance / max distance, with regular offset being min offset = max offset

Read as: `offset` numbers are `{ s(q, ⟨a⟩) : q ∈ b }`, signed, off `a` carried
on. `distance` numbers are `{ d(p, q) : p ∈ a, q ∈ b }`, between the parts as they
end. Each has a `min` and a `max`, and the bare word is said where the two are one
number to within ε.

**What I see for it** (attack this):
- *Round faces need no second sentence.* A rod on a plate is `min offset = 0`, a
  pin in a bore `min offset = 0.02`. The nested rods that B found reading the
  *farthest* point are a `max offset`. Bare `offset` is then for flat faces,
  edges, points and axes along their parts.
- *A leaning face between two heights* becomes sayable. The refusal of a bare
  `offset` already gives exactly these two numbers.
- *Bare `distance` is for two points*, where min and max are one, which cures the
  stiff `offset(p, from q)`.
- `min distance` is today's `clearance`, in a word that shows its formula.

**Answer, each in a few lines:**
1. What breaks? Go through today's table of pairs (`eval/measure.rs`), every row.
2. *Two axes.* "The same set of numbers" for min, max and bare means that `b`'s
   axis runs along its part in all three. Then the struts, whose axes meet beyond
   both, are not a `min offset`. Are they `min distance(axis s, axis t) = 0`, an
   axis having no ends? Is an axis then two things, and how is that shown?
3. *Rates.* `min offset` of a rod over a plate has one rate for a height or a
   radius, and ties along the whole rod for a lean. What does a stackup print?
4. *Quieting.* A contact, a flush pair, an interference: which form says each, and
   does `min offset` of a flat face that leans under a wide plane say a false
   overlap that some finding would accept?
5. `max distance`: does anyone read it, and is it a verdict like the minimum? Is it
   offered now, or does the form leave room for it?
6. `clearance` as a word: goes, or stays?

Say plainly whether you would sign Ev's form over your own. At most 40 lines, as
your final message. Do not name your model.
