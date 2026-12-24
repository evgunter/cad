# A second mate that agrees with the first

## Recommendation

**What a person says about a placement one step at a time is kept as one mate that gets finer, and never as two mates that overlap.** "Foot on the plate's top" is a plane mate. "And this side level with that side" makes it a *flag* mate: a plane, a line in it, and the side of the line the face lies on. "And this end level with that end" makes it a *frame* mate. Each step builds each side's pose from the pose it already had, cut by the newly picked face, so both picks stay in the document. Two mates that fix one equation twice still refuse, whether or not they agree.

**Why.** The repeated equation is not about the placement.
- The rest fixes 3 of the copy's 6 freedoms, and a side plane mate also asks for 3. Together they fix only 5.
- The sixth equation says that the bracket's angle between foot and side equals the plate's angle between top and side. The copy's position does not appear in it.
- So it is a fact about the shapes of two parts. No placement can make it true, and a mate "places and never checks" (`[placement.mates]`).
- The flag mate says the other five, and nothing else.

Ev has to settle two things. The first confirms a rule, with its reason written down. The second is new.
1. **The rule stays:** a constraint that repeats an equation refuses, agreeing or not, and the way to say more is a finer mate. (sure)
2. **A finer pose is built from a coarser one and one more pose:** the first is held whole, and the second says only what the first leaves open. Today's means is one *cut* construction, below. (likely)

What the editor does with the second pick follows from 1, is easy to change, and needs no ruling: make the mate finer directly, with no button to press.

## Premise check

- **"No kind says it" is out of date.** The finding (2026-10-31) says that no kind lays an edge along an edge in a rested plane, and PR 9796's table says the same of plane + plane. The `Flag` kind says exactly that. Ev approved it nine days before the finding (PR 5555, 2026-10-22). It is not in the tree yet: `VarKind` has no `Flag`, and MSOLVE's log dispatches `flag-and-pivot-pose-kinds` today. Ev met a gap in the build more than a gap in the design.
- **Ev has already read this very case.** PR 5555's thread said that "a second plane mate at right angles still refuses, as it should", and gave the flag as the answer. Ev replied "that makes sense", then "nice!".
- **What is really missing is the step from one pick to the next.** The design has the finer kinds, but nothing says how a second pick reaches one, and the constructions stop short:
  - a pivot (an axis with a point on it) can be read off geometry, but not built from a plane and an axis;
  - a frame cannot be built from a flag and a plane.

  PR 9796 shows the cost. For an axis and a plane it has to find a corner that the person never picked, freeze the copy's spin as a number, and offer nothing where no such corner exists.
- **"Restates a turn that the rest fixed" is true but misleading.** It sounds like a harmless repeat. It is a claim that two parts have equal angles.

## Provenance of the rule

- *"Constraints are on equal footing … without measuring"*: agent text (fork-log row 96, PR 4325). Ev's approval was qualified: "i don't completely see the problem with bundles, but i'm ok leaving that as a frontier". The three-plane corner was the example given to Ev. So Ev may reopen it, and the reason above was never put to Ev. It should be.
- *"Constraints that fall back to being assertions seems worse than either"*: Ev's own words (quoted in `docs/INTENT-STAGE3-SPEC.md`). This is the principle behind the rule.
- *The kind principle* (one kind for each symmetry that a cell determines, alone or with one incident cell): agent text, which Ev read and approved after asking for it.

## The final state

