(9818 reviewer) Delta read of b3aa3abae1. **Verdict: merge after named fixes: F1, F2 and F3.** F1 needs a short re-read of `captions.rs`; F2 and F3 don't need me.

Both round-1 MAJORs are fixed, and all four of the lane's breaks are real. One new MAJOR, which I sent you earlier.

My rows: `ux/spaces-said-reviewer-tests` at **a53139ec7**, one commit on b3aa3abae1. Both new rows FAIL at that head, for F1 and F2. The lane has since pushed 6e2207bd4 (the re-point button). I looked only at its file list, so nothing here covers it.

## Findings

**F1. MAJOR, sure. A caption stands under a body in the world and says it is not in the world.** `pane/captions.rs:103-112` (`seen`) and `:173` (`place`).
- Cause: all of a space's bodies are joined into one box and the caption is centred under it, whatever stands in the gap.
- Scene: A at the left in its own space, a copy of B at the right in A's space, a copy of W between them in the world.
- Seen: "in the space of A, not in the world" is centred just under W. Clicking W makes the Properties say "in the world".
- How often: with the row tilted level, 30 of 30 captions over 30 orbit steps had W as the first body straight above them.
- Possible fix within your ruling: don't draw it where another space's body is over the caption and none of its own is. Anchoring to one of the space's bodies would jump when the choice changes.
- Row: `no_caption_is_under_a_body_of_another_space`.

**F2. should-fix, sure. A named space hides its owner.** `spaces.rs:105`.
- The owner is dropped from "with" because the space's name already says it. When the space's variable has a name, it doesn't.
- With A's space named `bench`, the copy in it reads "in `bench`, not in the world" and never mentions A, which stands there.
- Fix: drop the owner only where the space is said as "the space of X".
- Row: `a_named_spaces_owner_is_said_to_stand_there`.

**F3. should-fix, sure of the cost, unsure how much it matters in release. The idle-frame measurement leaves out the captions.**
- The PR body measures "one body copied N times in the world". `mixes_spaces` is false there, so none of the caption code runs, and the table can't show its cost.
- Where captions are drawn, each frame projects 24 points for every drawn face (`captions.rs:103`), even when nothing has moved.
- Debug build, idle frame, N copies of a block in the source's own space, captions on and then switched off:

| Copies | On | Off |
|---|---|---|
| 100 | 77 ms | 33 ms |
| 300 | 324 ms | 209 ms |

- These are 15-frame averages, with both runs going side by side, so read them as "roughly double at 100", no finer. With the copies in the world, on and off differed by no more than the noise.
- I have no release number: I stopped that build because it was taking too long. I did not time main.
- Fix: add this scene to the lane's release table. If it shows, keep the boxes until the camera or the picture changes.

**F4. For your judgement, sure of the behaviour. One caption among several spaces misleads by silence.**
- Four blocks in a row, each in its own space, opening view: only Block 3 is captioned. The other three captions have no free place and are left out, so those blocks look as if they are in the world.
- This follows from "one place, or not drawn", so I don't count it against the lane. The F1 fix will leave out a few more.

**F5. nit, sure. One line calls a split's half by the whole split.** `frame.rs:3048`.
- With "copy 2 of Split's above half" selected, the offer line says "a placed copy of Split: a feature on it belongs to this copy alone".
- Likewise "the copy of copy 1 of Extrude" is called "a placed copy of Extrude".

**F6. nit, sure.** An unlabelled `new_space()` reads "in Space, not in the world" in the caption and the Properties. True, but it reads like a missing word. The words are the kernel's.

## What you asked me to break

**1. The two MAJORs: both hold.**
- Behind the eye: my unit row draws 154 captions over 1,188 cameras and none is over the bar. The driven row draws 24, none over a body. Neither passes by drawing nothing.
- The copies fold: none to six copies and back moves no row under the resting pointer.

**2. The caption: steady, apart from F1.**
- No jumps. On the tubes, 240 slow orbit steps at each of four zooms: the largest step was 19 pt, during a steady turn. On the "between" and four-block scenes, orbit, pan and zoom never moved a caption more than 12 pt in a step.
- It does come and go on Ev's tubes. Over 240 steps it was missing for 47 at the opening view and 97 at 40 points of scroll. Nearly all the gaps last 5 steps or more; the shortest was 2. I'd call that calm rather than flickering.
- At one pose, 60 points of scroll in, it was missing for all 360 frames of a small orbit, a pan and a zoom. The Properties still say the space.
- Covering: nothing covered in the bar rows or in the three scenes I looked at as pictures. I did not click under every caption in the sweeps.

**3. Names: true and grammatical, apart from F2, F5 and F6.**
- The 59 generated documents still pass.
- I also read a document with single copies, a pattern, a split's half copied twice, copies of copies, a union and its copy, and a new space. Graph, Properties and "Read by" used the same words, and the numbering was right.
- Not checked: hovers, and the status line's sentences, beyond reading the code.

**4. Resting pointer and idle frame.** The pointer holds, as above. The idle frame is F3; the PR body still says "Being measured".

**5. The rows and the breaks: real.** I put in all four breaks and each named row failed:
- no near-plane clip: 289 of 537 captions over the bar in the unit row, 11 of 36 in the driven row;
- the fold drawn outside the hold;
- patterns and single copies sharing one count;
- the re-point offered regardless.

**Also read, nothing wrong found:** the merge 1b0686364e, and `copies.rs`. Its index starts empty in a clone, is never written to the file and never affects equality.

**Style questions:** I did not go through Q1–Q8 one by one this round, and have no style finding.

## Not tried
Display scale 1.5, other themes, mirrors, instances, captions beside failure callouts or an open profile edit, clippy, the gate and the full suites.

Nothing of mine is left running. Only the test branch was pushed, and I posted nothing to GitHub.
