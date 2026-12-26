# Review of PR 11685 at 97a81613050, against its merged main e3c2872b30

**Verdict: APPROVE-WITH-FIXES.** No wrong answer and no lost answer comes from the change. Fix MINOR 1 before merge: the design page still states the old rule, twice. No MAJOR.

Probes and mutants are on `review/edges-end-on-the-rim` (ff7e0139709), in `probes/review-edges-end-on-the-rim/`.

| corpus, same poses on both builds | operations | ok on main | ok here | lost | newly wrong |
|---|---|---|---|---|---|
| cuts 0.1 to 20 ε off the wall, ε 1e-9 | 686 | 352 | 440 | 0 | 0 |
| the same at ε 1e-6 | 434 | 191 | 237 | 0 | 0 |
| planes that meet the rim at a small angle, or just miss it | 2,994 | 2,298 | 2,364 | 0 | 0 |
| PR 11116's probe, new seeds (`short`, `wall`) | 2,262 | 688 | 712 | 0 | 0 |
| **ends off the rim, on the other's wall within ε, rim glued** (`step`) | 1,266 | 185 | 185 | 0 | 0 |
| elbows: a mitre edge with two faces, each with its own rim | 2,400 | 0 | 0 | 0 | 0 |

- The first three rows draw radii 0.3, 1 and 7, and poses tilted and moved. They use cylinder, cone, sphere, barrel and waist under ball, shoulder and bell, with drills for spline edges.
- They include the finished union cut again (the second operation): 668 right on both builds, 86 refused on both, none wrong.
- "ok" means the closed-form volume, tier 3 and tier 3′.
- Seven operations fail a check, all on main too. Six are tier 3′ in band (NOTE 1). One is my own volume meter stopping at its floor.

## MINOR

**1. `crates/topo/README.md` still states the rule that this PR replaces.** BY-INSPECTION, sure. The PR does not touch the file. In "At a junction whose two surfaces turn about one axis":
- "*Not yet*: an edge's end is still read by its side of the other surface, so a cut a little off the circle refuses" is now false, and it links the row that this PR closes.
- "It says so where the side of the other surface that the face is on is read. [...] and then the face says nothing" is now false: a face with no side answers.
- "Either of the edge's two faces may say so, and one is enough" needs the new rule beside it: both are asked, and an end on either's rim is on the rim.

**2. The body says ends off the rim within ε of the other wall never have a glued rim, "because the walls overlap there". That is not general.** DEMONSTRATED, sure.
- Take a rod with a raised sector `√(2kε)` past the rim and a ball over it. The rim is glued on the low part, and the reader is asked about ends that stand within ε of the other's wall and off the rim. In one logged run of 45 s, 324 such ends reached it.
- They do no harm. Main and head give the same answer, the same number of readings left open, and (744 operations) the same faces, edges, vertices and number of contact rows. The contact rows themselves were not compared.
- The conclusion stands and its reason does not. No row holds this case; `elbow_box step 110` and `step 1015` build, and either would make one.

**3. The count of "1,338 edges both of whose faces have a rim [...] none that differ" is weak evidence.** DEMONSTRATED on my draws, likely for the author's.
- `covering_parents` yields both half-edges' faces. A seam has one face on both sides, so it is asked twice and cannot differ. In my rod draws (`near_rim`, `one_circle wall`, `step`) every edge with two rims was that: 78 of 78.
- Elbows do give two different faces: 738 such reads in one run, and I saw none differ and none open beside a decided one. But no elbow builds, on main or here, so no finished body tests it.
- The same count is in the `work/attempts/two-ladders-...` row.

## NOTE

1. **A union that fails its own tier 3′, on main too.** `elbow_box step 129`, `1085`, `1221`: a raised sector 14 ε off the ball, whose radius is 0.5 or 0.9 ε larger. The volume is right, and the census leaves `ContainRead::Vertex` in band (6.75e-9 in 1085). Not this PR's. I did not look for a row. DEMONSTRATED, sure.
2. **Boxes do certify near a rim now.** A rod only `√ε` tall (its far end 0.5 ε off the ball) under a ball, its length in a box of 0.2 ε: 4 poses certify here and not on main. The body's limit speaks of a cut, so it may stand, but it reads as wider. DEMONSTRATED, sure.
3. **One box certifies over members with another record**, on main too: a full ball lifted 0.4 ε, moved aside by −0.1 to 0.1 ε. The first differences are `ChartSingularityRead::InSpan`/`OnBoundary`, and the shape is the same. Not this PR's reader. DEMONSTRATED, sure.

