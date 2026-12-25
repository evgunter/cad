# Round 2, designer B

## Recommendation now

**Sign A: at `f64`, ask the enclosure of the construction and refuse past the headroom `(K − 1)·ε`, on one condition below. I withdraw double-double and my reach on traces.** (likely)

I built a scratch copy of the PR's tree and ran probes in it. Model figures are marked as such.

## The three questions

**1. The flat side at y = 600: none of us had it right (sure, measured).**
- The wall is stored exactly (origin y = 600, normal (0, −1, 0)), and the pen is exactly as written (y0 = 599.999999).
- What is off is the **sketch frame's pose**. The probe builds that frame from a corner of the block and moves it back 600 m. It is stored with its origin at y = −1.137e-13, one unit in the last place at 600.
- In exact rationals from the stored numbers, against the leg's length:

| Slope | Built, from the stored numbers' exact corner | That corner, from the written one |
|---|---|---|
| 1e-4 | 9e-6 ε | 1.136ε |
| 1e-6 | 2.4e-5 ε | 113.6ε |
| 1e-7 | 1.6e-6 ε | 1136ε |

- **So C's "formula loss" is refuted:** `ray_to` is accurate, and there is nothing to fix there. Our "last place at 600" has the right size, but the number that is off is the frame, a third held input.
- **It also refutes my part 3.** A frame can stand at the origin and still carry a rounding from 600 m, so a reach levered at present coordinates misses it. That is the argument we all used against PR 11210's arm.

**2. How wide the enclosure is where the error is small.**
Model: 100 random traverses per row, twenty legs, then a last leg run to a written height. Figures are the worst of the 100. "Refused" is past 9ε.

| Twenty legs | True error | Enclosed | Refused |
|---|---|---|---|
| bearings, 5 m, 1:200 / 1:5000 | 0.003ε / 0.08ε | 0.04ε / 0.9ε | 0 / 0 |
| bearings, 45 m, 1:200 / 1:5000 | 0.04ε / 1ε | 0.3ε / 8ε | 0 / 0 |
| `.turn(δ)`, 5 m, 1:5000 | 0.23ε | 45ε | **100 of 100** |
| `.turn(δ)`, 45 m, 1:200 | 0.05ε | 16ε | **53 of 100** |
| the same two, headings held as one summed angle | as above | 2.1ε / 0.7ε | 0 / 0 |

- **With bearings, A refuses nothing here that a surveyor would draw.** The kernel's own widths agree: the widest vertex at 1:200 was 0.05ε for 5 m legs and 0.2ε for 25 m.
- **With turns, A as it stands refuses ordinary drawings.** `UnitVec2::turned_by` multiplies the heading's width at every turn. Holding the heading as a base direction and one summed angle, with one sine and cosine, cures it. That is README W1's own rule.
- **What still refuses while right:** about 900 m of computed path run out at 1:5000 by turns (54 of 100 at 45 m legs), or under about 1:5000 by bearings. One written height on the way clears it.

**3. What goes wrong later: the union says two solids, and nothing else (sure, measured).**
- The document: a wall whose corner comes after 803 m and 671 m legs and a 1:100000 run to a height, and a block whose side is typed at that corner's x, to `f64`. The two are unioned.
- **The corner is 17.3ε short.** The union succeeds as `Assembly`: 2 solids, 14 faces, no contacts. The two walls stand 17.3 nm apart. With the last run at 3e-6 the gap is 57.8ε and the answer is the same.
- **The first wrong definite answer is the Boolean's reading of the two walls as apart.** The author sees a part in two pieces. No coincidence is recorded, so the `unproven-coincidence` lint has nothing to report.
- Where the corner was 2.6ε or 8.8ε over, the union refused in band: "whether a point lies inside a face … is undecided". That is loud, but it blames the wrong place.

**This gives the headroom its reason.** A corner within `(K − 1)·ε` of its place, against geometry truly coincident with it (within ε), reads at most K·ε apart. So it is never *definitely* apart. At the headroom the silent case is excluded, and what is left lands in band. A threshold at ε buys no more verdict safety against exactly placed geometry, and refuses canals.

## What moved me, and what did not

- **Moved, by question 1:** held inputs need an enclosure too, since no reach over present lengths is sound. So double-double would need A's instrument beside it, and be a second arithmetic for the rest. A alone is one instrument.
- **Moved, by the table:** I rejected A on the 45° turns. That was a fault in how a heading is held, not in A.
- **Not moved:** the principle that an outline is a cache of its program and is certified against it (`[intent.stored]`, `[tolerance.residuals]`). A is that certificate, and the PR should give it as the reason. It also answers why an `f64` build may ask an `Interval` question here: this is a cache's residual check.
- **Not moved:** the test is whether other geometry is *built from* the place. A says the same.
- **My own argument against A was half answered.** The enclosure still overstates by about 10 to 30 times in the turn-free rows. I now accept that, because the class it costs is thin and has a remedy.

## Can I sign the others?

**A: yes, on one condition and two sentences.**
1. *Condition:* the heading is held as a summed angle before, or with, the question. Otherwise turn-drawn outlines newly refuse, and that class would have to go to Ev.
2. *The text says what a trace's enclosure covers:* the step's own arithmetic over the face **and the frame** as stored, not how either came to be. A says this of the face only.
3. *The text gives the headroom's reason* as above.

A's trace row should be measured on the crate. The refusal at slope 1e-6 would come from the outward rounding of the map's sum at 600 m, and not from knowing that the frame is off.

**C: right about the shape of the fix, not about `f64`.** The coordinate is kept, no reach is asked, and stored numbers are the model for held inputs. I could sign C only if Ev declines an `Interval` replay inside an `f64` build. Two facts are against it:
- Question 3's answer is wrong, definite and silent.
- Its precedent runs the other way. The far-stated plane that Ev accepted on PR 8299 *refuses* in band. It does not build silently.

## Strongest objection to this recommendation

**The refusal is about our arithmetic, not the author's numbers, and the cases it saves are rare.** Silent wrong answers need an error past about 10ε. In the model that takes roughly a kilometre of computed path and a slope near 1e-5, or an even shallower leg onto a trace. At 1:5000 the worst error was about 1ε, which the band already makes loud. So C can fairly say that A replays every such outline at `Interval` for documents almost nobody draws. My answer is that the replay runs only for a step whose end is a quotient, and that the failure it stops is the one `[verdicts]` exists to prevent. If double-double is ever wanted, it only turns some of these refusals into builds, so A forecloses nothing.

## For the orchestrator

- **A defect on ordinary drawings, worth its own P1 row.** At `Interval`, a traverse of twenty **5 m** legs by bearing closed at 1:5000 builds at `f64` and refuses in the extrude: "the end-endpoint residual at sample 8 escalated: enclosure [0, 1.137e-9] … There is no way through: this is a kernel defect; report it". So does 25 m at 1:5000 (4.8e-9), and forty 45° turns followed by a leg at 1:2. A does not cure these, since they are inside the headroom. The wording is wrong in any design, and the extrude needs an allowance or an undecided ending.
- **Re-price the trace row.** The frame's pose is what is off, so a better-conditioned frame helps every sketch drawn far from its datum. The `ray_to` "formula loss" row should not be filed.
- **Not measured:** A's replay on the crate, its cost, fillets under it, and any corpus drawing.
- **Evidence:** `trace.txt` (the stored numbers), `ex.py`, `r2.py`, `r3.py` and `gen.py` (the union probe's source) in `/tmp/claude-0/s/270476446790/scratchpad/shallow/B`. I deleted the built copy to free disk. No repository tree was changed.
