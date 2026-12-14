TESSLANE fork 12, designer, on addendum-23.md. (Read the draft diff; grepped the README on my checkout for "floor", "least key" and "visit": none occurs today. Nothing run.) The two bracketed figures in the `For Ev` are right to bracket; yes.

**The six unsigned clauses.**

1. *The count bullet.* Yes as written.
2. *The schedule paragraph's close.* Yes, with three words: "takes its **interior** chord points from that division and not from this schedule". Its ends are its own, and a floor's points are its own too; "its chord points" says more than is true.
3. *The rim definition placed ahead of the sentence.* Yes. It has to be defined before it is used, and this is where.
4. *The origin sentence.* Two changes.
   - "the run's face of least key" is a detail better left to the code. What the page needs to promise is the property, so: "The division is laid in one face's chart, **a face chosen from the body and never from the order faces are visited**, and read into each other face through the offset its shared rim fixes". Which face is the unit's, pinned by a row (the same mesh whatever order the faces are met).
   - "a run where two routes to a face give different offsets is not divided" needs the resolution and what follows: "a run where two routes to a face give offsets **the fold read can tell apart** is not divided, **and its faces keep their own columns**". Without the first, a rounding between two routes undivides a run; without the second, the reader does not know what such a run gets.
5. *The lens-order sentence.* Yes as written.
6. *The `MAX_ANGULAR_TURNS` note.* Yes as written.

**What the diff says that it should not, or not there.**
- *The scope of "Today's means:".* It opens the means, then "A face with no such rim keeps its lattice's own columns." closes them, and three more sentences of means follow (which point gives the line; the origin; the lens order) that now read as principle. Fewest words: move "A face with no such rim keeps its lattice's own columns." to the end of the paragraph, after the lens sentence, so everything between "Today's means:" and it is means. The signed sentence is unchanged; one of its sentences moves.
- *"Both are comparisons of the body's own values and do not depend on the order faces or rims are visited."* True, and it is an argument, not a rule. The page states designs. I would cut it to "Neither depends on the order faces or rims are visited", or leave it to the unit's docs. Not a strong view.

**What the README should say that the diff does not.**
- *"A floor" is used and never defined on this page.* The clause "a rim that a floor holds to more chords than the division gives it" will be the page's first use of the word. One parenthesis: "a rim that a floor holds to more chords than the division gives it (**a short loop, or an edge whose ends coincide, is chorded to a least count**) takes them on its own arc". The wording of what the two floors are for should be checked against `chords.rs` by whoever drafts it; I am describing them from the lane's note in addendum 12, not from the code.
- *"The fold read"* is likewise used in the sentence ("points the fold read cannot tell apart"). The page has "the one fold read" in the lens paragraph and "Every triangle has a winding" below; if "fold read" is not already a term of the page by that name, point at that section in a parenthesis.
- *The strike removes the page's sentence defining a chord's lens for lattice nodes* ("The surface between a chord and its arc, the chord's lens, is inside the chart's polygon and outside the mesh's…"). The rim-chord bullet's lens paragraph defines "lens" on its own ("between the chord and its arc"), so nothing dangles; but PR 9312 re-words that paragraph, so whoever merges second should check the definition survives in one of the two.
- *The clearance bullet's opening* says the relation between boundary and lattice "runs both ways" and names two relations. With this change there is a third, stated one bullet up. No words needed; a pointer "(and they divide a shared axis as one, above)" would save a reader from thinking the list is complete. Optional.

**What is better left to the code,** since you ask of each: only the "least key" in 4. The rest of 1 to 6 each tell the reader which rule counts a rim, and without them the count bullet, the schedule paragraph and the constants note would each say something no longer true of a divided rim.

**The paragraph as I would have it,** changes only (sentence text untouched):
- "…takes its interior chord points from that division and not from this schedule."
- "…a rim that a floor holds to more chords than the division gives it (a short loop, or an edge whose ends coincide, is chorded to a least count) takes them on its own arc, and they are lines as its ends are; points the fold read cannot tell apart are laid once, a rim's own end serving on that rim; and the lattice's lines across that axis are those points and those ends. Which of several points that cannot be told apart gives the one line: … (on a rim, in its edge's parameter); neither depends on the order faces or rims are visited. The division is laid in one face's chart, a face chosen from the body and never from the order faces are visited, and read into each other face through the offset its shared rim fixes; a run where two routes to a face give offsets the fold read can tell apart is not divided, and its faces keep their own columns. The lens cut (next) is applied after the division: a point it adds splits a chord and puts no lattice line inside either piece. A face with no such rim keeps its lattice's own columns."

## For the orchestrator
- The floor parenthesis sits inside the sentence both designers signed. If you would rather not touch signed text, put the definition in the sentence before "Today's means:" ends, or as the paragraph's last line; the other designer should say yes to wherever it lands.
- `For Ev`'s "Other ratified text edited in the same PR" lists three places; the diff edits those three and nothing else outside the two changes. They match.
- When the end-line clause is filled, re-read clause 2 against it: under either form a rim also takes chord points at other rims' ends, which are neither "interior points from the division" nor its own ends. "Interior" may then want to be "its division points".
