# Designer A, round 2: where an edge that meets what two faces share leaves the band

## Where I stand

**I hold the two-level hand-over as the means, and I take three things from the other report.** We agree on the principle, so the split left for Ev is narrow: which reading certifies the hand-over from the conceded piece to the rest. I measured nothing this round; everything below is argument from the tree and the two reports.

Terms, as in round 1:
- *Band*: K·ε, 1e-8 m at the default.
- *Head*: the piece of the edge from an end on what is shared, on which it is conceded to be within the band.
- *Rest*: the edge past its heads.
- *d(s)*: the distance from the edge's point at s to the other face as trimmed.
- *S*: the meaning both reports want. The set {d ≤ band} is one piece at each shared end, and not the whole edge.

## What moved me

1. **The premise (item 5): taken, sure.** Read literally, today's text refuses every such edge. The rest starts at the leave, where d is the band, so its least distance is never "more than the band". My round-1 report said the leave was unreadable; the other report's statement is the sharper one and should lead the PR.
2. **The null edge: taken.** "An edge of no extent is its vertex and is asked nothing here" belongs in the text. I missed it.
3. **One of my arguments against the sign was wrong as stated.** I said a sign cannot resolve the control tongue's slope of 6e-7. For a straight edge over a plane the slope is one constant (tangent · normal), read exactly, so it resolves. The argument survives only for a shallow leave over a curved face (below).
4. **The principle's wording.** The other report's "within the band beside each of its ends there … and nowhere else" with "no reading is decided at the band itself" is the right top sentence. Mine said the same less plainly.

## What did not move me, and why

**Item 3, the dial.** The objection is that band + ε is a third verdict-deciding threshold, against "K stays the one knob". Three reasons it does not hold:
- It holds no new number. Both levels are ε and K, and a user who sets ε and K has set it.
- The clause already decides one proof at two levels. Under "A certified pair of cells", a distance is "decided within ε where the proof concedes it beside what the cells share, and past the band where it stands a piece clear". The head is the conceded piece and the rest is the piece clear.
- It decides no verdict that is a fact of the model. The bodies it certifies and S refuses are those whose head rises above the band by less than ε and returns. `[tolerance.measure]`: "the model defines its measures only to ε of boundary displacement".

**Item 3, the floor.** The other report says the gap "must be well above ε, or edges whose certified error is near ε floor out". I do not think this follows, but I have not measured it.
- An edge's certified error is how far its stored curve lies off its own faces. The distance here is from the stored curve to the *other* face, and that is defined to rounding, not to ε.
- The real exposure is the head's upper bound near the other face's trim. A point is placed on the face only at the trim's certified error, so the bound can be loose by up to that error. If that eats the gap, the gap is too small as a means.
- So the text should say "decided within ε" as the principle and mark the level as today's means. The lane measures whether ε suffices.

**Item 4, the sign's feasibility.** My round-1 points, and what survives:
- *Kinks:* answered. The least of rising distances rises, so a kink does not break soundness. Withdrawn.
- *Tangential leave from a tie:* answered. The slope at the crossing is √(2·band·κ), about 1e-3 at a fillet end, and no order is read at the tie. Withdrawn.
- *Shallow leave over a curved face:* survives.
  - The sign needs the enclosure of d′ over the piece to exclude zero. That enclosure's width grows with the piece's length ℓ times a curvature, so ℓ must be under about θ·R for slope θ and radius R.
  - The pieces on either side must then be decided within and past with a margin of about θ·ℓ ≈ θ²·R. At θ = 6e-7 and R = 1 cm that is about 4e-15 m, at the edge of `f64` for a body of metre size.
  - The two-level reading at the same place needs values tight to ε, so pieces of about √(ε·R) ≈ 3e-6 m.
- *What the sign must enclose:* survives, and the other report concedes it. The slope of a distance to a trimmed face is the tangent against the direction to the nearest point. Reading it needs an enclosure of where the face may be nearest, and whether that is in the face's interior or on its trim. The clause says "nothing asks where on the face the least is attained", written after Ev's question on PR 8452. The sign narrows that sentence; the two-level reading leaves it whole.
- *Machinery:* survives. The sign is a third reading kind on this distance (within, rising, past) with per-carrier means, and its author marks means and cost "unsure". The two-level reading adds one reading, an upper bound, and reuses the part ask.

## Final state on the six items

