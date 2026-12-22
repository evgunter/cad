Designer A (spaces)

FOR THE P0 FIX IN FLIGHT. Under this answer, "keep the button and say it will leave mate 1 to re-pick" is wrong as a final state: a button beside a fault must clear the fault. "Drop the button where the copy's own mates read its space" is right but incomplete: it leaves the fault with no button until the group step below exists.

RECOMMENDATION
1. A group of bodies mated in one space enters the world as one body: a `⊔` of them, written in that space and placed once. "Add to the product" and the fault's button both write this. No mate is touched, so nothing is held. (likely)
2. A new placement still lands in its body's own space. No default changes. (likely)
3. When a mate's `to` is in another space, the editor offers both placements that would relate the two spaces, not only "Into <that space>", and says before the press what each strands. (likely)
4. An offer shown as the answer to a fault is one whose own check says it lands and clears that fault. (sure)
5. Which space a body stands in is said wherever a body is selected, and drawn by fading what stands in other spaces. No colour per space. (likely on the words, unsure on the fading)

PREMISE CHECK
- The step Ev took was right. DESIGN [placement.spaces] says a mate needs both bodies in one space, and a sub-assembly is "a body written with ⊔ in its space, placed as many times as it is wanted". Tube mated in the elbow's space, then the pair placed in the world, is that sentence.
- What is missing is the second half. In viewer/src a `⊔` is written only by the product slot (`write_product`), by a split, and by a pattern's takeover. I found no gesture that makes one of chosen bodies. So the document can say "these two together, there" and the viewer cannot. This is the flaw; the held mate is its symptom.
- So "how do we move the tube into the world" is the wrong question. Re-targeting the tube says "the tube is no longer beside the elbow", which is what its mate denies. Row 261 is right to hold that.
- "The world by default" would not have helped: Place places one body, and the elbow would still have been in its own space.
- The product most likely came to read the tube outside the world like this (inferred, Ev's document not seen): tube added to the product, which places it in the world; mated to the unplaced elbow; "Into the space of HollowTube 1" pressed. That took the product's copy out of the world. `a_mated_product_copy_outside_the_world_keeps_its_recourse` (tests/placement_target.rs) builds this state and pins today's button as intended; that test goes.

EV'S CASE UNDER THE ANSWER
E = the elbow ("HollowTube 1"), T = the straight tube. Both are free, each in its own space.

Path 1, neither in the product yet:
 a. Place on T. T1 = a copy of T in T's own space. The editor's first row reads "into: the space of T, not the world".
 b. Mate: `on` = T1's end, `to` = E's end. Held, because E is in another space (row 261). Beside it: "Into the space of E", as today.
 c. Pressed. T1 stands in E's space and the plane and axis mates land. The first row reads "into: the space of E, not the world".
 d. T1 or E selected. Properties says "in the space of E, not the world; mated with E" and offers "Add E and T1 to the product together".
 e. Pressed, one undo step:
      G  = E ⊔ T1                    -- in E's space
      P  = place G {world; zeros}
      product: P
    T1's bundle, target and mates are byte for byte what they were. Both bodies export.

Path 2, Ev's state (T1 in the world and in the product, E free):
 b'. `to` = E's end is held. The editor now offers two buttons, the one that strands nothing first:
     - "Place E in the world and mate to that copy": E1 = place E {world; zeros}, and the draft's `to` is the same face picked on E1. T1 stays in the world and in the product. E1 is then added in one press. This is the shape of DESIGN's own plate, bolt and nut example.
     - "Into the space of E", with "this takes T1 out of the world, where the product reads it".
 c'. If the second is pressed, the fault appears and its button is "Place E and T1 in the world together": G and P as in (e), and the slot's read of T1 becomes P. The fault is gone and nothing is held.

E already added alone (E1 = place E in the world), then T1 mated in E's space and added:
 - E's space already has a placement into the world, so T1 joins what that placement copies: G = E ⊔ T1, and E1's source is redefined onto G. The product loses any direct read of T1.
 - A second placement of T1 by zeros is wrong: it states "how E's space sits in the world" twice, and moving E1 would leave the tube behind.
 - The re-point machinery exists ("Re-point bracket onto F", `RepointPlacements`). Where several sources place E, one button per source, named with its copy count, as now.
 - Where E1 already copies a `⊔`, T1 joins its list rather than nesting.

THE RULES
R1, for DESIGN/README: **What is mated together enters another space together, as one body placed once.** Today's means: the `⊔` of the group and one placement by the identity bundle, or the existing placement of the group re-pointed onto the `⊔`.
 - The group: the bodies in that space joined by mates, in either direction, transitively, each read as the drawn body it has since become (a fillet of E, not E). The button names every member, so nothing joins the product unasked.
 - An unmated copy moves by re-target as today (an inserted part): nothing it says is broken by moving.
 - Selecting E alone keeps the single "Add E to the product" beside the group offer.
R2, for README: **A button that answers a fault clears it.** It asks its action's own check, as the re-point offer already does ("a source whose re-point would refuse is left out"). `movable_into_world` offering a copy "all the same" is the one exception I found, and it goes. A step that only opens an editor is a link ("edit placement"), never shown as the fault's answer.
R3, for README: **Where a read crosses two spaces, each placement that would relate them is offered, with what it strands said first.** Bringing the `to` body here is offered where that body is no copy; a body that already has a copy here offers "mate to that copy" instead. It is a button, never automatic. This is the act the boolean tool needs too (place the other operand into this space), so it should be one operation and one wording across both forks, matching Ev's "why not just offer to do it?".

SEEING THE SPACE
- Words, one sentence from one function:
  - Properties, first line of any body or copy: "in the world", or "in the space of E, not the world".
  - The editor's "into" row uses the same words, and each target button's hover says what it strands. Today strands are reported only after the change.
  - The Place tool, hovering a body before the pick: "places a copy in T's own space".
- Selecting a body is not selecting its placement, which was Ev's confusion. A body with copies should list them in Properties: "copied by T1, in the space of E: edit placement". Today it carries a count badge, and `edit placement` appears only on the placement.
- Picture: while the placement editor is open, what stands outside its target is faded, since no mate can read it. With no tool open, selecting a body fades what is outside its space only where more than one space is shown. Fading is display only; a faded body still picks, and that pick raises R3's offer.
- Graph: `Cone::Space` marks a space's members only for a `new_space()` (`graph.rs`, `space_of`). A construction's own space, Ev's case, gets no mark. It should cover every space, the world included.
- Why not a colour per space: it says "different" without saying which one is the world, it competes with document colours and the outside-the-product tint, and it runs out.

THE ALTERNATIVES, AS FINAL STATES
A. The group as one body (recommended).
   + Always lands; the mate is untouched; row 261 stands; any chain of mates works; moving the pair is one edit.
   − One more level: a click on the tube in the world opens P's editor, not T1's, so Properties on P must link to its members' placements. The product reads one body made of two.
B. Carry the tube flat: place E in the world, re-target T1, re-pick its `to` on E's new copy, all in one press.
   + Flat product, and each copy opens its own editor.
   − It rewrites mates the person wrote, so it changes row 261. It must follow every chain of mates, strand or re-pick whatever else is mated to T1, and re-pick through any feature added to E since. It can fail where A cannot. R3 gives the same flat result while the mate is still a draft, when nothing written has to change.
C. New placements land in the world. Does not solve this case (above), and reverses PR 6269's "no gesture writes a world Place on the person's behalf".
D. A mate moves the placement by itself. Against Ev, 2026-11-01: no mate changes a target.
E. Say what will be owed on the button. Honest, but it still answers one fault with another.
A against B is the real choice. Ev's preference for a flat product over one extra level would tip it to B.

RATIFIED TEXT
- Unchanged: DESIGN [placement]; row 261 (a target change still keeps and holds old-space mates); PR 6269; Place's own-space landing.
- Changed: README "A body reaches the product through one door". Its clause sending a copy whose constraints read its space to the held editor is replaced by R1. I did not trace whether Ev wrote that clause or approved it in passing (`git log -S` was too slow here). It implements row 261 at a second door, so treat it as Ev's.
- Added: R2, R3 and the visibility sentence.

QUESTIONS FOR EV (suggested)
1. Two bodies mated in one space go into the world as one body, a `⊔` placed once, with their mates untouched. Yes, or flat (B)?
2. When a mate reaches into another space, offer to bring that body here as well as to go there. Yes or no?
R2 and the visibility items need no question, I think: they are easy to change and plain to see.

CONFIDENCE AND WHAT I COULD NOT CHECK
- sure: today's press re-targets and then holds; a graph mark is missing for construction spaces; Place always targets the body's own space.
- likely: G and P land with no new kernel operation, since `Assemble`, `Place` and the re-point exist. Nothing was built or run.
- unsure: re-pointing E1 onto G when a pick already names a piece of E1. `stranded_pick` refuses that today for a source; since G holds E whole, the pick should carry over as it does for a split's halves (`intact`). Until it does, R2 means no button in that state.
- unsure: "joined by mates" against "everything drawn in that space" as the group. I chose mates, because they are what a re-target breaks.

OFF THE QUESTION
- "Move Place into the world" named the copy by its kind, because an unlabelled placement has no name. "The copy of T" would say which one. Belongs with `node-names-carry-their-digest`.
- Adding E alone after T1 is mated to it silently leaves T1 behind, outside the product. R1's group offer covers it; without R1 it needs a row.
- `a-copy-moved-into-a-bodys-space-lands-inside-it` is not fixed by this. R3's second button can produce the same overlap in the world.
