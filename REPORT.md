# Review of PR 11600 at ec0b4df93d, over b2e7e53df1 (FULL, letter H)

**Verdict: APPROVE-WITH-FIXES.** I found no draft that answers with a wrong body: 360 served drafts from a fuzzer were checked against a formula (280 at f64, 80 at `Interval`), and the named shapes besides. What fails is the other side of the promise. Two shapes that the PR body says draft are refused in ordinary poses, some refusals give a false reason or a way through that does not work, and the page's *Not yet* table is not whole. M1 and M2 need a fix, or a row and an honest table.

Probes: `crates/sweep/tests/probes/` on `newverbs/review-draft-cone-probes` (binary `cone_probes`, opt 1). "Demonstrated" means that I ran it. ε is 1e-9 unless given.

## The claims
| # | Result | Evidence |
|---|---|---|
| 1 no wrong body | **held** | Fuzzer over prisms with every corner rounded (convex and reflex, arcs from 23° to 337°, arc into arc), holes and slots, scale 0.01 to 30, any pose, ±60°, neutral plane at foot, inside and top. Volume, up to 60 points a body (f64), keys, and the operand before and after. 120 served at 1e-9, 80 at 1e-6, 80 at 1.37e-12; `Interval` 80 at 1e-9. Also domes, drill points, chamfers, cross-bored bars, teardrops, tubes |
| 2 chains stay tangent | **held** | At f64 every joint between drafted walls is a line, on both surfaces, normals parallel to 1e-7, lean right to 1e-9, for shuffled selections. 100ε and more off smooth refuses. From 2ε to 12ε the profile itself refuses, so I did not reach it |
| 3 `RoundLeans` threshold | **held**, but N1, N2 | Served up to 0.9ε of levered lean, undecided from 1.1ε to 9ε, refused at 11ε and 100ε, for three proportions |
| 4 `RunsOut` | **held** | Never served past zero. The height is right wherever I computed it. A cone that ends between the rim and a dome's top also refuses, but with a false reason (M2) |
| 5 sweeps, touches, swallows | **held for safety, broken for "undecided only where hard"** | Two holes, bosses, posts, a void, a step, a chamfer, a tube: each refuses at the exact contact. Undecided where the answer is plain: M1, N3 |
| 6 no false refusal, true reasons, ways that work | **broken** | M1, M2, N1, N2, N4 |
| 7 `Interval` | **broken in the letter** | It served 3 of 91 drafts that f64 left undecided (all `InterferenceUncertified`). The bodies are right, so this is f64's weakness |
| 8 plane drafts as on the base | **held** | 120 drafts of plane walls, some beside held holes, run at both commits: identical to the bit at 1e-9 and 1e-6. Offset and shell: read only, the diff adds one constructor to `replace_face.rs` |
| 9 document, Python, viewer; the table | doors **held by reading**; the table **broken** | N5 |
| 10 the tests can fail | **partly** | 19 mutants, 9 survive (N6) |

## MAJOR

**M1. A rounded block under a leaning top is refused as "could not be certified" in about 4 poses of 10.** Demonstrated. `faces_stand_apart`, `crates/topo/src/draft.rs:2869`.
The PR's table says that a flat end, "level or leaning", drafts. Fixture: 4 × 3 block, its four upright edges rounded, all 8 walls selected, neutral plane at the foot, top `z = 1 + lean·x`. Over radius {0.2, 0.5, 1}, lean {0.05 to 0.5} and angle {0.5° to 5°, −2°, −5°}:

| ε | served | `InterferenceUncertified` | `Corner` | `RunsOut` (true) |
|---|---|---|---|---|
| 1e-6 | 69 | 50 | 0 | 1 |
| 1e-9 | 69 | 50 | 0 | 1 |
| 1.37e-12 | 40 | 26 | 53 | 1 |

- Radius 0.5, lean 0.3 refuses at 0.1°, 0.5°, 1° and −2°, and serves at 1.5°, 2°, 3° and 5°. So the way through ("use an angle nearer to zero") leads away from the answer.
- The pair is always one round and the leaning top, which share one elliptic edge (`Uncertified { shared: Edge, arm: Departure }`).
- The same block with sharp edges served in every pose where the rounded one did, which is all that I compared.
- At 1.37e-12 the 53 `Corner` refusals say that "the vertex would split". It would not.
- The author's `a_leaning_top` is a whole bar, and that serves in every pose I tried. The shape that fails is the one the PR is for.

