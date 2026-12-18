# Corner fork, round 4, designer B

## For Ev

**The agreed rule stands as written. The body is evidence that the build reads the end of the face's extent as a second reading of a corner, which is the thing the rule exists to remove.** The bullet for "Float rounding" does not change. One line of PR 9588's body should, because it understates what is conceded at that end (below). Confidence: likely. I ran nothing new this round; what follows rests on reading the lane's branch at `069093baf` and on my round-1 trace of this same row on the prototype (`oneround/corner-prototype`, `CORNER_TRACE=1`).

### 1. What the body is evidence of

**Where the `1.5e-15` comes from.** Two rows meet at the vertex on the rod's seam, and they state its `u` differently:
- the seam's row holds the line `u = 6.283185307179588`, two ulps past `TAU`;
- the rim arc that ends there has its own image end at `6.283185307179586`, which is `TAU`.

My round-1 trace shows both: the arc's range read as outer `(π, …588)` and certain `(…, …586)`, so its end is the joint's enclosure `[…586, …588]`; and a line held at `…588`, seen moved a turn back as `[8.9e-16, 1.8e-15]`. On a rod of radius 1 the two readings are `1.5e-15` m apart, far inside the `4ε` the body's certificates bind a corner's readings to.

**So is the face past the seam?** Only by the seam row's stored line. The arc that bounds the face along `u` stops at `TAU`. These are two readings of one vertex, not a face that runs on.

**What the build does with it.** On the branch, `clearance::extent_of` ends the extent at "the enclosure of its greatest value" (its new row `an_extents_end_is_its_greatest_values_enclosure`). At a corner it takes the two rows' overlap where they overlap and otherwise keeps the moving row's own end. At `f64` both readings are points, they do not overlap, and the end is the point `…588`. That is a rule for reading a joint that sits beside `image_ends`' one enclosure: the README's row says a reader in enclosures "holds one reading of a joint and never two to compare", and the extent holds a second.

**The lane's inference about thin cells does not follow** (likely). The strip at `u ∈ (0, 1.5e-15)` is the same surface the window's last cell already holds: the canonical window ends at `…587`, between `2π` and the line. So the first and last cells of one face hold the same points, and no certificate can part a face from itself. This says nothing about whether an ulp-wide cell that holds face read nowhere else certifies. That question stays open.

### 2. What the chart should read here

**The extent's end at a corner is that corner's joint enclosure: the one `image_ends` gives the uses.** Here it is `[…586, …588]`. Moved a turn back it is `[−8.9e-16, 1.8e-15]`, which holds the window's start `0`, so the cell touches that copy and does not meet it. This is what my round-1 report asked for ("the enclosure of the line or joint the extent ends on") and what the prototype did, by a stand-in. On it this row embeds in every pose, the mirrored union included, in 112 s (main: 104 s).

**This is a change to how the build applies the rule, not to the rule.** The rule says an enclosure of one value that holds the side is at the side. The build chose the wrong enclosure for the value: the greatest reading, where the value is the vertex and its enclosure is the joint's.

**What it concedes must be said plainly, and PR 9588's body should be corrected on it.** The body says that for the end of a copy of the extent the width is "the enclosure of that end moved by whole turns". Where the extent ends at a corner, that width is the joint concession's bound, not a rounding, and it is conceded along the whole line that ends there: a strip of the chart beside the seam, as wide as the corner's two readings are apart. Here that is `1.5e-15`, where main's `chart_slack` concedes `1.4e-14`. It is sound on the bound the chart already rests on, and the face in that strip is within that bound of the shared seam edge. But it is the joint concession reaching along a line, and the module doc's entry for the sheet's overlap should say so in those words.

**A second thing this body shows, which I would file and not fold in.** The face's extent is half a turn, `[π, …588]`, yet its window is the canonical turn `(0, …587)`, which does not contain the extent: the last ulp of the face is in the window only as a copy at its start. `clearance::window_of`'s own comment says a narrower window "would leave part of the face outside its window". A window that held the face's extent as stored would never see this face at `u ≈ 0` at all. I did not check why `bounded_chart_window` gave this face no window of its own; unchecked.

### 3. What refuses under this answer that main builds

- **Measured:** nothing on the eight bodies, at `f64` and at `Interval` as far as each row runs, nor on `sweep`'s fast set (round 1, on the prototype, which read the extent's end this way).
- **One class I expect and have not seen:** a boundary line at the canonical window's seam, stored a rounding past it, whose corners' joint enclosures do *not* reach back across the seam. That happens where the edges meeting the line evaluate their ends to the same side as the line. Then the extent's end is a point certainly past the seam, the strip is certain, and the face meets itself across the window's ends. Main's slack hides it.
- **Is it natural geometry?** Yes: a cylinder or a cone cut along its seam meridian, in a moved pose. Cones always take the canonical turn.
- **What answers that class** is the window, not the reading: a window that holds the face's extent. Reading "holds" wider to cover it would be a slack by another name.
- If the lane's tally shows that class, it is a newly refusing class on natural geometry and goes to Ev with the window as its fix. If the tally shows only bodies like this one, where a joint's enclosure holds the seam, nothing newly refuses.

## For the orchestrator

- **To the implementer:** `extent_of`'s end at a met corner is the joint's enclosure (`Lift::joint_reading`, as `image_ends` hulls it), typed as an enclosure of one value. The overlap-or-own-end rule and the row that pins "greatest value" go. Off a corner (a curved row's box) the end stays a hull of many, as the branch has it. A joint at a chart's singular vertex is not one value (round 1's lune); the branch already records those.
- **A check that decides between my account and the lane's, one run:** on the branch, print the joint enclosure in `u` at the seam vertex of face `5v1` in the mirrored union. If it is `[…586, …588]`, my account holds. If both rows read `…588`, this body is in the class of section 3 and the window is the fix.
- **For the lane's tally:** ask it to split refusals by whether the corner's joint enclosure holds the window's seam. Those that do are the build; those that do not are the window.
- **Rows to file:** the periodic window not containing the face's stored extent (design; cites `window_of`'s comment and this body). I would hold it at P2 until the tally says whether the class of section 3 is reached.
- **PR 9588:** the bullet stands. Correct the one sentence on the extent's end as above before Ev reads it again. The question to Ev is unchanged.
- **What I did not do:** measure on the lane's branch; trace the mirrored pose itself (my trace is of this row's earlier poses, where the same two values appear); check why this face takes the canonical turn.
- **Confidence:** that the two values are one vertex's two readings, likely (traced in round 1, not on the mirrored pose). That the build's extent end is a second reading of a joint, sure (read on the branch). That the strip is a double cover and so no evidence on thin cells, likely. That the class in section 3 exists, likely; that any body reaches it, unsure.
