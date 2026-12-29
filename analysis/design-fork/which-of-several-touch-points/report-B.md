# Report B: the name of a point where two surfaces touch at several

## Recommendation

**A name that fits several places stays a tie when only one of them is left in the body. Two plain rods' touch points are such a tie, rightly; a name only gains what really tells two touches apart.** Three parts, in order of weight:

1. **A tie is a property of what a name says, not of how many entities carry it today.** If a cut removes one of two tied points, the other still has a name that fits both. A selection of it answers `Ambiguous`: "the walls touch at two points, and this name does not say which; the other has been cut away". It ends only when the reference itself says which: a read of one half of a split, or a name that cites the thing that parted the two.
2. **A touch states its sense**: whether the two walls face the same way there or opposite ways (the sign of the product of their outward normals, which is ±1 and so never in band). This tells the ring's two points apart. It does not tell the rods'.
3. **Nothing more is invented for the rods.** The document states nothing that tells their two points apart (proof below). An edge along a wall names the point only where the author drew that edge.

The reason is `[loud-failure]`: today the name moves to the other point in silence, and no extra word in the name can cure that for the general case, because some points really are alike.

## What this is evidence of (framing rejected, in part)

The brief asks what the *name* of a touch should say. The silent move is not about touches. It is the narrowing rule for ties:

- `NameTable::write_candidates` (`names/table.rs`) turns a tie with one candidate left into `Entry::Unique`. It keeps the candidate's number, and nothing reads that number at resolution: `resolve` answers `Ambiguous` for `Entry::Tied` alone. (sure, read)
- So every tie has fault 2 of the brief: a straight edge through a ring (enters twice, leaves twice), a rim crossed by a cross-hole (four points, two of each sense), two like ceilings, the corners of three rods.
- N4 ratifies it: "an edit that moves the discriminator to another candidate moves the names with their roles."

Fault 1 ("a user can't select one of the two") is then mostly not a fault. See the proof.

**A correction to the brief.** It says that PR 12230 ends with both points tied. As I read it (head `9060ef8a75`), it ties them only where no stored edge runs through them. At 0,0; 0,45; 0,90; 180,0; 1,0; 45,0; 89,0; 90,0 it names each point by the rod's own edge that touches there. That is a design choice inside this question (part 3).

## Why the rods' two points cannot be told apart (sure)

Take the plane through both axes, and reflect in it. Each rod goes to itself. So do its start cap, its end cap and its direction, tilted or not, reversed or not. The two touch points change places. So nothing said of the walls, the caps or the directions can tell them apart. What is left is:

- **Handedness** ("the side that is right-handed from A's direction to B's"). `[determinism.equivariance]`: "a designed rule has no left hand".
- **Which way the circle was drawn round.** N1 lists it among what cannot move a name ("which way one runs").
- **Where the circle starts.** For `circle` the author never said. It is the kernel's convention, like the vertex of a closed edge, on which "nothing may depend" (N2). `work/profile/circle-lowers-to-one-segment.md` (built, parked) removes one of its two joints, after which a name read off the joints would hold at one point and not at the other.

Cones with meeting axes have the same mirror. So the tie is the true answer, and "the recipe says nothing that tells these apart" is the true message.

## Which surfaces do it

| Pair | Touch points | Told by the sense? |
|---|---|---|
| equal cylinders, axes meeting | 2 | no (mirror) |
| cone and cylinder, or two cones, round one sphere, axes meeting | 2 | no (mirror) |
| plane and ring, tangent through the ring's centre | 2 | **yes**: a half turn swaps them and swaps the plane's sides |
| sphere and ring, the sphere holding the near tube and touching the far one from outside | 2 | yes |
| an equal round bar along a ring's diameter | 4 | no |
| ring and ring, ring and cone | several | sometimes |
| a spline and anything | any number | sometimes |
| plane and sphere, sphere and sphere, sphere and cylinder or cone, unequal cylinders | 1, or a whole circle | not needed |

(likely; from the distance between spines, not computed for ring and cone or ring and ring)

