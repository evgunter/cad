# The thin lemon's band — stage 1, ruled (06:41Z 2026-12-05)

Go on to stage 2 with the fix you propose: in `curved.rs`, a face whose strip
wraps and whose two rows are both singular gets at least one interior row
(`nv` floored at 2 in `grid_counts`, after the arm match, read off the
polygon). It is the lane's own, it reads no face across an edge, and the
mechanism you measured (every boundary point on one meridian, so no triangle
the CDT lays can be kept) is the reason, not the lemon.

With it:

1. **State the condition by what it is for**, at the floor: a wrap strip with
   both rows singular has every boundary point on one meridian, so a patch
   with no interior row has no triangle. Not "the lemon". One sentence, present
   tense; the measurements go in the PR body.
2. **The wrap edge at its fewest chord points.** Your stop cell has one chord
   point on the wrap meridian. If the chord pass can lay the wrap edge as a
   single segment apex to apex (find out; if a floor forbids it, name the
   floor), that cell is a row too: with one interior row its triangles are
   (apex, apex, row point), and it must close, wind and stay within δ.
3. **The trimmed lane's spindle** (a lemon with a ring or a cut), which you
   name as the blind spot: probe it in stage 2 and report the table. A panic
   there on a valid body is in scope only if the same floor cures it; if it is
   another mechanism, file it on this program's slate with the body and go on.
4. **Mutants**: the floor removed reds the witness with the census's stop; the
   floor applied to a strip that does not wrap, or to one with a single
   singular row, moves a pinned count (say which row holds each, or add one:
   the floor's condition is two facts and each needs a row that reds when it
   is dropped).
5. **Scales**: your class table shows the stop at every scale where vspan is
   under the lattice step. The witness covers at least two scales and δ on
   both sides of the band's width, not the one `R`.
6. Your "expected to move: nothing pinned" is a claim until the fast sets, the
   slow rows of the files you touch and the goldens have run; report it as
   run.

Nothing here needs `tessellate.rs`, `join.rs` or `chords.rs`. PR 7615's
integrated head is still not pushed; I will tell you when it is.