1. **Hand-over.** Two levels. Every point of a head is within the band, decided within ε (today's means: its greatest distance is at most K·ε + ε, from above by points decided on the face). The rest is more than the band. The cut is any point where both hold, and it is not kept.
2. **What is certified and refused.** As S, to within ε of boundary displacement. A return into the band after the edge has been more than band + ε away refuses, named. An edge with no rest refuses. A distance stationary at the band is certified.
3. **The gap.** The model's precision, stated as the principle "decided within ε"; the level is today's means.
4. **The sign.** Not built. It remains a possible second means if measurement shows the gap floors out; see the split.
5. **The premise.** As the other report states it.
6. **Text**, below.

### `[topology.tiers]`, second bullet

> **An unshared edge that meets what they share.** Such an edge is within the band of the other face beside each of its ends on what they share, since every face is thin at its corner, and nowhere else. Where it leaves the band its distance to that face is the band itself, so no reading is decided there. The edge is read as a *head* from each such end and a *rest*, and nothing asks where one stops and the other starts. Every point of a head is within the band of that face, decided within ε. Today's means: its greatest distance is at most the band and ε. The rest is more than the band from that face, as a part is. An edge with no rest refuses. An edge of no extent is its vertex and is asked nothing here.

### "How those distances are read"

- "A part, or a rest of an edge, is asked its least distance…" stays as written. The rest no longer starts at the leave, so the sentence is true again.
- Add: "A head is asked its greatest distance to the other face, bounded from above by points decided on the face."

## The split, as a decision Ev could rule on

**Agreed, and not asked:** the principle S; that today's text refuses every such edge; the new upper-bound reading; that no length is read; the null edge.

**The question:** *At the hand-over from the conceded piece to the rest, may the kernel decide at two levels ε apart, or must it show by a sign that the edge's distance is rising through the band?*

| | Two levels (my answer) | Rising sign (the other answer) |
|---|---|---|
| Certifies | S to within ε of displacement | S exactly |
| Head rises under ε above the band, then returns into it | certified | refused, named as a return |
| Distance stationary at the band, or peaking there, then leaving | certified | refused as a reading inside the band |
| Shallow leave over a curved face | read by values tight to ε | likely unresolved, so refused (my argument; unmeasured) |
| Straight edge over a plane, any angle | certified | certified |
| Fillet end; neck prism at 0.5·band and at 100·band | same verdict | same verdict |
| New readings | one (greatest distance from above) | two (that, and the sign with per-carrier means) |
| "Nothing asks where the least is attained" | stands | narrowed |
| Thresholds that decide | K·ε, and K·ε + ε on the head | K·ε only |

- **Strongest argument for the sign.** It decides nothing at any level but the band, so the clause keeps one threshold. Its verdict is exactly the stated meaning, and it never passes a return however small.
- **Strongest argument for two levels.** The only bodies it treats differently differ by less than the model's precision, and the clause already decides a conceded piece "within ε". It needs no derivative of a distance to a trimmed face, so it has no unresolved-slope class and does not ask where the face is nearest.
- **What would settle it without Ev.** One measurement by the lane, on the cube, the neck prism, the control tongue, the EMBEDCORNER witnesses and one shallow leave over a cylinder:
  - Does the head's upper bound reach K·ε + ε, or does the trim's certified error eat the gap?
  - Does a sign resolve at the shallow curved leave?
  - If the gap floors out and the sign resolves, I move to the sign. If the reverse, the other report's own option 3 objection falls. If both hold, the choice is Ev's on the table above.

**My lean if Ev must rule unmeasured:** two levels, likely. It can be reversed by adding the sign later; the reverse order builds the heavier machinery first.

## Confidence

- Today's text refuses every such edge: **sure**.
- Two levels certify every S-valid body, given enclosures tight to ε: **sure** as mathematics; **unsure** that the enclosures reach ε beside a trim.
- The sign fails to resolve at a shallow leave over a curved face: **likely**, by the estimate above; not measured.
- The gap is no new dial: **likely**. It is the point Ev is most apt to probe, and the PR should quote the "decided within ε … past the band" sentence beside it.

## For the orchestrator

- Not run this round or last.
- The other report's off-question item (a face's interior bowing into the band of the other face away from what they share, certified by the walk's sign) is worth its fixture under either answer. The clause says "between cells of the two faces themselves a distance only clears", so if it is found it is a question of its own, not part of this one.
- My round-1 off-question items stand: the same edge-against-face reading runs once per face pair holding the edge, and the stall stop matters more once every rest starts near the band.

Files: `/root/wt-fork/docs/DESIGN.md` (`[topology.tiers]`, `[tolerance.measure]`, `[tolerance.recourse]`), `/root/wt-fork/crates/topo/src/clearance/part_distance.rs`, `/root/wt-fork/crates/topo/src/injective/near_run.rs`, `/tmp/claude-0/s/476232231804/scratchpad/fork-leave-r1-B-for-A.md`.
