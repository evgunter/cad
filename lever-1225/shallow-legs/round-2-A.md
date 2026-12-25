# A, round 2

**I withdraw my part 2 (refuse where the enclosure passes the headroom) and recommend B: compute what the written numbers fix in double-double, and ask the reach only of what a held face fixes.** My own rule refuses good drawings that people make. C's silence gives a wrong body, which I reproduced on the kernel.

I built PR 11210's first head in a scratch copy, with prints added. For questions 2 and 3 I also switched its `Shallow` arm off. ε = 1e-9, K = 10. "True" is against 60-digit arithmetic on the same `f64` inputs.

## 1. The flat side at y = 600: neither account was quite right (sure)

At slope 1e-6 `ray_to` is handed:
- **pen**: y = 599.999999, as typed;
- **face**: origin y = 600.0, normal (0, −1, 0), exact;
- **the drawing's frame**: *not* the identity. Its stored origin is y = −1.1368683772161603e-13, and its axes are tilted by 6.1e-17, which is what `cos(π/2)` rounds to.

| | Leg's length |
|---|---|
| exact corner of the stored numbers | 1.00000011110134809 |
| built | 1.00000011110137170, **2.4e-5ε** from it |
| exact corner with the frame at identity | 0.99999999747574, about 114ε away |

- C's "formula loss" is refuted: `ray_to` loses nothing, so re-posing it cures nothing.
- A and B were right that it is one last place at 600, but it sits in the **held frame**, not in the pen or the face.
- So it is held rounding, B's part 3. This frame comes from a test helper that places it off a face, and I did not trace the line that rounds. Exact quarter turns should make this row exact, but would not remove the class.

## 2. The enclosure is too wide (sure)

These are the crate's own `Interval` widths, on 40 random drawings per row, legs to the millimetre and bearings to 1e-4°. The last leg runs 60 m to a height written to the millimetre.

| Drawing | True error, median / max | Enclosed, median / max | Refused at 9ε |
|---|---|---|---|
| 20 legs by bearing, 1:200 | 0.004 / 0.009ε | 0.11 / 0.23ε | 0 |
| the same, 1:5000 | 0.04 / 0.22ε | 2.7 / 5.1ε | 0 (all 40 at ε) |
| the same, 1:10000 | 0.09 / 0.67ε | 5.5 / 9.7ε | 1 |
| 20 legs by **deflection angle**, 1:200 | 0.012 / 0.066ε | 14.5 / 24.5ε | **35** |
| the same, 1:1000 | 0.09 / 0.21ε | 71 / 133ε | **40** |
| the same, 1:5000 at y = 500 | 0.49 / 1.7ε | 356 / 798ε | **40** |
| the same with the angles summed first | 0.27 / 1.3ε | 11 / 15ε | **25** |
| canal, 8 reaches by length, 1:5000 at 600 m | 0.43 / 1.0ε | 4.6ε | 0 |
| the same, 1:10000 | 0.50 / 2.6ε | 9.1ε | **40** |

A deflection traverse is an ordinary survey, so my rule fails PR 8299's test. Most of the width is `UnitVec2::turned_by`, as B said. Summing the angles is worth doing for `Interval`, but it does not save the rule.

The table also counts against C. The true errors are fixed lengths, up to 2.6e-9 m. At a run of ε = 1e-11 that canal is up to 260ε off, and at the least ε (1.37e-12) even the 1:200 traverse can be 6ε off. "Not drawn naturally" holds only at a coarse ε.

## 3. What goes wrong later: a union returns two solids, silently (sure)

**The document.** A part goes 900 m up and comes back *by lengths*, runs 142 m at slope 1e-6 to a written height, then drops a wall. A block is typed against that wall at the corner's true x. Both are extruded and unioned. I ran it at eight heights:

| | Union |
|---|---|
| corner reached by the leg, 7 of 8 heights | **2 solids**, 14 faces, no refusal; the gap is 56ε to 161ε |
| the eighth height (the error overlaps by 16ε) | 1 solid |
| corner typed as a point, all 8 | 1 solid, 13 faces |

