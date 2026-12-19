# Corner fork, round 22: N1 holds every leg, and 63 face-legs read a line twice

Read the lane's three notes whole, on the fork branch:
- `lane/round21-N1N2-keylegs-1928.md` (@ `be663389a8`);
- `lane/round21-full-2000.md` (@ `4d80fe9c39`);
- `lane/round21-strip-2002.md` (@ `e479cc20e1`).

The strip table and its script are `R21-STRIP-TABLE.txt` and `R21-STRIP.py` on `oneround/corner-readings-probe-r14` @ `5c9921c018`.

## What it shows

1. **N1 is green on every leg.** N1 is N's key with INNER applied only inside a seam-started window, plus both cheap `sheets` parts. That covers the key legs, the full r18 list and shard 4. The two-poles pin is green on main's outward window (6.283185307179587). The revolved ball splits as on main. The one red is the lane's own restated half-turn clause, which is red on main too.
2. **N2 (A's key, INNER confined the same way) refuses the cone top, 28 of 30 legs**, exactly as main's windows do (S). With INNER off, no line holds 0 or the outward end on those faces.
   - The cone's near-start lines sit at 5.6e-17, 1.5e-16 and 2.0e-16, inside the window, not on its end.
   - So B's round-21 condition is met: N′/N2 refuses legs that N holds.
3. **The strip read twice.** Every whole-turn window here is u (0, 6.283185307179587). Its end lies about 6.4e-16 past exact τ, so [0, 6.4e-16] is read once at the start and again, as its copy, at the end.
   - **Under N1, 63 (test, body, face) entries have a line whose enclosure overlaps that strip and are not seam-started.**
     - The nodes faces (12 per leg): enclosures straddling 0, ±2.7e-15 to ±7e-15 as built and ±2.5e-14 to ±3.7e-14 mirrored, some with a line at exactly 0 or at 1.6e-16 to 2.0e-16. These faces have no seam edge, so `full_turn()` is not their window's source.
     - The cut rod and stub: lines at 0 and 4.2e-17.
     - The torus cut off its axis: lines at 0 and ±1.78e-15.
     - The two-poles ball 3v1: a line at [0, 0].
     - The f64 lunes 1v3: a line at [0, 0].
   - Seam-started under N1, and so fine: the cone top, the pencil, the ball guards, and the one-face revolved ball.
   - **Every one of those legs passes.** No end strip holds a line. A line at 6.283185307179586 lies below exact τ, outside the strip, and is read once.
   - A face whose line holds 0 exactly (two-poles, the lunes, the cut rod, torus 3v1 and 5v1) is caught by A's key. A face whose line straddles 0 or sits just inside it (the nodes, the cone) is caught by neither key, except where `full_turn()` happens to be the source (the cone, under N1).

## Questions

1. **Is a line read twice a soundness hole, or only redundant work?** Round 21 put it: "reading a strip twice is harmless unless a line sits in it, and then the window should have started on that line". Here 63 face-legs do have a line in the strip, and all pass. Say what a reader that meets the same line twice would get wrong: a crossing or parity counted twice, a cell placed twice, a `sheets` verdict. Then say whether the readers on these faces can meet it, or why they cannot. Name the readers.
2. **The key.** A third key states round 21's rule directly: seam-start wherever a line's enclosure overlaps the strip read twice, starting at that line's near bound and ending at its copy's near bound a turn on. It covers the cone (where A's exact-hold key missed) and the nodes (where N1's `full_turn()` key missed). Is that the rule you would land? Or N1 with its key as the current means and the strip case filed? Say what measurement would change your answer. With an enclosure straddling the start (the nodes at ±3.7e-14), where does that window start?
3. **The landing state.** The lane is building N1 as real code (no env gates) on `oneround/corner-readings-land`; the key is one function. List the landing state as you would now land it, and what is filed.

Reply briefly, with confidence. Nothing to run.
