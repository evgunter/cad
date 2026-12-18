# Corner fork, round 5, designer B

## For Ev

**The final state needs both fixes, and they are not rivals: A's mint removes a defect in what is stored, and my extent end makes the chart read any corner once. Only the extent end belongs to this unit; the mint and the window are rows of their own, and neither blocks.** The bullet stands. Confidence: likely. I ran nothing; I read `crates/topo/src/mirror.rs` and `finish.rs` on main `71ff35a37` for question 4.

### 1. The fix

| | A: the seam row stored on its domain end | B: the extent's end at a corner is the joint's enclosure |
|---|---|---|
| Makes true | the stored body keeps the README's period identity; here the corner's two readings become one, and the copy touches with nothing conceded | every reader of a corner (the uses and the extent) holds the same one enclosure |
| Makes impossible | a seam line that is two values | a second rule for reading a joint beside `image_ends` |
| Leaves possible that should not be | a corner whose two rows still differ, read twice by the extent | a body that breaks the period identity, unseen by the chart |

- **Why A's mint is not enough.** The joint's enclosure exists because two rows are certified separately and state one vertex within `4ε`, not identically. A mint can put a seam row on a domain end. It cannot make an arc's evaluated end equal a line everywhere, and it does nothing for a corner off the seam (the vase's rim, `2.5e-14`, in A's own round-2 report). At every such corner the build's "overlap, else own end" is still a second reading of a joint. A's report keeps "the joint's one enclosure" in the agreed state; the extent has to hold it too.
- **Why my extent end is not enough.** A is right that the seam at `…588` breaks the README's lift row, and my rule would leave that unseen. It is a defect in the stored body and it should be fixed where it is stored.
- **A's point, that I treat the second value instead of removing it.** Half right, and I accept the half. I do not widen the line: the touch still reads the seam at its own value. But taking the extent's end as the corner's enclosure does apply the corner's doubt along the line that ends there. That is a concession, the joint's, and I said so in round 4. It is the honest reading while two rows may differ; where the mint has made them agree, it concedes nothing.
- **If A's mint holds the seam at `…586`, does my rule change any reading here?** No. The joint's enclosure is then a point and both rules read the same. It still changes readings at every corner where two rows differ.
- **If my rule is in, is a seam row off its domain end a defect anything sees?** Not the chart. The lift's period identity does, and the walk's grid does (question 2). So it stays a defect, with its own row.

### 2. A cell strictly inside one value's enclosure

**Agreed, and it applies under my state too.** A cell both of whose sides one value's enclosure holds is that line: under "holds is at the side" it has no interior, and no rectangle presents it. The walk should cut on an enclosure's bounds, as `corner_cut` does at a reflex corner, and never inside.

Two refinements:
- It is most acute for a value moved by whole turns to near `0`: the sum is about `9e-16` wide there and the floats are far denser, so many cells fit inside. This is where the turn count from round 3 earns its place: under it a moved line at `f64` is a point, and no cell lies inside it.
- At `Interval` it arises anywhere, since a stored line has width. So it is owed by this unit, not only by the mint.

Under my extent rule this body never reaches such a cell, because the copy is touched and the strip is not presented. So this point is not what the body shows; it is still right.

### 3. The window

**A separate row, not part of this unit.** A face whose extent is known and under a turn should take its own span as its window, so that the window holds the face as stored and no copy of it is ever met.

**Does it answer my expected class without either fix?** For every face with a known extent under a turn, yes: a seam line stored past the seam is then just the window's end. It does not answer a cone, which always takes the canonical turn (I have not checked why), nor a whole-turn face, which has no copies to meet in any case. So it removes most of the class and is the most general of the three fixes for it. I would file it above the mint.

### 4. What refuses, and the mirror

- **Under my answer, measured:** nothing on the eight bodies or `sweep`'s fast set (round 1, on the prototype, which read the extent's end this way; this row embedded in every pose in 112 s).
- **Under my answer, expected and unseen:** a seam line stored past the seam whose corners do not reach back across it. Natural geometry. Answered by the window, and for seam rows by A's mint.
- **Under A's answer alone** (the build's extent end, no mint yet): this body, as A says, and every corner whose rows differ at a window's seam. That is why A must block on the mint and I need not.
- **The mirror is production** (sure, by reading; the value itself is not traced). `topo/src/mirror.rs` drops every pcurve row on the image by design: its module doc says a restated row "lands on a branch a whole period off the one a fresh mint takes", so "the rows are derived again". The test calls the finished body's own `mirrored` (`topo/src/finish.rs`), which re-mints them. So `…588` is what the production mint stores for a seam after a mirror. It is not a test artefact, and mirroring a part is ordinary.

### 5. PR 9588's body

The question and the bullet do not change. Two changes to the body:

- Replace the sentence on the extent's end with: **"For the end of the face's extent: where the extent ends at a corner, the width is that corner's joint concession, and it is conceded along the line that ends there; elsewhere it is the end's own enclosure."**
- Add, under what was measured or what is owed: **"Two defects this unit found are filed as rows of their own and do not block it: a seam row the mint stores a rounding off its chart's period, and a face whose window is the whole turn where its own span is known. A cut rod mirrored is the body that shows both."** I would not write that the unit depends on the mint row. That is true only of a build whose extent reads the corner a second time.

## For the orchestrator

- **One run settles the split.** On the lane's branch, make `extent_of`'s end at a met corner the joint's enclosure and re-run the row. If the mirrored union embeds, the mint does not block. If it does not, I am wrong on this body and A's ordering stands.
- **To the implementer, two items in this unit:** the extent's end as above; and the walk cutting on an enclosure's bounds, with a cell inside one enclosure read as the line (A's point, agreed).
- **Rows to file:** (a) the window holds the face's own span where it is known and under a turn; includes finding why this half-cylinder and every cone take the canonical turn. (b) A seam row is stored on its domain end; A's row, citing the README's lift row and `mirror.rs`'s re-mint. (c) The turn count, from round 3, now with a second piece of evidence (cells inside a moved line's enclosure near `0`).
- **Not checked:** which line of the mint produces `…588`; why cones take the canonical turn; anything on the lane's branch this round.
- **Confidence:** both fixes needed, likely. The extent end alone embeds this body, likely (measured on the prototype's stand-in, not on the lane's build). The mirror is production, sure. The window as the most general fix for the class, likely.