**M2. A bar whose dome is not shallow is refused at 2.5° to 3° and up, with three false reasons.** Demonstrated. `refusal`, `draft.rs:2595`, over `offset_derive.rs:2350`.
The table says that a ball about the axis "drafts at f64". Pin of radius 0.5, height 3, dome rise 0.4, from the foot: 1° and 2° serve. All of these have a sound closed form:
- 2.5°, 3°, 6°: "the corner's own crossing … is found by a search, which this door does not place a corner by. Recourse: leave the round wall out".
- 4°, 7°: `SweptPast`, "has no length, or runs backwards".
- 5°, 8°: `Corner`, "the vertex would split. Recourse: draft every wall at that corner or none of them".

A bar of radius 1, height 2, rise 0.618 fails the same way at 12° and 15°. The author's dome (radius 0.5, height 1, rise 0.2) serves from −20° to 15°, so the fixture was a lucky proportion. With the neutral plane at the rim, 3° and 5° serve. The `SweptPast` and `Corner` texts point that way; the first text says to leave the wall out.
Related: a pointed or domed end whose cone runs out between the rim and the tip refuses rightly, but as `Corner`/`Splits`. The true reason is `RunsOut`, whose check (`draft.rs:1819`) reads the wall's old height only.

## MINOR

**N1. A leaning pull is told that the neutral plane misses the wall.** Demonstrated. `draft.rs:1767` reads the heights from the plane's *origin* along the *pull*, and the plane-wall twin at `:1610` reads them along the neutral normal. Bar on the origin, neutral plane `z = 1` through its middle given by the point (100, 0, 1), pull 5° off: "the neutral plane does not cross face 3v1: it passes 7.68 m from it". It does cross. With the origin at the axis the answer is `RoundLeans`, which is true. In the same way a lean of 0.4ε with the origin 10 km away refuses a plane through the bar's end. The lean is asked only after the heights have been used.

**N2. "Select it too" is offered where the round cannot be drafted.** Demonstrated. `can_turn`, `draft.rs:1498`, asks the axis against the pull and not against the neutral plane. Rounded block, neutral plane tilted by 0.1, flats selected: "select it too". Done, that gives `RoundLeans`, "leave that wall out", which is the first refusal again.

**N3. A round wall in an odd pose is sometimes undecided, after up to three minutes.** Demonstrated. Of 120 plain bars and rounded blocks turned at random, 2 refuse, the same 2 at all three ε. A bar of radius 0.01 at −2° takes 188 s at 1e-6, over the two halves of its own cone. Upright parts always served. The fuzzer agrees. Of 192, 143 and 145 tries (1e-9, 1e-6, 1.37e-12), 4, 5 and 7 were sound by the formula and came back `InterferenceUncertified`. Besides those, 2 sound ones were undecided in band at 1e-6, and 3 were `NotValid` at 1.37e-12 ("a stored boundary edge may not lie on its own face's surface"), as was 1 at `Interval`. No row holds this, and the PR body says only "slower and can be undecided".

**N4. "Leave the round wall out" does not always work.** Demonstrated. `ROUND_OUT`, `draft.rs:759`.
- An outline whose arc is tangent to one side and crosses the other: all selected gives this text. Leaving the round out gives `NeighbourTangent`, "select it too". Leaving the tangent side out as well does serve, and nothing says so.
- With the round wall alone selected (the D, a slotted bar, a keyed bar) it leaves nothing to draft. The author's test pins that text for that case.

**N5. The *Not yet* table is not whole.** Read, each limit demonstrated or stated by the PR body. Missing:
- the neutral plane has to cross each round wall. No row holds it. It bites: a bar with a groove made by revolving is two surfaces and refuses, while the same bar grooved by a cut is one and serves; and a two-storey boss refuses from its foot;
- a held cone, or a hole across a bar, at `Interval` (the linked row says torus and spline only);
- the dome at `Interval`, whose row was filed here but is not in the table;
- M1, M2 and N3.

**N6. Nine mutants survive `draft_round_walls.rs`** (f64 rows, one at a time). The first two matter: **no test in that file has a round wall that touches anything.**

| Mutant | What it breaks |
|---|---|
| `clear_of_the_turn` answers `true` for a round wall (`:2971`) | **ships a body that crosses itself**: bar of radius 1, loose rod from z 1.97 to 2.5 at x = 1.2, tan α = −0.25. The unit refuses it rightly. Row: `held_grows_into_held` |
| `stood_apart` answers `true` for a pair with a drafted wall (`:2911`) | the interference reading of every round wall |
| `can_turn` always true for a cylinder (`:1507`) | "select it too" for one that leans |
| `Taper::stands_off` with its sign turned (`:1190`) | which wall uncovered a pole |
| `turned_over` answers `None` for a round wall (`:3120`) | which wall passed a feature |
| `met_shallowly` never true of a round wall (`:3071`) | the wording of `LeavesNeighbour` |
| `travel` zero (`:1859`) | nothing that I saw: is it needed? |
| no angle check (`:1788`) | 100° then says `RunsOut` |
| foot along the pull (`:1777`) | equivalent within the band |

