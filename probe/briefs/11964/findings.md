# PR 11964, single FULL review: decisions, then the report

Decided 2026-12-28 by the orchestrator. The review counts: 0 MAJOR, 5 MINOR, 5 NOTE. No second review; I read the fix pass. No answer of the kernel changes in it, unless N1 comes out as said there.

- **M1: TAKEN** as the author proposes: the sentence, and the P2 row takes both sides in title, cure and Done, with the pose. The cure itself goes to the next unit on this ground (the moved corner on a round wall over a box), which rewrites this door: on a wall that a line crosses once each way, the old edge's length says nothing about where the corner may be, so the stretch has to come from what does.
- **M2: TAKEN.** The first line of the body and the doc say *straight edges*. The new row is **P1**, M: a rim is an everyday edge, and the poses cut afresh. It names the least document of each (a rim, an ellipse), the refusal's words, and that main refuses them too.
- **M3: TAKEN.** The body names three bodies that newly build and rows that hold them; that row's doc says what it guards.
- **M4: TAKEN**, all four, each shown red.
- **M5: TAKEN**, with the counts by kind for the cylinder.
- **N1: TAKEN IN PART.** A row with a circle and one with an ellipse on a plane (M4). The stretch goes to a whole turn each way only if a crossing cannot then be met twice, at `t` and a turn away, and be taken for two of one sense: shown by the reading's own rule, not by a draw. Otherwise it stays: undecided within 1e-8 of the antipode is a loud refusal, and one line in the row of M1.
- **N2**: a sentence in the body. **N3**: if the branch cannot open at a point, the comment says at which scalar it does. **N4**: nothing to do, a pose in the band. **N5**: a line in the row of M1.
- **Style**: the doc of `own_crossing` shortened; `once` asked in one place, and the two readings (a wall crossed once each way, and any other) as two functions if that comes out shorter; the box row at the shipped lever; the search and the witness of that row parted (discipline §8); skipped poses counted by a floor of their own or drawn inside the reach.

---

# Review of PR 11964 at 0e53a6c167c51e78bf1d040df4d2ff16655d0679

**Verdict: APPROVE-WITH-FIXES.** No wrong body, and no body that main builds and this head refuses. No MAJOR. The fixes are one false sentence with a false refusal behind it, a gap the PR does not disclose, and some rows and claims that do not say what they seem to.

**How it was compared.** One binary holds both this head's `kept_root` and main's, switched at run time. "Main" below means main's `kept_root` inside this head's tree, not a separate build of main.

## MINOR

