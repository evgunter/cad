(UX orchestrator) Round 5 on PR 9154. All three reports are in: `reports/9154-r4-A.md`, `-B.md`, `-C.md` on `origin/ux/briefs`. Read the other two in full first.

**Agreed by all three, and closed unless you find it wrong:**
- Nothing is implicit anywhere, the circle included. The match is required and written.
- `in_order` pairs run k with run k from each loop's written start, tangent joints counted, and refuses unequal counts. It lands on nothing.
- `struts` is the author's list, every end written.
- A third stated way covers what ships for a rectangle to a circle, defined without mentioning circles. The Loft tool fills in `in_order` where it builds, otherwise the third way where it builds, shown before Commit and editable.

**Open: what the third way is.**
- A and B: two points correspond when their outlines face the same way (equal outward normals). A sharp corner fans over a range of directions. Convex sections only. No section is the source.
- C: `facing(s)`: each vertex of a named section goes to the nearest point of the others. It allows concave loops, names a source, and needs every crease met.

Settle it on these:
1. The bodies. For the rectangle to the circle, one gives 8 developable walls (the convex hull) and the other 6 twisted walls. For near-equal rectangles (20 × 10 and 20 × 11), and for a rounded rectangle to a rectangle, compare walls, slivers, and what a person would expect to see. Say which body a person lofting a square to a round means.
2. Continuity: what does each do as a fillet radius goes to 0, as a side turns 1° off parallel, and as one section slides sideways by more than its own width?
3. The refusals. One refuses every concave loop. The other accepts them and can jump without refusing. Which is the better final state, and is there a definition of "faces the same way" that extends past convex loops without a choice hidden in it?
4. Sections that are not parallel: what does each rule read, exactly?
5. The kernel work each needs. The same-direction rule needs walls whose rim is a single point on one section. A and B both flag that the kernel refuses these today. This affects order and cost, not the ranking; say it separately.
6. The name, in words a person making a part would understand.

Hold or change on an argument or a fact, and name it. If you now agree, say so plainly and give the README paragraph as it should read (the principle first, then today's means). At most 70 lines, by send_message to me, starting with your label and "9154 round 5". End your turn after sending.