No refusal test in the file checks *which* wall or neighbour is named, though `named_at` changed here. The removed `a_curved_wall_and_a_curved_neighbour_refuse_naming_the_kind` did check it. The names that I saw were right.

**N7. Traced rims are slow.** Demonstrated at opt 1, with other runs beside them. A bar with a 0.1 chamfer, drafted by about 1° and 3°: 22 s and 103 s for one part of a few faces. A cross-bored bar: 24 to 35 s. The PR body gives no figure.

## NOTE
- **Cost of two faces that hold beside a round wall** (claim 5; plate with held holes, sharp against rounded corners, machine shared): 66/70 faces 4.0 s against 7.8 s; 166/170, 71 s against 81 s; 286/290, 370 s against 472 s. The engine adds a tenth to a quarter on the large ones, and none came back undecided. The larger cost is the base's and grows faster than the square of the faces: that is for #11527's reviewer.
- One selected bar that passes a feature is told "some of the selected walls have moved past" (`Passes { wall: None }`).
- With the pull leaning inside the band and the neutral plane at the foot, the question reported is "whether the neutral plane crosses", not the lean.
- `point_in_solid` answers `RayExhausted` for 25 of 60 points of a block drafted by 0.03° or less. A hole still cuts. It is not this PR's code.
- The hosted checks at ec0b4df93d are all *skipped*, since the PR is a draft. No gate has run on this head, so the green is the author's local word.
- The Python docstring lists what is refused, without a bar that leans or one that runs out.

## Scores
- **Structure 4/5**: `Turn`, `Taper` and `ruling` are the right shape; the opening of `tapered` is a drifted copy of `turned`.
- **Test quality 3/5**: the closed forms are strong and at both scalars; the fixtures share lucky proportions, and interference of a round wall is untested.
- **Honesty of docs 3/5**: plain and mostly true; two table lines promise more than is served, and the *Not yet* table is short.

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. **Bold** marks the ones that matter most.
1. **Q1, sure.** `turned` (`draft.rs:1598`) and `tapered` (`:1755`) each write the cover, its hull, the two-sided `PivotGap` loop and the angle check. The copies have drifted (heights along the normal, heights along the pull), and that drift is N1. Look for the next one wherever a second `Turn` arm was added.
2. **Q3, sure.** `a_bar_meets_a_dome_or_is_undecided_at_interval` (`draft_round_walls.rs:467`) accepts either answer, so it cannot say when the row that it cites is done, or has got worse.
3. **Q7, likely.** A refusal's recourse is one constant chosen by a `round: bool` in the public error (`:444`, `:757`). The flag exists only to pick a sentence, and that sentence is wrong where the selection matters (N4).
4. Q1, sure. `plan.wall_of(wall).is_some_and(Wall::is_round)` is written four times (`:1319`, `:1348`, `:1933`, `:2588`) to fill that flag.
5. Q1, likely. A round wall holds its cone twice, as `surface` and as `Taper`'s foot, radius, side and angle, with its own distance formula. The `stands_off` mutant of N6 lives in that second copy.
6. Q1, sure. `drafts_to` is now in `draft_curved_neighbours.rs` and `draft_round_walls.rs`, with a different tolerance in each. The volume check is there a third time.
7. Q4, sure. Prose still speaks of planes: `turned_over` ("the wall's two planes", `:3087`), `Beside` ("beside the curved faces", `:2176`), `refusal` ("beside which curved face", `:2594`, which may now be a flat one).
8. Q4, likely. DR1's heading and first sentence ("It starts with plane walls … Everything a plane wall needs exists") read as if cylinders were still to come, under a header that says that they draft.
9. Q6, likely. "Slower and can be undecided" is disclosed in the PR body alone, with no row and no measurement.
10. Q5, unsure. `RoundLean` and `DraftQuestion::Upright` split one fact two ways: the refusal says what leans, and the undecided answer does not.
11. Q8, sure. `draft.rs` is 3333 lines, and the round wall adds a branch to seven functions in it. "What a wall is" now has enough methods to stand alone.
12. Q2, unsure. Several doc lines run far past the fill of their neighbours (`draft.rs:1299`, `:1388`, `:1917`; `drafttool.rs:29`). They look like edits left unwrapped.

## Run, and not run
- **Run**: the fuzzer at f64 at three ε, and at `Interval` at 1e-9; the leaning-top and turned-part sweeps at three ε; every other named row at 1e-9; plane drafts at both commits at two ε; 19 mutants against the author's f64 round-wall rows.
- **Not run**: the document, Python and viewer suites, and CI; offset and shell suites; the leaning top and the dome at `Interval`; rounds beside tori and splines; anything at opt 0 or in release. I did not look for the cause of M1 inside the clearance engine.
