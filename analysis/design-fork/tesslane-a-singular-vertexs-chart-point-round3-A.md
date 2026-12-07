## For the orchestrator

**1. `Singular::Collapsed`: the other reading answers it; I withdraw the third case.** Checked by reading `decision.rs` on `9cc85e7b822`, not run.
- `AzimuthRule::of` maps `(true, Singular::Collapsed)` and every aperiodic chart to `Aperiodic`, whose doc says "the joint's chart-space gap decides (`spline_gap_closes`)". The images meet in the chart, so there is no side: ordinary, label none.
- `(true, Singular::Off | Singular::Sides(_))` maps to `Marks`, under the comment "A joint at a collapsed side's point that walks no side is an ordinary one". `decide_joint`'s tail returns `by(ordinary)` when `side_walked` answers `SideWalk::Off`. Label none again.
- So the branch's `On | Sides | Collapsed => true` over-reads; that is a defect of the branch.
- One precision for whoever types the label: it is the walk (`SideWalk::Along` / `Corner`, or an analytic `On`), not the rule used. Where a walked side frees a channel the net closes, `decide_joint` still takes the ordinary rule for the element ("the side's turn, which no reading states yet"), but the joint walks the side and is labelled so.

**2. The clause: leave "keeps both images' own values" to the code's doc and the topo README row.**
- An image's value is always readable through its map; the clause's last sentence already says what an image stores, and the README row already carries the enclosure reader. Putting it in the table states a struct's fields.
- Point 1 changes my wording slightly: the subject is a joint that *walks* a singular line, not any joint on the singular set. Final sentence (replacing from "and every joint's chart point" to "there"):
> and every joint's chart point: where two held lines cross, their meet, and elsewhere the image's value there. A joint that walks a singular line of the chart (two, round a net's corner) holds it, recorded with its element, and is a side of the loop along it: each image ends on that line, at its own coordinate along it.

**3. To Ev: show it in my round-2 words, with these changes.**
- Heading: "**Stored, not decided again at read** (flagged because it changes EMBED's parked half)". It is one answer with a consequence Ev should see, not two defensible ones. The other designer and I agree on the substance and on the sentence about `Lift::joints`.
- Why I still show it rather than call it settled: the sentence that settles it is from an agent commit (`ccd4828d6d4`) whose sign-off I could not check, and the branch on the other side belongs to work Ev approved.
- Append to that item: "That method would also stop calling a joint singular where the joint decision does not: at a collapsed side's point where the joint walks no side, and on a net collapsed under the band."
- Replace the clause wording in my text for Ev with the sentence in 2.
- I accept the other designer's sentence for the code's doc: "`Lift::joints` reads each joint's kind, and the line a singular one walks, from the stored decision; it takes no band."
