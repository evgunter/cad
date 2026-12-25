# PR 11174 at `95e154aa3`, against `e3f2b080819`

**NOT CONFIRMED.** The steep rule is right as far as it goes (item 1), and the dives and rests hold (item 3). But your doubt in item 2 is borne out.

**MAJOR: the carry still refuses unions that `e3f2b080819` builds, where the edge that only touches stands at a sine under 0.2.** It is the regression of PR 10816 again, at a leaning wall in place of an upright one.

## 2. What the rule leaves over

**Through whole operations.** I took the scene that failed (stepped plate, `m`, `t`, diamond) and sheared it, so that the riser leans at a chosen sine. A shear changes no topology and no volume, so the volume owed is known apart from the kernel. Every order of the four-member scenes, every eighth order of the five-member one; both ways of leaning; six scenes of four members and one of five.

| ε | sines | operations | right on both | lost | gained | wrong |
|---|---|---|---|---|---|---|
| 1e-9 | 0.02 to 0.5, and upright | 2,703 | 2,561 | 6 | 0 | 0 |
| 1e-6 | 0.1, 0.15, 0.19 | 954 | 900 | 6 | 0 | 0 |
| 1.37e-12 | 0.1, 0.15, 0.19 | 954 | 900 | 6 | 0 | 0 |
| 1e-9, last member cut away | 0.1, 0.15, 0.19 | 954 | 828 | 6 | 0 | 0 |

- **All the lost are the same refusal:** `CarryRefused { Carried(A), Unread { [Edge, Face] } }`, at step 2 or 3.
- **At each of 0.15 and 0.19:** the "near" scene in 2 of its 24 orders (`[1,3,2,0]` and `[3,1,2,0]`, the plate last), and the "joined twice" scene in 1 of the 15 orders I ran. All with the riser leaning one way.
- **None is lost** at 0.02, 0.05, 0.1, 0.21, 0.25, 0.5 or upright.
- **The likely reason:** the foot is on the plane, so the edge is within the zero for ε over its sine. From about 0.1 to 1 that is a length in band. The steep rule answers above 0.2, which leaves 0.1 to 0.2. That part is by inspection.

**Row:** `a_record_carried_past_a_leaning_riser_refuses_no_union` in `planar_lane_rows.rs`, branch `splice/review2-11174-carry-rows` (`495cf66e3`). Red at your head and green at `e3f2b080819`, at the three ε.

**By single touches, counted by sine.** An edge with its foot on or beside a side, a corner, a thin wall or a notch, up or down, 15ε to 0.2 m long. How many `e3f2b080819` calls stale and the head leaves unread, at ε 1e-9, of about 1,500 at each sine:

| sine | 0.01 | 0.03 | 0.06 | 0.1 | 0.14 | 0.18 | 0.195 | 0.205 | 0.22 | 0.26 | 0.32 | 0.4 | 0.7 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| unread now | 274 | 407 | 632 | 876 | 963 | 1,053 | 1,072 | 619 | 647 | 444 | 295 | 207 | 79 |

- Above 0.2 what is left are short edges, since the rule needs a length of about 10ε over (sine − 0.2). The longest still unread were 166ε at 0.26, 83ε at 0.32, 50ε at 0.4 and 20ε at 0.7. An upright edge needs 12.5ε.
- 1e-6 gives nearly the same counts. At 1.37e-12 about 7,200 poses built in my fixture, few of them short: nearly all below 0.2 are unread, and none above.
- These are readings, and not operations. The table above says how often they reach one.

**A suggestion only:** any threshold on the slope leaves a window, because the gate and the carry want different things from "unread". The gate should refuse on it. The carry asks "is the touch here?" of pairs that nobody recorded, and for those a run too short to be told from a point could count as "not here".

I should have raised this last time. My dive fuzz counted such refusals, and I set them aside under "a refusal in band where main says stale is no finding", without asking who else reads that answer.

## 1. The steep rule: held
- It needs the rise less a fifth of the length to be decided, so the edge's sine is over 0.2 and it is within the zero for less than 10ε. No true record that the band can tell from a point is like that.
- In 55,175 touches over the three ε, none with more than 10.5ε of run in the face was wrongly called stale. Eleven draws came up under that test at 1e-9 (the same at 1e-6, three of them at 1.37e-12), and I looked at each: all have sines under 0.2, where the rule does not speak, and `e3f2b080819` says stale to them too. Ten only graze a side, within 1.6ε, and one ends beneath the face.
- Close to 0.2, at 0.195 nothing was answered by the rule that I could see, and at 0.205 edges of up to 450ε are still read as before.

## 3. The earlier results: held at the three ε
- **Dives and rests** (`rv7_dive`, 12,000, 12,000 and 6,570 poses): no dive held, no record held whose run misses the face, no true rest called stale.
- **The 18, and the older dives and pierces:** none confirmed. The true records are held as before, but for the same two in band.
- **Thin plate:** 0 lost, and 12, 12 and 20 gained, as before.
- Your three rows on dives, and the new steep one, are green.

## What I ran
Builds of your head and of `e3f2b080819` with my probe files added, one at a time. One build was killed for memory and rerun. No full suites, no `editor-core` or `sweep`, no `clippy`; I did not run the two slow rows themselves.

Started 18:25 UTC, ended 19:21 UTC, 2026-12-25. Tokens, from my own transcript up to just before this message: 27,119 output, 524,238 cache writes, 9,640,277 cache reads, 34 uncached input. Nothing was posted on GitHub but the branch.
