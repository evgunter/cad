# Round 3, designer B

**I would sign one final state: an outline is computed from its inputs in double-double and rounded once, with no shallow refusal and no reach, for traces either. The enclosure at the headroom is a coherent stage before it.** (likely) This is my round-1 answer without its part 3. I left it in round 2 because I thought held numbers needed a second instrument. Question 2 shows that no instrument at `f64` serves there.

## 1. Which drawings differ

**The tables agree.** They differ in how far the path stands from the origin. Each computed corner adds its coordinate's last place to the enclosure, so its width is about *corners × last place at the farthest coordinate ÷ slope*. At 600 m, 8 corners at 1:10000 give 9.1ε, which is A's figure exactly.

**Most of A's refusals are a fault in how the path is held.** README W1 already calls width in proportion to the distance from the origin a defect "at every scalar". The cure is to carry the path as its displacement from the last written point. My model (true error and enclosure as median / worst of 60, headings summed; it gives A's 9.1ε):

| Drawing | Carried from | True error | Enclosed | Refused at 9ε |
|---|---|---|---|---|
| canal, 8 reaches by length, 1:10000 at 600 m | the origin | 0.67 / 2.1ε | 9.1 / 9.1ε | 60 of 60 |
| | the last written point | 6e-5 / 3e-4 ε | 0.003 / 0.003ε | **0** |
| 20 deflections of 5 m, 1:5000, start y = 500 | the origin | 0.3 / 1.7ε | 10 / 13ε | 34 |
| | the last written point | 0.02 / 0.2ε | 1 / 2.5ε | **0** |
| 20 deflections of 50 m, 1:5000 | either | 0.35 / 2ε | 10 / 24ε | 33 |
| 20 bearings of 100 m, 1:5000 / 1:10000 | either | 0.96 / 1.9ε worst | 13 / 25ε worst | 34 / 59 |

This makes the `f64` answer better too, so it is worth having whichever answer wins.

**The refused class, in plain words, after both cures:** *a survey of about twenty legs, each given by length and by bearing or turn, that wanders 500 m or more to the side with no height written on the way, and then closes on a height at 1:5000 or flatter.* A 100 m site at 1:5000 is never refused, and nor is a canal at any elevation. Those that are refused are right to within about 4ε.

## 2. Held numbers: neither instrument sees it

- **At the probe itself both refuse at slope 1e-6, by luck.** The wall also stands at 600, so the reach's length and the enclosure's outward rounding are both the size of the error.
- **Move the wall to y = 1 and keep the frame's 1.14e-13 m.** The end is still 114ε off. The reach reads 0.39 of `R` and builds. The enclosure over the stored frame is about 0.4ε wide and builds. (Arithmetic, not run.)
- **By the rule that we all agreed, "as stored is the model", the built leg is right:** it stands 2.4e-5ε from the stored numbers' own corner. So a refusal there is false of the model, and catches the history only sometimes.
- **So nothing is asked of held numbers at `f64`.** The trace step has to be accurate from what is stored, which it is. Only an `Interval` run of the whole document sees the history. The limit is stated beside the rule with a row, and the frame's construction gets its own: exact quarter turns, as A says, should make this probe exact.

## What I would sign

> **An outline stands where its program puts it.** It is a cache of the program (DESIGN `[intent.stored]`), so each corner is the one that the program's numbers give: a written number as written, and a number that a face or a frame holds as it is stored. A coordinate that a step writes is the corner's own. A path is carried as its displacement from the last written point, and its heading as one summed angle. What a shallow meeting would still magnify is computed with digits to spare, and rounded once into what is stored. How a held number came to be is not asked here: an `Interval` run of the document accounts for it.

**The stages, each coherent alone:**
1. **Hold what was written:** the kept coordinate, the summed heading, the path from the last written point. It refuses nothing new, and nobody needs to be asked.
2. **Until double-double exists,** a meeting whose place comes from computed corners is asked its enclosure at the headroom, and refuses past it: "write a height or a point on the way". It stops the two-solid union for written chains.
3. **Double-double replaces that question,** and only admits more. Fillets near a half turn follow it.

If stage 3 is decided now, stage 2 need not be built. In its place a *Not yet* row would carry the two-solid union.

## What would still split us

- **From A:** the reach for held numbers. I ask A to drop it, because a wall at y = 1 defeats it. A's worry about provenance then goes as well, since a held number enters as any other input does. A may prefer the *Not yet* row to stage 2, and I would sign either.
- **From C:** whether a trace asks its enclosure in stage 2. I say no. C's reason was that the frame's numbers "at 600 m" fix the gap no finer than that last place. The stored frame's origin is −1.137e-13, which is far finer.
- **Strongest objection to the final state:** it needs sine, cosine and arctangent in a second arithmetic, for a class that is thin at ε = 1e-9. It is wider at a fine ε: near the least ε the headroom is about 700 times smaller, so ordinary 1:200 surveys would reach stage 2's refusal.

## Questions for Ev

1. **When the written numbers fix a corner exactly and `f64` cannot place it, does the kernel carry more digits for outlines, or refuse and ask for a height on the way?** I recommend more digits. The class refused otherwise is the one in section 1.
2. **Is a face or frame that a drawing reads taken as stored, with the rounding in how it was built seen only by an `Interval` run?** I recommend yes. The cost is that a leg fading into a nearly parallel face at slope 1e-6 can end about 100ε from where the whole document's numbers put it, and nothing says so at `f64`.
3. **Only if the answer to 1 is "refuse", or "digits later":** may an `f64` build ask an `Interval` enclosure whether to refuse? I recommend yes.

**Confidence:** section 1's cause and cure likely (model, not the crate); section 2 sure as arithmetic; the size of the double-double work unsure. Script: `/tmp/claude-0/s/270476446790/scratchpad/shallow/B/r4.py`. No repository tree was changed.