## The claims

1. **Holds.** At 0.1, 0.5, 0.9, 1.5, 3, 9 and 20 ε nothing is wrong, and the second operation works. The gain is mostly at 1.5 to 9 ε. On the overlapping side see MINOR 2.
2. **Holds, by reading.** The shared rim holds the two circles together within ε all round, and the pose is read over a ball that contains the rim, so the tilt is at most about ε/R. A second crossing can then only be beside the rim, within the band. Not driven with long edges beyond my draws.
3. **No counterexample.** Elbow lunes shifted by up to 0.9 ε, and other radii, gave the same answers as main. I did not find a body with an end on one face's rim and `√ε` off the other's. When both answer, both runs are on the record.
4. **The refusal is the frontier's (`CurvedPierceUnsupported`), but I think no legal input reaches it** (likely). Over 657 ends on a rim, the farthest off the wall was 0.9 ε, against the 10 ε that a decided side needs. The parents' order matters nowhere: `on_the_rim` is a union, and two sides that both read have to agree.
5. **No bad box from this reader.** 600 box rows, each beside six members: 28 certify (24 on main). The only one with a differing member is NOTE 3. Ends in band do occur in whole operations: 123 open rims in the elbow unions, 570 in the box run. Each falls to the crossing reading, as on main. An open rim beside a decided one: never. Boxes much wider than 0.2 ε could not be drawn at plain `Interval`.
6. **Holds**, table above, both orders.
7. **Right row, and true as far as I read.** The row lists `off_the_rim` and describes this shape. Nothing run.
8. **Mutants**, on the 22 `junction_end_rows`:

| mutant | rows | whole operations |
|---|---|---|
| the wrong end | red (3) | red, 27 lost of 157 |
| in band made a pass | red (1) | green, boxes too |
| the last face alone | red (2) | green |
| side taken from the first parent | **green** | green, boxes too |
| **no side ever kept** | **green** | green, boxes too |

## Style (Q1, Q2, Q3, Q5, Q6, Q7 exercised; Q4 is MINOR 1; Q8 in part)

The first two matter most.

- **Q7/Q3, sure: `side` in `off_the_rim` (`reduce.rs:3266`) looks dead.** It is gathered by a side effect in the climb's closure, only so that `side.admits` can pass an end that is on the rim and decided off the wall. Never keeping it turns no row red and changes no draw (claim 4 says why). The opposite-sides fault uses the rungs' answers and not `side`. The doc says "no end needs it", and the code still carries it.
- **Q1, sure: `off_the_rim` and `leaves_a_rim` (`sectors.rs:4186`) are one question with two readers.** Both climb an edge's two faces over `span_on_locus` against the glued rim. They differ in which ends count, and in whether a face with no side answers. Each doc explains at length why the other's rule is not its own, and both derive the `√ε` parting.
- **Q6, sure: "No edge drawn so far leaves a rim open beside one that decides" (`reduce.rs:3239`)** is a measurement in a code comment, with nothing that takes it again. It is also history more than invariant.
- **Q2, sure: the doc comment of `off_the_rim` is about 45 lines over about 65 of code**, and says "both are asked" and "one off it is off the carrier" more than once.
- **Q7, likely: a seam asks the same rim twice**, since `covering_parents` does not drop a repeated face. Harmless, but it doubles the reading and misled the count in MINOR 3.
- **Q7, unsure: `covered_ends` takes `Option<End>`**, where `None` means "known to be off". Its other caller always passes `Some`, so the meaning lives in the doc.
- **Q3, unsure: `either_face_answers` changes its pose list by `known.is_none()`**, so one harness is two tests, and the box lane silently drops three poses.
- **Q5, sure, small:** doc lines left unwrapped at `mod.rs:3042` and in `a_cut_near_the_rim_is_off_the_other_wall`, whose "or where a cut's curve is" I could not parse.

## Ran, and only read

- **Ran:** the corpora above on both builds; the 22 `junction_end_rows` plain and under five mutants; the box run under three of them; `work.py lint`, clean.
- **The unit rows ran at opt-level 0**, because the `topo` test binary ran out of memory at 1.
- **Not run:** the `sweep` row itself, whole suites, clippy, the gates. For those I have only the body's word.
- **Only read:** claims 2 and 7, `climb_agreeing`, and the `work/` rows. Of the census I read nothing and used only its verdicts.
- Nothing posted on GitHub.