**Three surfaces: yes, with the same fault.** Three equal rods along x, y and z have eight corners where all three walls meet. The seams' senses give each corner a handedness, which halves the group at best: turning by a half turn about an axis carries a corner to another and keeps every wall and every outside. So they are at least two ties of four. A plane and two crossing rods can tie two and two. PR 12230's comment "seams between three surfaces or more meet at one point of theirs" is false. It is harmless there (it falls to the tie), but it should not become a rule. (sure of the symmetry; the emitted names were not run)

## The rule as a final state

**Where it is asked.** Of what the name cites, before anything was cut from it.

- *A touch*: over the two whole surfaces. The pair's reading knows the touch points and their number (`PairSection::nodes`; the pose for closed forms). So it does not matter whether the block cuts before, in, or after the intersect.
- *A line crossing a face, or three walls meeting*: the operation that makes the points ties those of one name, over its inputs as it reads them, and the tie is then carried for good. *Not yet:* a twin that an earlier cut had already removed is not seen. Asking this over whole carriers is wrong: a rib's edge that meets a boss's quarter-round fillet would tie with a point on the part of the ring that no body ever had. This gap needs its own row.

**What ends a tie.**

- *A read of one half of a split.* The author wrote the plane, and the reference says "in the half above". This is N4's present example and it stays. It is also how a user selects one touch point today: split at the plane of the axes and read the point from one half.
- *A name that cites the divider.* `Borders{the bar's x = 3.1 wall}` on one of two like ceilings says "the one with the bar", so it follows the bar. PR 3523's reading of that name stays.
- *Not* a sibling's removal. The name that is left does not mention it.

**Representation.** The table already has what it needs: `Candidate::Of(k)` on a one-entity row *is* "one of a tie". Make the state its own variant of `Entry` (one left of a tie), so no reader can take it for `Unique`; a split's half is the one door that turns it into `Unique`. The number `k` stays out of names.

**Own edges.** N2 already says "where one face meets one line, it is a `Crossing`", with `Outside` or `Inside` for a touch. That holds for a line the author drew. A joint that `circle` puts in is a convention, and a point on it should be named as it would be a hair away. So a plain rod answers alike at every turn.

## The cases

"tied" means that a pick says "one of two" and no selection is made.

| Case | Recommended | PR 12230 + today's narrowing |
|---|---|---|
| both orders; one intersect or one after the other | tied, alike | alike |
| plain rod turned about its own axis | tied at every turn | named at 0,0 and lost by a turn of both rods to 45,45, though the body is the same |
| two unequal arcs, 0° | the point on the drawn edge has a name and can be selected; the other's name (the seams alone) fits both, so tied | first named; the other silently `Unique` |
| the same, at 80° | both tied; the selection made at 0° vanishes, loudly | same |
| rod of two halves | tied: both joints are one line's | named or tied, by the turn |
| three or four drawn arcs | named where a drawn edge touches, else tied | refuses in 5 of 8 poses (row filed there) |
| axis tilted; drawn the other way | tied: the mirror remains | by the stored edges |
| radii unequal, then equal | no touch, so the name vanishes; then tied again | same |
| block takes one point | the other stays tied: "one of two, the other cut away" | **`Unique`** |
| block moved to the other side | still tied; nothing moved, since nothing was selected | **moves in silence** |
| block taken away | tied | tied |
| ring and plane | two names by the sense; with one cut off, its selection vanishes and the other's holds | one name, so the rods' fault |
| two cones | as the rods | tied, then narrowed in silence |

The ring and plane do not build today: "no section of a torus is marched to such a node" (`crates/geom-brep/README.md`, Nodes). So part 2 waits for that, and should be written into N2 now only if Ev wants the rule complete.

## Ratified text that changes

- **N4** (agreed by Ev, PR 3523, 2026-10-01): "a row that narrows to one … moves the names with their roles". Ev's words were "i'm not sure if i'm visualizing the situation correctly … the behavior you suggest seems safe and principled". The PR argued that the bare name means "the ceiling no divider crosses". It does not: it says nothing of a divider.
- Two later rulings point the other way: a selection that cannot hold "says so" (PR 10510), and "What a name cites bare, its entity has alone" (PR 11176, 2026-12-29). The later ones are the redesign, so N4 should follow them. DESIGN `[identity]` also asks for it: at a flip, resolution is "a loud typed failure" where it is not provable.
- The pin `a_divider_moved_onto_the_other_tied_face_moves_the_names_with_it` changes for the bare name and keeps its half for the bar's pieces.

