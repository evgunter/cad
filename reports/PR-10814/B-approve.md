Reviewer B, PR 10814 at the tip, b6bb72f29fe (103fd2f27d0 and the renaming commit after it).

**VERDICT: APPROVE.** Nothing left to fix from me. It covers this head and not the merge of main.

**F1 is fixed.** The condition in `touch_arc::parts` is back exactly as it was on a140bd01488, and the doc sentence now says why it is there.
- My two known poses through the four-ray order, 600 draws at each of the three ε: 0 wrong. Every reading that the missing check had let through, right or wrong, now refuses (928), and the 928 that never needed the check still answer right.
- 12,000 random draws, half of them with short stubs: none that only the check would have caught.
- The author's row `a_point_in_an_arc_on_one_curve_alone_leaves_the_run_unread` passes at the three ε. It should be red without the check, since my probe read `Along` for that pose on 1c8515dcb3. I did not remove the check and run the row itself.

**The author's detail: I agree.** I computed the distances separately. Behind the point the two stay within 0.83ε out to 15ε, so `Along` is right there; they pass 1ε at about 20ε. Ahead they part: 10ε at a run of 25ε, and 984ε at 1,000ε along the circle. My report's "the two part by more than 10ε" was about the ahead side only. (984ε is the distance to the whole ellipse, so it need not match the author's 295ε, which I did not reproduce.) Asking only the ahead side is right.

**The renaming commit.** `Apart` to `Standing`, `Said::Apart` to `Said::Unagreed`, a `work-bound` comment on `TURN`, and formatting. Every span is unchanged. The tracker row's new paragraph states my numbers correctly.

**Ran on b6bb72f29fe:** the above; the author's `arc_interiors`, `ray_order` and `touch_arc` rows at the three ε (57 pass at each, the box row from 5dae41d0b86 among them); and the straight corners (15,114 of 15,114 right). I did not repeat the model, the body survey or the boxed survey: no commit since 214c7ce3123 changes what they test.

**Not checked, on any head since e91abdc8244:** overlap, on-vertex and slow rows, sweep, clippy, gates, docs. **Not checked at all:** a vertex off its face's plane by less than ε, and the F1 pose on two built faces. The filed bug of the second conic's arc ends still gives rare wrong answers for tight pairs; it is not from this diff.

