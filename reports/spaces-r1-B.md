Designer B (spaces)

ON THE IMPLEMENTER'S FIX FIRST. Of the row's shapes, shape 1 (offer only what lands) is compatible with my answer; shape 2 (keep "Move <copy> into the world" and say "then re-pick mate 1" on it) is wrong as a final state: under the rule in D3b below a press that leaves a hold is not a recourse. The fix I'd want in `world::movable_into_world` is one condition: a copy whose own bundle reads the space it stands in is NOT movable (its doc comment today says "movable all the same", i.e. the defect is written down as intent).

## Recommendation (three decisions, one cause)

D1. Which bodies stand together is drawn, and the world is told apart from every other space, all the time and not only in the editor's "into:" row. Every button or row that changes a target says, before the press, where the copy goes and what that costs ("not in the world: the product will not reach it"). likely on the principle, unsure on the means.
D2. No change: a placement nobody gave a target lands in no particular place (the body's own space for Place, a fresh space for Add part). The person says where at the first mate's `to`, and that is where the missing offer goes (D3a). likely.
D3a. Two mated bodies reach the world by ONE named act, offered wherever the question arises: "into the world, beside <partner>". It re-targets the copy into the world, places the partner into the world by the identity bundle if it has no copy there, and re-seats each mate (and each value's read direction) that read the partner onto the same-named entity of the partner's world copy. One action, one undo, nothing held. likely.
D3b. A button offered against a fault is rehearsed on the committed document, and is offered only if its press is taken and the document after it has neither that fault nor one it did not have before. Where no single press does that, there is no button and the fault says the steps. likely.

## Premise check (corrections to the brief)

1. The route that succeeds exists today and is two presses, in the other order: Add the elbow to the product (the door places it into the world by the identity bundle, `ProductDoor::Place`), then mate the tube onto that world copy; the held `to` then offers "into the world" and everything lands. Ev's case fails only when the mate is picked while the partner is still unplaced. So the question is not "what default space", it is: the one offer the person meets at that moment ("into the space of HollowTube 1") leads away from the world, and nothing says so.
2. The three asked-for decisions are evidence of one thing the viewer does not represent: "these bodies stand together" is a fact about two bodies (or more), and every offer today moves ONE placement. The held `to` moves the copy to the partner; the product door moves the copy away from the partner. Neither can express "both, to the world".
3. The product door's re-target is sound only where the copy's space is a fact nobody stated. Its test (`Doc::read_by_nothing_but_the_product`) checks that nothing reads the copy in its space, but not that the copy's bundle reads nothing there. A copy mated in a space stands there for a reason the person wrote; moving it to answer a product fault undoes that. This is the origin of the held mate, and it sits in the door's choice of branch, not in row 261's rule.
4. "HollowTube" is a construction node (`Node::HollowTube`, a torus-window tube), so "the space of HollowTube 1" is a construction's own space as `Doc::spoken_space` says it. The copy in the fault's button was said by its kind, "Place": Ev selected the body HollowTube in the graph, and the target lives on a second node whose name says nothing of the body. That is a naming defect inside D1.

## Ev's case under the recommendation

Start: elbow E (HollowTube 1) in its own space; straight tube T in its own space. Both captioned as unplaced (D1).
1. Place tool, pick T: copy P lands in T's space by the identity bundle (today's rule, D2). Editor row: "into: T's own space (not in the world)".
2. Pick P's end axis and E's: the row is held, `to` in another space (today's rule). Two offers where today there is one:
   - "Into the world, beside HollowTube 1 (places HollowTube 1 there)"
   - "Into the space of HollowTube 1 (to build onto it; not in the world)"
3. First offer, one press: `e = place E {world; zeros}`; P's target becomes the world; the mate's `to` reads `e`'s axis. The mate lands in the same action, so P never stands at an origin inside E (row `a-copy-moved-into-a-bodys-space-lands-inside-it` does not arise on this route).
4. Add to the product on `e` and on P: both are world copies, so the door's plain `Add` branch takes each. Product `e ⊔ P`. Export.
Had Ev pressed the second offer (what happened): P stands in E's space mated to E, captioned "not in the world". Add to the product on P, or the product fault, offers the same act as step 3 ("Move P into the world beside HollowTube 1, and add both to the product" from the fault seat). One press reaches the same document as steps 3 and 4. No hold, no second fault.

## Why this as a final state

- Mate-first and world-first end in the same document: each body a world copy, the mate between world copies, as DESIGN's own bolt-and-nut example is written. Click order stops deciding the document's shape.
- The re-seat is exact, not a guess: "a copy's faces, edges and vertices keep their names in the source" (`[placement.placement]`), the partner's world copy is by the identity bundle, and "a target change keeps every value's number", so P stands at the same coordinates before and after.
- Nothing is done unasked. Ev, PR 9153: "why not just offer to do it?". The act is a labelled button naming both bodies; no mate changes a target by itself (Ev, 2026-11-01) and no gesture writes a world Place the button did not name (Ev, 2026-10-31).
- D3b has precedent in the README: the re-point offer "asks the button's own checks", so a source whose re-point would refuse "has no button", and the delete button is priced off "a rehearsal of the delete itself". The space faults are decided from the recipe alone (`[placement.spaces]`: "with no value and no evaluation"), so the rehearsal runs no evaluation. sure that this is cheap for `ProductOutsideWorld` and `TargetHeld`; unsure for faults that need a run, where "as far as the door judges" is the honest bound.

Where the act is not defined there is no button: the partner has two world copies (one button per copy is defensible), or the bundle reads something in the old space that no body copy carries (a datum placed there). Then the fault says the steps, and the bare target edit holds as row 261 says.

## D1, the means (each is today's means of the principle)

- Static: each shown space other than the world carries a caption in the picture with its name and "not in the world", and its bodies are enclosed together. One treatment for "not in the world", not a colour per space: the fact a person acts on is the partition (only bodies in one space can be mated, combined or exported together), and colours do not scale past a few spaces. The world draws its axes, which `[placement.world]` already allows as a display aid.
- On hover or selection of any body: everything in its space is lit together, and Properties says "stands in <space>, with <the others>", on a body and on a copy alike. A selected body lists its copies, each with where it stands and a button to its placement, so that selecting HollowTube in the graph leads to the target row.
- A placement node is said after what it copies ("copy of HollowTube 2"), never as "Place".
- Before commit: the rehearsal behind D3b also gives each target-changing button its consequence line. "Into the space of HollowTube 1" pressed on a copy the product reads would say the product stops reaching it. That press is, I think, how Ev's product came to read the tube outside the world (row 261 admits stranded reads and reports them, but after the press).

## D2, why no change

A world default would state two things nobody said: a position (the world's origin, since the world takes no display frame; Ev confirmed that refusal on PR 6209) and a relation to every other world body. Two added parts would stack at the origin and their faces tie under the cursor, which is the third row's failure made universal. The fresh space with its display frame is what lets parts be drawn apart with no stated position. The 2026-10-31 ruling is Ev's own words and I would not change it.
A milder option I lean against: a target nobody stated (identity bundle, no mates, a fresh or own space) follows the first `to` without a press. It saves one press per first mate, but the hold is the one moment the person is asked "which space", which is the thing Ev could not see. Ev's test on PR 9153 ("if it's necessary to be not-annoying then we can reconsider") is not met by one press.

## Alternatives for D3a and why each lost

X. Group and place once: write `E ⊔ P` in E's space, place it into the world by the identity bundle, and the product reads that. It is total (always defined), touches no mate, and is DESIGN's sub-assembly sentence. It lost because the same intent then gives two document shapes by click order (flat if the elbow was in the world first, nested if not), the person gets a nesting they did not ask for, a pick on the picture opens the group's placement rather than the mate, and the members of the `⊔` are derived from the mate graph (the third body mated to E is or is not in the group by a rule the person never sees). It stays available as what it is: a person who wants a sub-assembly writes the `⊔` and adds it to the product, which the door's `Place` branch already does. If Ev prefers never re-seating a mate by button, X is the coherent second choice.
Z. Narrow the door only: a copy mated in its space is placed into the world by the identity bundle (a copy of the copy), and the elbow separately. Total and minimal, but the two world copies agree only because two identity bundles happen to match; editing one separates them with the mate still satisfied one level down. "No placement's data is ever repeated" is DESIGN's reason for the `⊔` form.
W. No button, steps in the fault's text. Coherent and satisfies D3b, but the steps are mechanical and exact, which is the case for offering them.
Carry the `to` along inside every target change (the row's shape 3 as a rule of the edit): rejected. It changes row 261, and a bare "into:" edit would then rewrite mates the person did not mention.

## Ratified text

- Row 261 (PR 6600) stays in letter: a bare target change keeps old-space mates and holds. D3a is a second, named act that performs the re-pick the hold asks for. It is still Ev's call, because it re-seats a mate by button. Provenance to weigh: the fork log records Ev's approval as "this sounds like a good plan", with Ev "unsure what 'a `to` picked in another space is held … into <that space>' means". That is the exact step Ev's session failed on, so the hold was approved as agent-drafted text Ev said was unclear, not asked for in Ev's words.
- README, "A body reaches the product through one door": the re-target branch gains the condition in premise 3, and the sentence sending a mated copy to `Refusal::TargetHeld` from this door retires (the product door never opens a hold). README, the target paragraph: the held `to` gains the second offer.
- `docs/DESIGN.md`: no change.

Questions for Ev, each a word: (1) may one named button move a mated copy into the world and re-seat its mates onto the partner's world copy, placing the partner there if needed? (if no: X); (2) is a recourse button offered only where one press clears its fault and raises none?; (3) D1's principle, with the means left to the lane.

## What I could not check, and off-question defects

- GitHub was unreachable from this session: PRs 6269, 6600 and 9153 are quoted from the brief, the README and the fork log only.
- Ev's document was not available. I assumed the sequence in D1's last bullet; the other reading (Add to the product on the elbow refused because the slot already read the tube outside the world) leads to the same design.
- Not verified: whether "into <that space>" and the held mate land as one action today, and whether a gesture writes `⊔` in a non-world space (alternative X's manual route needs one).
- Defects to file under ux: the placement said as "Place" in a recourse label; `world::movable_into_world`'s doc comment stating the defect as intent.
- I built and ran nothing, pushed nothing, and read no `analysis/` branch.
