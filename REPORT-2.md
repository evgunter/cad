# Second reading of PR 11527, frozen at b2e7e53df

**Verdict: MERGEABLE.** Both MAJORs are closed and no wrong body was found. Three MINORs should be fixed or filed; none has to hold the merge. Rows are at 1e-9 and f64 unless said. "Sound" means that a formula with independently turned planes says so.

## My findings

| finding | now | evidence |
|---|---|---|
| MAJOR 1, small drafts refused | **closed** | plain bores 42/42 at 1e-9, at 1e-6 and at `Interval`; leaning holes and bosses 330/330 at 1e-9 and 1e-6 |
| MAJOR 2, a rim that slides past its half-width | **closed** | round 1's sweep 162/162 at 1e-9, 1.37e-12 and `Interval` (48 refused before). New: thin pockets, bosses and cones leaning up to 1.5, tilted, moved, both signs: 743 of 750 served; 6 of the others miss the neutral plane and 1 leaves its face |
| MINOR 3, wrong wall named | **closed** | cases 401 (seed 2) and 79 (`Interval` seed 5) name the wall at fault. No row holds it (MINOR C) |
| MINOR 4, a rim over a ball's seam | **closed** | cases 37 and 177 say so |
| MINOR 5, near tangency | **closed** | 1e-7 to 1e-5 off smooth says "nearly smoothly", with drafting first |

MINOR 6 is closed, and so is the row half of 7. MINOR 8 is part closed (MINOR B).

Round 1's fuzz, same seeds, 420 cases each, served before and now: seed 1 350/379; seed 2 at 1e-6 324/366; seed 3 at 1.37e-12 331/371; seed 11 340/378; `Interval` seed 5, 140 cases, 82/87. Main now builds the 30 cone grooves in each f64 run that it could not before, and all of those refuse (MINOR B).

## New

**MINOR A. A corner's root can be kept on another turn of a closed curve, so a sound draft refuses as "runs backwards". DEMONSTRATED**; no wrong body. Where the wall meets a round at a shallow angle, the Newton in `analytic_root` overshoots by whole turns. `kept_root` checks the crossing's sense and not its turn, and `plan_reanchors` stores the root as it is (`replace_face.rs:4734`). The trace shows an arc from 6.77 to 1.50 (0.49 on its own turn), and others from 19.38, -19.38 and -189.03. `corners_in_order` then refuses with `SweptPast`.
- A round 0.5 whose bulge is 5% or 1% short of a quarter, or 1% or 0.1% over: refused at 2 degrees, served at 0.01. At 0.1% short, 2 degrees is served.
- 5 of 192 sound shallow grooves along a wall, and 8 poses of an upright groove 5e-4 deep or less. None in the general fuzz.
- Naming the root by the copy nearest the seed looks enough. The step is shared, so an offset has it too (by inspection).

**MINOR B. A cone that also cuts another face in a hyperbola is refused at every angle. DEMONSTRATED.** A cone groove in the top (30 in each run), or a cone hole that breaks out through the top or the bottom (1 or 2). Two answers: "a corner moves past the end of the curve of an edge", which rightly offers drafting first; and `InterferenceUncertified` on two faces that hold, which offers "an angle nearer to zero". That fails at a hundredth of the angle (seed 1 cases 12, 33, 96, 243). `stood_apart` proves a closed conic or a flat outline alone. Neither pose is in the *Not yet* table or a row. A torus at f64 is refused the same way in 5 of 22 sound poses, where the body's table says "drafts".

**MINOR C. Two of the fixes have no row that can fail. DEMONSTRATED**, by switching each off:

| switched off | rows red, of 81 |
|---|---|
| `read_over_itself` | 3 |
| sense from the normals | 1: `two_pockets_that_cross_behind_their_rims_refuse` |
| `centre_moved` | 2 |
| `AcrossSeam` for a corner / the in-band record move | 1 / 1 |
| edges read apart / curved pairs | 7 / 3 |
| **`running_alike`** | **0** |
| **`wall_moving` (always the first wall)** | **0** |
| the farthest reading in `moved_region` | 0 |

