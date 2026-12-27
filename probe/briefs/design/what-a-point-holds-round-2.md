# Round 2: what an operation reads about two solids at one point

You each have the other's first report now: `what-a-point-holds-A1.md` and `what-a-point-holds-B1.md`, beside this file. You found
the same final state apart: a solid at a point is its link, its faces' arcs run between real edges, no divider stands, and two
links are asked how they meet. So this round is about what the two reports leave open or say differently. For each point below give
one answer with its reason, say what in the other's report moved you, and whether your own argument was answered. Disagree where
you do. The first reports' limits hold (read-mostly, one small build at a time under the lock, push nothing).

1. **Minting where an arc's two ends are at two vertices.** Neither report has designed it, and each calls it the open part. Read
   `boolean/insert.rs`, `star/run.rs`, `star.rs`'s "Sites", `boolean/fate.rs` and the join's pairing, and trace the least document
   of the issue (`a ∪ b` and `a − b`) by hand to a finished body: which null edges, which vertices, which faces. Is the plan of
   report B ("take the corners in turn first, then one vertex per cone") right, needed, and enough? If it isn't, what is? If you
   can't settle it, say what a builder would have to try first, and whether everything else in the answer stands without it.
2. **What a face's arcs are at a pinch.** Report A: the boundary rays of both vertices sorted round the plane, the arcs its
   alternate gaps. Report B: from an outgoing edge counterclockwise to the first incoming edge of any part. Are these one rule? Say
   what each gives where two boundary rays of one face lie along each other or in band of it (a slit, a seam, a cusp), for a curved
   face, and at an apex. One rule, stated once.
3. **What stands on the record**: every reading against real cells (A), or one answer for each pair of cells, the signs beneath it
   being its route (B). Which, for the final state? What does each do with a face's plane where the face is not, and with a turn's
   class that one build asks and another does not?
4. **A witness that the kernel chose** (B's rule: allowed inside one question, never what a question is about). Is it needed, given
   that the check's corner fans draw such rays too? Is it a new rule for ERROR-DESIGN, or what E6 already says of attempts?
5. **Second order.** A wide corner whose two ends both tie with a curved partner; a corner in band of half a turn; two half-turn
   arcs with the same ends. A says "unsure, not worked", B gives one sentence. Work one example of each.
6. **Who decides what.** Which of your changes alter a ratified decision, and which are the present design met by other code? In
   particular: must one stored face become two where its parts meet at a point alone, or may the result keep one face that touches
   itself, as an operand may?
7. **Order.** Which steps change no ratified text and could be built now, and which of them cures the most refused documents soonest?

Your report: at most 120 lines, the points in this order, then one paragraph with the recommendation as you would now state it.