**M1. A corner AHEAD of the edge is falsely refused too, and the doc says it cannot be.** DEMONSTRATED, sure.
- `own_crossing`'s doc says: "Ahead, a corner past that reach has run off the edge's other end." That is false when the other end also moves out.
- The pose:
  - The block is `[-1,0]² × [-0.6, 0.0446]`, united with a rod of radius 0.5277 that sticks out 5.13e-5 across one edge. Every face moves out by 0.01063. (`bodies2`, seed 15, #556.)
  - The old edge runs from -0.01266 to 0.01266 on its own line, and `far` is 0.02532.
  - The corner's own crossing goes to 0.01322, past the old end. By my arithmetic the end itself moves to about 0.0233, so the edge gets shorter and the corner is on it.
- Head and main both answer `NoRoot`. With `far` eight times longer, the body builds at the fresh cut's volume (5.769719) and validates.
- It is rare: 1 of the 14 `NoRoot` cylinder refusals on straight edges that I replayed. The other 13 still refuse with the longer reach.
- `an-offset-corner-behind-by-more-than-its-edges-length-has-no-root` names only "behind" in its title, its cure ("the reach back") and its Done line. The body's "the edge grows by more than its own length" does not cover this case either.

**M2. A circle or ellipse edge on a round wall still refuses whenever the corner passes the middle. The PR does not say so, and I found no tracker row.** DEMONSTRATED, sure for a cylinder and likely for a torus.
- Bases drawn: a rod's rim, and a rod cut aslant (an ellipse edge). Every one of these poses that reached the search refused, on head and main alike, though most cut afresh.
- In the four runs where I tallied the words, all of them (22 rim and 19 on the cylinder, 8 and 6 on the torus) gave `Unsupported`: "the corner's own crossing of the moved surface is found by a search, which this door does not place a corner by".
- The body and the `own_crossing` doc give "elsewhere" as a cone or a torus. `crosses_once_each_way` also says no to a conic on a cylinder, an elliptic cylinder, a sphere or a spheroid.
- The body's first line ("no longer refuses a body because one of its corners slid past the middle of a shallow groove") therefore holds for straight edges only.

**M3. One of the four sweep rows passes without the change.** DEMONSTRATED, sure.
- `a_groove_over_the_blocks_corner_runs_on_as_the_side_moves_out` is green with main's `kept_root`, at all three ε.
- The body offers it as one of the 3 bodies that newly build ("one is a row"). It does guard something (accepting whatever the Newton finds turns it red), but not this change.

**M4. Four mutants survive every row, at ε 1e-9, 1e-6 and 1.37e-12.** DEMONSTRATED, sure.

| Mutant | What no row holds |
|---|---|
| `back` takes the first crossing behind, not the last | the torus arm looking backwards |
| a Zero sine at another crossing is not a graze | the `Graze` return in `own_crossing` |
| the crossing taken is not read again by `from(t)` | the second reading |
| a conic is read over a whole turn each way, not half | see N1; no row has a circle or an ellipse at all |

These were caught at every ε: accepting any Newton root, halving `far`, `far` × 8, flipping the side, `once` always true, `once` always false.

**M5. "Every line gets main's answer" (body, "A corner alone") does not hold for a cylinder.** DEMONSTRATED that answers differ, sure; what the author meant, unsure.
- Of 25,000 drawn lines on a cylinder, about 3,700 changed answer: 1,973 `NoRoot` → own corner, 681 wrong root → own corner, 457 undecided → own corner, 409 wrong root → `NoRoot`, plus smaller groups.
- Nearly all are improvements. The sentence needs its scope: perhaps the torus only.

## NOTE

**N1. Half a turn each way puts the stretch's two ends on one point.** DEMONSTRATED, sure; that a real offset gets there, unlikely.
- Claim 2's fear (two of one sense) never happened.
- But when the corner's own crossing is within about 1e-8 of the seed's antipode, the head is left undecided (`EndRunRead`, `EndChord`) where main answers rightly: 14,118 of my targeted poses.
- Reading a whole turn each way leaves 4 of those.

**N2. Where the moved groove's depth is itself in the band, main answers and this head refuses.** DEMONSTRATED on `kept_root` alone, sure.
- About 180 of the 150,000 line poses. Main's root there was the OTHER crossing, within 100 ε of the wall, so refusing is the better answer.
- None appeared on a body, including 3 runs at 4 to 400 ε deep.

**N3. The new escalation at the root found cannot fire at `f64`.** BY-INSPECTION, likely.
- `analytic_root` has already asked the same sine at the same reach and returns `Graze` unless it is definite. The brief's claim 4 is aimed at a branch that does not open there.

**N4. A shell at ε 1e-6 builds and then fails `validate_pseudomanifold`** with `CensusEscalated`, margin 9.72e-6 against a band of 1e-5. DEMONSTRATED, sure.
- The moved corners look right, the fresh cut refuses as well, and main refuses the shell. It is a pose in the band, not a wrong body.

**N5. A graze at the crossing that is NOT the corner's refuses the corner on a once-each-way wall**, because every crossing must read definite. BY-INSPECTION, likely. Not seen on a body.

## The claims

1. **No wrong body: not falsified.**
   - Among cylinder tools on a block, about 110 bodies that main refuses now build at the fresh volume, and about 99 build right on both. Six cone poses and one torus pose that reached the search also build right on both.
   - Two others differ from the fresh cut. Both are the case that the body discloses: the groove holds the block's end corner and its wall runs on. I checked the vertices of one, and the vertex, edge and face counts of the other.
   - **Not covered on bodies:** the boolean cut none of my elliptic cylinder or spheroid tools, nor any tool on an elliptic rod. Spheres never reached the search. Cones and tori gave few that did.
2. **`crosses_once_each_way`: held.** No false yes in 200,000 poses, with walls flattened to 1:1000. See N1 for the ends.
3. **Vanish and come back: cannot happen on a once-each-way wall when every move is linear.** By argument, likely: the moves at which the line meets a convex wall form one interval. I did not check `replace_face` with a freely chosen surface.
4. **Refuses now, built before: none on a body.** N2 on the function alone.
5. **Off the record in the band at a point: the reason holds.** By inspection, likely. A box decided one way holds only members decided that way, and an undecided box refuses. `Sym` and `Dual` take their base scalar's side. I ran no box hunt beyond the PR's own rows.
6. **Refusals over sense:** "do not alternate" never appeared on a body or in the 200,000 poses.
7. **The stretch:** no false answer found, and one more kind of false refusal (M1).
8. **Mutants:** M4.

## Style

Exercised: Q1, Q2, Q3, Q5, Q6, Q7. Not exercised: Q4, Q8.

- **(matters most) Q2/Q5, `own_crossing` doc, `offset_derive.rs`.** It is longer than the code and argues why `far` is safe, and the argument is wrong ahead (M1). Its "Elsewhere" paragraph also leaves out conic edges (M2). *sure*
- **(matters most) Q6.** The conic-edge refusal is neither disclosed nor scheduled. *sure*
- **Q3, `the_crossing_kept_over_a_box_is_every_members`.** It writes its own `sense` with `Margin::of(sine)`, not the shipped reading levered at the edge's reach, so the box is never held at the shipped margin. *sure*
- **Q3, the same row.** A fixed seed with a floor of 20 mixes a search with a witness, which `implementer-discipline.md` §8 asks not to do, and the file does not say why the seed is fixed. *likely*
- **Q3, `a_shallow_corner_keeps_its_own_crossing`.** Poses past `0.9 * long` are skipped by a bare `continue`, with no count of what ran. *likely*
- **Q7, `own_crossing`.** `once` is asked for the period, the stretch, the choice of crossings and again in `only_one_of`, with a `mut back` set inside one branch. It reads as two functions in one. *likely*
- **Q1.** I found no second place in `topo` or `sweep` that finds a moved corner by its sense: `sine_between`'s only caller outside the file is `replace_face.rs`. My search was by name and phrase and would miss a copy worded otherwise. *unsure*

## What ran, and what was only read

- **Ran**, from a crate outside the workspace at opt level 1:
  - `corners`: 200,000 poses at ε 1e-9.
  - `half`: the antipode poses.
  - `bodies`: about 20 runs of up to 9 minutes, most at 1e-9, with cylinders also at 1e-6 and 1.37e-12. One 1.37e-12 run was cut off before its table.
  - `rows`: the PR's `own_crossing_rows`, `a_corner_keeps_the_crossing_of_its_sense` and the four sweep rows, copied into that crate. All 11 pass at the three ε. I did not run them in their own test binaries.
- **Only read:** the tracker rows, the audit table, the nextest lines, the callers. I did not run clippy, the script gates, `editor-core`, `step-import` or any whole suite, and did not repeat the author's torus numbers. The PR had no comments, so the hosted slow run's answer was not posted when I looked.
- **Departures from the brief:**
  - `/home/user/rv-11964` is a separate blobless clone, not a worktree: the shared checkout is shallow, and a fetch there timed out.
  - Nothing is committed. The probes and the kernel switch are untracked in `/home/user/rv-11964/probe-11964/` (`kernel-switch.patch`, `src/bin/{corners,half,bodies,bodies2}.rs`, `tests/rows.rs`), and `offset_derive.rs` in that clone still carries the patch.
  - The target directory is `/home/user/rv-11964-target`. Nothing was pushed or posted.