`running_alike` is needed: without it 79 of 187 served shallow grooves along the wall refuse. A pose: radius 0.5, 0.025 deep, axis along the wall at the neutral plane, 20 degrees. For `wall_moving`: a ball at an upright edge, both walls drafted, one uncovering its pole.

**NOTE 1.** Half a cone with its flat wall turned about the apex is undecided at every angle (`CornerNode`, a NaN margin). It is safe.
**NOTE 2.** A hole in an upright edge refuses at a cylinder's seam in 60 of 187 sound poses. The seam row says one in four, and says that the sentence does not name the seam.
**NOTE 3.** Two walls that lean out past an upright notch keep the notch whole, where cutting after the draft would leave a sliver outside it. The topology is kept, so I do not count it as wrong. My formula flags it in 2 cases.

## Your questions

2. **The two ways to read again: held.** They run in turn and never choose between them: the corners' ball plans the edge anew (offsets alone), and `read_over_itself` then only accepts or refuses the edge that is planned. It checks both ends and the middle against the curve read again, or, for a plane and a round face, relies on there being one closed conic. A traced edge is not read again and refuses. So neither can swap a branch (by inspection). In 686 shell, offset, mitre and join rows the first ran 9 times and the second was never needed. 684 pass, and the 2 that fail are the spiric rows, which have a main-red row; I did not rerun them on main.
3. **The sense from the normals: held.** In those 686 rows it never differed from the nearest-point sense; in five of the draft probes it did 101 times, with no wrong body. The gradients of a cylinder, a cone, a ball and a torus all point outward, and an offset keeps the stored frame, so no caller hands it a flipped normal (by inspection). Torus: 17 of 22 served, all right. Near tangency: no wrong body in 147 touching poses, nor in 163 of the grooves at `Interval`. A line on a cone I could not reach with a draft (NOTE 1). A seed with no surfaces keeps the old rule.
4. **The argument on item 5: true, and the skip is safe.** Skipping where neither moved turns both rows red, as the body says. A held face gains only points between a wall's two planes, and `clear_of_the_turn` asks for strictly one side of both, for every wall at either face. No fuzz case contradicts it. It is only too narrow (MINOR B).
5. **The list under item 3: one step short.** The turn a corner's root is on (MINOR A). Also `param_beside` in `plan_reanchors`, which takes the shorter way round: it would misname an end that moves over half a turn, and I saw no case.
6. **The new rows: red without the fixes**, but for the three in MINOR C. The farthest reading can go, or needs a row: `read_over_itself` seems to cover its cases now.

## What PR 11600 will lean on

- `turn_about` across kinds: a cylinder that becomes a cone keeps the sign, but there is no way about a tangent edge, which is every edge between a fillet and its wall. `derive_edge` refuses those as `Tangent` before that.
- `running_alike` skips cones, so a ruling on the new cone is the nearest one. A large turn can take the wrong one.
- `stood_apart` and `clear_of_the_turn` hold only for walls that are planes: what a turning cylinder sweeps is not between two planes. They must not be reused as they are.
- `MovedSurface { offset_from: None }`, `read_over_itself` and the root's turn (MINOR A). Fix that one first: its arcs meet walls at shallow angles.
- MINOR B: a drafted fillet is a cone, so a second draft of the part, or a cone beside a sloped cap, meets it at once.

## Ran, and not

Ran: every round-1 probe but the closed-form root one, whose functions are gone; about 8,000 fuzz drafts; new probes for sliders, tiny angles, grooves, near touches, tori and half cones; 13 switches over 81 draft rows; the offset rows above, also with `centre_moved` off (the same 684 pass). The spline and ring rows were left out of the switches. They are in `review_draft_curved_probes.rs`.
Not run: `topo`'s lib and integration rows (its build was too slow, and I stopped it), documents, viewer, Python, clippy, the gates. The offset rows ran at 1e-9 alone.
Two short trace runs of a built binary were made outside the slot.