- **First wrong definite answer:** the union's coincidence decision between the block's face and the wall, which reads definitely apart.
- **What the author sees:** a union that succeeds with two bodies, 60 to 160 nm apart. The change of a digit in the 900 m gives one body or two.
- I expect no lint either, since no coincidence was decided. I did not run it.
- **At a milder angle** (slope 1e-5, 2.3ε off) the union refuses: "whether a vertex of one solid lies on a face of the other is undecided: margin 2.34e-9". That is loud, but it names the union and not the leg.

C's PR 8299 precedent does not cover this. There the far-off origin was itself what the author *stated*. Here the author stated numbers that fix the corner exactly, and the kernel's arithmetic moved it.

## What moved me, and what did not

- **Moved:** the deflection rows (B's objection, now on the crate); the errors at a fine ε; and that where written numbers fix a corner, a refusal is not honest. "Not shown" was my instrument's failure and not the drawing's.
- **Not moved:** the promise. A corner is the one that the written numbers give, and section 3 shows why it has to be. B and I agree on the principle, and B is right about the means.
- **My argument against double-double** was that traced faces stay `f64` and that `Interval` stays wide. The first is answered by B's split. The second is a real cost, but in the permitted direction: `Interval` may be undecided where `f64` builds.
- **C is right** that the reach is a rounding allowance, and that no length at `f64` tells a pen's history. That is why it must not be asked of written numbers.

## Recommendation now (likely)

1. Part 1, as agreed.
2. **Written numbers:** the profile's nominal pass, and the expressions it reads, run in double-double and round once into what is stored. There is no shallow refusal.
3. **Held numbers** (a trace, its frame, a value read from a body): the reach is asked at the farthest stored length over the crossing's sine, until a written coordinate resets that axis. This is a class for Ev. The angle is between the leg and *the face*, so a 1:5000 bed run onto a headwall is steep and builds. What refuses is a leg fading into a nearly parallel face: under about 2.4e-4 at 600 m.
4. **At `Interval`** the step makes no width test, which is where I differ from C: over a parameter box the width is the family's. The headings of a chain of turns are summed before one sine and cosine.

## Strongest objection

It adds a second arithmetic, with sine, cosine and arctangent still to be written, for one feature. At ε = 1e-9, after part 1, I found no natural drawing past the headroom: the worst is 2.6ε, which refuses loudly at a union. If Ev expects nobody to run below about 1e-10, the need is thin. Part 3 also needs a path to remember that a held number entered it, which is the one kind of provenance B's design cannot avoid.

## Whom I could sign with

- **B: yes**, on three conditions:
  1. the held lever includes the drawing's *frame*, not only the wall, the pen and the leg (question 1 is exactly that case);
  2. a number read back from a body counts as held, like a trace;
  3. the text says that `Interval` may stay undecided where `f64` builds, and `turned_by` gets its row.
- **C: only as an interim**, if double-double is judged too large to build now. The condition is that the README states the promise with a *Not yet* row carrying the two-solid union, and not that the stored numbers are the model. I prefer that interim to my own round-1 rule, and to B's fallback of the reach on written numbers, which refuses the same surveys.

**Confidence:** questions 1 to 3 sure; B over C likely; the size of the double-double work unsure (not examined).

**For the orchestrator.** My patched copy is `/tmp/claude-0/s/270476446790/scratchpad/shallow/A/tree` (`crates/editor-core/tests/probe_a.rs`, tests `cases`, `neighbour` and `gapped`). The cases come from `/tmp/claude-0/s/270476446790/scratchpad/shallow/A/gen.py`, and question 1's exact check is `/tmp/claude-0/s/270476446790/scratchpad/shallow/A/q1.py`. I deleted the build output, and no repository tree was changed. One finding off the question: the same union with the block flush to the part's caps refuses as "touches or crosses a *curved* face", though every face is planar. It does so with a typed corner too, and I did not look into it.