**The cut construction.** `Cut { held, by }` (the name is the build's to choose). `held` is kept whole, and `by` is read only for where it crosses `held`.

| held | cut by | gives | the mate leaves |
|---|---|---|---|
| plane | plane | flag: the plane, the line of crossing, the side `by`'s material is on | one slide |
| plane | axis | pivot: the plane's normal through the crossing point | one spin |
| axis | plane | pivot: the axis, with the crossing point on it | one spin |
| flag | plane | frame: origin where the line crosses, z the normal, x along the line | nothing |

- Its one refusal is a cut with no crossing (parallel planes, or an axis lying along the plane), decided with a margin as `PoseDef::Meet` does today.
- `Meet` (the axis two planes meet in) becomes the flag's line read through a role, so it retires as a construction of its own.
- An axis with a point off it is already `Through`, which gives a frame, and it fits the same ladder.
- The flag read off a face and its edge stays. It covers an edge whose other face is not flat.

**Worked example.** A plate 100 × 60 × 10; a bracket with a 40 × 40 foot.
1. Foot to top, opposed: a plane mate, with two slides and a spin as values.
2. Bracket's +x side to the plate's +x side. *Today* this refuses. *Proposed*, the mate becomes `Cut{foot, side} ≡ Cut{top, side}`. The spin and the slide across the edge go, because the mate now says them. The slide along the edge keeps the copy where it stands.
3. Bracket's front to the plate's front: `Cut{Cut{foot, side}, front} ≡ Cut{Cut{top, side}, front}`, a frame mate with no values left.

Taking back step 3 or 2 removes the outer cut and restores the coarser mate.

**What this makes true**
- Admission stays a count over kinds. Nothing is measured, and nothing symbolic runs before the lint.
- The order of precedence is in the construction, where it can be read: the foot seats first, then the side. That is how drawings state datums (primary, secondary, tertiary). It is not the withdrawn "mates fold in list order" (row 96): no mate asks for something and then gets less.
- The two level sides are established by the mate and are no finding, by PR 5555's rule that a wall each part builds through the flag's line is one construction.
- It works where the corner is rounded or chamfered, since it reads the faces picked and needs no shared edge or vertex.
- PR 9796's axis-and-plane offer needs no corner search and no frozen spin, because a pivot leaves the spin free. That code can go.

**What it does not do.** Suppose a later edit drafts the bracket's side by 3°. The foot stays seated and the edges stay in line, but the sides are no longer level, and nothing refuses. That follows from "a mate places and never checks". An author who needs level sides as a requirement asserts `Gap = 0` over the two faces, which `[assertions.quiet]` already admits for a flush pair. Because the mate keeps both picks, its row can also show "3° apart". This is the recommendation's real cost, and Ev should see it.

**The editor** (`crates/viewer/README.md`, "The placement editor commits a placement's whole bundle")
- A second pair of picks that no separate mate can hold makes the first mate finer, in one undo step. The row lists both pairs.
- A value whose freedom goes is said, as the README already requires.
- The editor, and not the kernel, measures whether the two parts' angles agree, only to word what it shows. Where they differ, it holds the draft and says by how much: "the bracket's side is 87° to its foot, the plate's is 90°". It can then offer to line up the edges alone.
- Where the new pair adds nothing (two parallel plane pairs), it stays refused, and the recourse is an assertion.
- The kernel's `Overconstrained` recourse should name the finer mate, for Python authors (`an-overconstrained-refusal-says-what-each-mate-fixes-and-names-the-one-mate`).

## Alternatives, as final states

**A. Admit a second mate whose repeated equations agree, by measuring.** The strongest alternative: the document holds two plane mates, as a person first says it, and a later draft edit fails loudly.
- A placement then refuses because two parts' angles differ, which is a check inside a mate. Ev rejected that in principle.
- Agreement holds only at isolated values. In a box evaluation an angle read off geometry is an interval around equality, so agreement stays undecided (`a-face-planes-normal-read-off-geometry-is-wide-at-a-box`). A correct corner would then fail to analyse whenever its faces' directions are not exact.
- Angles that agree within ε but not exactly still need a rule for which mate wins, and that rule is the flag's precedence, unstated.
- Choosing A means retiring "without measuring" and "places and never checks" together.

**B. Admit it only where the agreement is proved from the document.** This puts the symbolic prover on the edit path, and a correct assembly refuses wherever the prover cannot reach. Ev questioned exactly this on PR 4325, and it was withdrawn.

**C. Mates in order, each fixing only what earlier ones left.** Same geometry as the recommendation. But a mate written "side ≡ side" would mean less than it says, depending on its place in a list. The cut says the same thing honestly.

**D. Mates between different kinds**, such as "this edge lies in that plane". Beside a rest this repeats nothing, so it would be two true mates. It could also say what no kind can, such as a corner somewhere on a face. It lost because:
- whether it repeats an equation depends on directions (an edge along the normal does), so admission would read values;
- the poses it allows are not one coset of a subgroup, so the fold no longer applies, and it can have two answers with nothing to choose between them.

It is the right direction if a numerical mate solver is ever built (`mates-that-need-a-numerical-solve-refuse`). Nothing here blocks it.

**E. The flag kind alone, as now being built, with the button of PR 9796.** Coherent and close. It leaves the pivot and the frame reachable only where the part has the right edge or vertex, and the everyday second step still opens with a refusal.

**Reversibility.** The rule can be relaxed later without touching saved documents. `Cut` is persisted, but nothing is released.

## Text to change

- `[placement.placement]`, "Constraints are on equal footing": add the reason and the way forward. For example: *"Where two mates would repeat an equation, that equation relates the shapes of the two parts and not where the copy stands, so no mate says it, agreeing or not. What the second would add is said by making the first finer ([variables.poses])."*
- `[variables.poses]`: *"A finer pose is built from a coarser one and one more pose. The first is held whole, and the second says only what the first leaves open."* Then today's means, the table above, extending "a plane cut by a plane" to the pivot and the frame.
- `crates/viewer/README.md`: "A mate that repeats an equation is refused where it is written" becomes the editor rule above. This lands with the code.

## Limits

- **Plane then direction** ("rest it, then turn it square to that wall, at no set distance") has no kind and stays a plane mate plus a spin value. Where a distance is meant, the flag says it: cut by the wall's plane slid by a length variable. No finding asks for more, so I would not build it.
- **Two parallel holes with no rest** is a flag through both axes, and `Cut` does not make it. It is reachable if a frame built by `Through` can be read as a flag by a role.

## For the orchestrator

- **Tell the `msolve/flag-and-pivot` lane now**, since it fixes persisted vocabulary:
  - `Cut` in place of a plane-only constructor, and `Meet` as a role of the flag;
  - roles that read a frame as a flag or a pivot, and a flag or a pivot as its plane, axis or point;
  - the side of a cut flag comes from the second plane's sense. For "side against a fence" the second faces are opposed, so that plane is flipped *inside* the cut. The rule that refuses a side "flipped an odd number of times" must not catch that flip, which is not the mate's own sense.
- When this lands, these are stale: the finding's claim that no kind says it, its three questions, and `one_mate.rs`'s frame offer for an axis and a plane.
- **A dead reference:** the finding cites `work/placing/the-mate-tool-offers-two-of-the-five-mate-kinds.md`. That path no longer exists, and I found no successor. The editor now offers more kinds.
- **Assumed, not checked:** that a refined mate can keep its constraint id, so that whatever cites it survives; and that the slide a flag leaves reads along its line, as an axis mate's does (`Slide(None)`), so the copy does not jump.
- I read code and PRs and ran nothing. A branch on origin has this question in its name (`analysis/design-fork/a-second-mate-that-restates-…`). I did not open it.

## Confidence

- The repeated equation is about the two shapes and not the placement: **sure**.
- The flag, as ratified, says "rested and level along one side": **sure**.
- Keep refusing overlapping mates: **sure**. Alternative A's failure in box evaluation: **likely** (from the filed measurement, not run here).
- `Cut` as the one construction, over separate constructors for each pair: **likely**.
- Refining directly rather than by a button: **likely**, and cheap to reverse.