**The sentence for N2 (Verdicts and ties):**

> **A name that fits several places is a tie, however many of them are left in the body.** It is asked of what the name cites, before anything was cut from it. A tie ends only where the reference itself says which one it means: by a read of one half of a split, or by a name that cites what parted them.

**For N2 (Vertices):** "Where two walls touch, the point says whether they face the same way there or opposite ways. An edge that a drawing verb puts in by convention names no point."

**For N4**, the last sentence of "A tie's candidates keep their identity" becomes: "A cut that leaves one candidate leaves it tied."

## What it costs

- A lone point, edge or face that is left of a tie can no longer be selected directly. Today it can. A corner of a rod cut in half *after* a cross-hole is an ordinary example. Edges whose `Ends` cite such a point inherit this. **Measure first**: count one-entity rows with `Candidate::Of` over the suite and the corpus.
- The recourse (split, then read a half) is clumsy. If the count is not small, build the option that PR 3523 set aside: a reference may state *the side of a plane that the author wrote*. It is authored, commutes with reflection, refuses in band, is asked even when one candidate is left, and serves faces, edges and vertices alike. It is purely additive, so it can wait. I would offer it to Ev as a second question.

## The alternatives

1. **Leave narrowing, tie the pair** (main after a tie-only PR 12230). Simple; keeps the silent move. Lost to `[loud-failure]`.
2. **Name by the rod's stored edge** (PR 12230). Tells the points apart in some poses, by where the kernel began a circle. The user sees one body and gets two behaviours, and the bare name beside it still narrows. Right for drawn edges only.
3. **Name by the arc of the circle that holds the point.** Works at more turns, since `circle` is two halves today. It rests on the same convention, does nothing for a revolved rod or a cone, and jumps when both rods turn past a joint in one edit.
4. **Name by handedness or drawing direction.** Always tells the rods apart and survives every turn. It breaks two ratified rules, needs a rule per surface pair, and reversing a rod moves the selection across in silence.
5. **Name by what the seams run to** (the block's wall). Loud when the block changes sides, but every trim nearby renames the point, which PR 11176 rejected for faces. With no block it says nothing.
6. **Store the count, or the candidate's number, in the selection.** The number is storage order (rejected in PR 3523); the count breaks when a like thing is made elsewhere (rejected in PR 11176).
7. **Only the side-of-a-plane reference.** Gives a selection but leaves the silent move for whoever does not use it. An addition to part 1, not a rival.

Part 1 is reversible: going back to narrowing makes more selections resolve and breaks none. The opposite order strands selections.

## For the orchestrator

- **PR 12230** should land for its tie. I would hold its own-edge half until this is answered, or limit it to drawn edges: names it hands out at 0,0 would later be withdrawn.
- **Its row on three or four arcs** asks which of a cylinder's two faces a touch cites. A touch is with the surface, so it cites the faces there as a set, as N2 does for corners.
- **Assumed, not run:** that the block's cut narrows as I read it (you are measuring it); that an n-member intersect reads its pairs apart from the third member; the emitted names of three rods. I ran no build.
- **Rows to file:** the crossing whose twin an earlier cut removed (*Not yet* above); three crossing rods as a tie fixture. I filed nothing.

## Closing

- **Answer:** a name that fits several places stays a tie even when one is left; a touch adds whether the walls face alike; two plain rods' points are a true tie.
- **Argument:** a mirror through both axes swaps the two points and keeps everything that the author stated, so no honest name parts them, and today's narrowing hides that by picking whichever is left.
- **Confidence:** sure on the cause and the mirror; likely on the rule; unsure how many everyday selections it makes ambiguous, so measure first.
- **Framing:** rejected in part. The fault is in how ties narrow, not in what a touch is called.
- **Ratified text:** yes. N4's narrowing (PR 3523) and two additions to N2. The main sentence: "A name that fits several places is a tie, however many of them are left in the body."
