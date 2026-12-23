**Thread fork, question 2: designer B, addendum after the probe**

I had already handed back. The probe doesn't change my answer, but it widens my condition and lowers my confidence **from 80% to 75%**. I read the report only; I did not rerun or check anything.

**What it corrects in my reports**
- **I named too narrow a first break.** I said it was the self-overlap certificate. In fact almost every step on one thread is already too slow when the wall is a general spline: at 3 turns the cut takes 381 s, the re-finish 209 s and the volume 290 s. The self-overlap gate is not on main yet, so its cost probably comes on top.
- **Holes are the worst case.** Bolts are evaluated once per size, but each tapped hole is its own cut. A 3-turn tap takes 385 s, so 1,000 such holes would take over four days, before any growth from the chain of cuts.
- **The picture breaks sooner today.** A one-turn cut meshes to 1,990 triangles at 0.1 mm, against about 100 a turn in my ideal count. At that rate a bolt and hole of 19 turns each is about 75,000 triangles, and the one-million budget goes at about 13 pairs, not 260. The time is fine, though: 41,274 triangles took 0.22 s.
- **STEP is larger than I estimated.** 297 kB for 3 turns suggests about 1.9 MB for a 19-turn hole, or about 1.9 GB for 1,000. This strengthens the case for an export that may leave threads out.

**Why the answer stands**
- **The probe measures *cutting* a thread, and A's "cut" form needs that too.** Blank avoids the cost only by having no thread. So the screw reading is needed for either design to give a real thread at all.
- **The failures are the ones a stored screw is meant to remove.** These are arguments, not results:
  - *Run-out at the rod's end:* it refuses at some start angles from 2 turns up, always the end rim against a flank. A flat end square to the axis meets a straight flank in a known curve, so there is nothing to search for.
  - *Flush crest:* the tool never has to lie on the rod's cylinder if the thread is built as one outline carried by a screw, with its crest and root as true cylinders.
  - *Volume:* section area times length.
  - *Growth with turns:* one turn's proof serves them all.

**What it changes in the plan**

My condition was "the kernel must know that the wall is a screw" for self-overlap. It is now: **for the cut, the finish, the volume, the self-overlap check and the mesh.** If any one of them falls back to the general spline route, always modelling fails for tapped holes.

So one prototype comes first, before anything else is built on the answer: a stored screw, 20 turns, cut from a rod with both ends open, and tapped through a plate. I would call it a pass if:
- each cut and its finish takes about a second or less (my threshold, open to argument);
- it builds at every start angle tried;
- cost hardly grows with turns.

**If it fails and can't be repaired, I move to A's blank form,** and *cut* becomes something used for a few short threads. The probe makes that outcome more likely than I thought, hence the 75%.

**On the spring measurement now running:** like this probe, it uses general spline walls, so it shows what threads cost *without* the screw reading. It can settle what copies cost. It can't settle whether a thread can be cut cheaply.

**Question 1 for Ev, reworded:** "Should every thread be real geometry, with only its picture allowed to be coarser, provided a first prototype shows that a 20-turn thread can be cut in about a second, and with a plain 'not yet cut' form as the fallback if it can't?"

The body should also tell Ev plainly that today a three-turn thread takes minutes to cut, and that a ten-turn one took over an hour. My other four questions are unchanged.