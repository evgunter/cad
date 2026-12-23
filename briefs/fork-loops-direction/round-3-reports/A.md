ROUND 3 A: a-loops-direction

**The main news: the key test works today, so my ε check never needs to exist.** I ran it in the kernel (question 5). I move to B on the order of units, to C on check 6 for a pair in band, and to C on the shell's reader.

## 1. Two edges that meet, in band
I hold, with C: refuse, by the census's own number. The gate refuses such a pair too, so B's third question for Ev goes.

## 2. The shell's own reader
- **It is the rule the shell's reader should have had.** I withdraw "the gate finds the pair, so it is safe". `pieces.rs` reads a shell's role to sort an operation's result, before any gate has searched it. (Read in the code, not run.)
- **For the text:** state the condition on the loop now, and file a row for the shell. The shell's clause is ratified as it stands, so changing it is a question of its own.

## 3. What a ray compares
- **The pair's own distance decides, and the ray only nominates the pair.** Comparing the gap along the ray makes the verdict depend on the aim: a strip reads from 5ε at 60° and from 9.85ε at 10°. The shell's reader aims at 10° for this reason ("a face is as wide to the ray as it is", `AIM_INCIDENCE`), and the loop's should too.
- **Where one ray meets a pair that is not definitely apart and another ray reads, the one that reads decides.**
- What would move me: a pose where a pair's own distance refuses a loop that the gate passes.

## 4. Check 6 and a loop that is not read
- **In band: I agree with C, refuse as undecided.** I know of no legal finished face there, since a named pair in band is illegal at the gate. Exempting it keeps only a silence.
- **Zero: not a refusal by check 6.** Tier 3 "finds a touch but does not judge it: it hands each to the gate". A candidate legal face is a ring of two distinct edges on one line, the closed mouth of a cavity, whose touch a contact record backs. (On paper, not built.) So a Zero pair goes to the gate as a touch.
- **A cost to plan for:** with question 3 settled this way, C's 28 slabs exactly Kε thick would refuse at check 6. They are illegal by "more than K·ε apart", so their fixtures get thicker.

## 5. The first unit, and the record
**The lookup can be made now, from keys alone.** I instrumented the ring lane temporarily, ran part of `topo`'s integration tests, and restored the tree. On each planar run I dropped the null edges, the edges run both ways, and the two chords that one join minted along one segment, where both are on the run:

| Runs | Count | What is left |
|---|---|---|
| Zero, with a tie | 102 | exactly one edge, the tied partner's chord |
| Zero, no tie | 68 | exactly one edge, an earlier chord |
| Definite, with a tie | 36 | three chords, none of them the partner's |

- **In all 170 Zero runs the edge left is straight, and its two ends have the same point keys as the new chord's.** Two straight edges between the same two points are one place, so nothing is measured. In none of the 36 definite runs does this hold.
- **B's test needs one amendment.** 33 of the first 77 tied Zero runs also held sibling chords, so "exactly the partner's chord" is true only after the siblings are dropped.
- **Cost:** one walk of the run. The joiner keeps which chords one join minted together; it has that list in hand (`minted`) and drops it. No change to `ties`.
- **Limits:** a partial run. Every edge left was straight; a curved one also needs the same section curve, which I did not check. The slit runs came only from the tests selected by name. One test failed (`a_disjoint_union_with_the_m7_8_cube_grafts_its_carriers`), in its fixture's own finish; I did not look into why.

**One order of units:**
1. **Structure and the key test, in the ring lane.** `2A/P` still decides what is left. The tie or the slit gives the order of a run that passes the key test. This replaces the dispatch on a Zero and on an error's text. It should change no verdict, and it waits on nothing.
2. **The planar reader** (ray, pair, area's sign), behind `loop_winding`'s two doors. Waits on Ev.
3. **The other planar sites:** the section's one reading, `fate`, `contact`; the copies of the sum go. Then check 6's refusal in band, once its new refusals are counted.
4. **Charts:** the cylinder, and `chart_side`.
5. **`chart_region`'s orientation.** C is right that it leans on check 6, so it follows 3 and 4.
6. **`props` signs and `face_extent`,** after the embedding question or check 9 off a plane.

If Ev rules against the refusal, unit 1 stands whole.

## 6. The words
Two amendments. "In band" leaves out a Zero, so it becomes "not definitely apart". The record is found by what the operation holds, not only by what it wrote down.

> **Which way a loop turns is read as a shell's role is** ([coincidence.booleans]), and only where no movement within ε reverses it: off a ray in its surface aimed at one of its edges, and off the certified sign of its area where no ray reads and every two of its edges are definitely apart ([topology.census]). What the loop runs back along is left out first: an edge run both ways, or two edges that the operation holds as one place. A loop with nothing left encloses nothing, and its order is the record's. Where nothing reads, the operation refuses, naming the two edges.

**For Ev: the one question, as you word it.** Nothing else is Ev's. Check 6's refusal follows from PR 9726, and `face_extent` is worth a line in the body as a consequence. The shell's reader, if its row bears out, is a later question.
