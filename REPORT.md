# Review r2 of PR 12183 at 6bb4dae90a82

**Verdict: APPROVE-WITH-FIXES.** The cells of the new map stood in every body I made, apart from one edge case that main has too. One claim fell. The longer search ships some bodies whose cavity crosses itself, where main refused. The hole behind that is main's own and is written down in `shell.rs`; the PR does not say that it now lets more bodies through it.

"Main" is `06d86624f`. The two sides' probe binaries have different checksums.

## Findings

### F1. MINOR, sure, DEMONSTRATED. A body that main refuses now shells `Ok` with a cavity that crosses itself
`topo::shell` through `cuts::move_past_cuts`, f64, ε 1e-9.

- **Input** (`h12` in `review-r2/c10.txt`): a rod of 10 mm in seven arcs, with two through holes of 3.95 and 3.88 mm, axes at z = −13.00 and −3.62 mm and turned 20° from each other. The wall is 1 mm.
- **Why it is wrong**: the holes grow to 4.95 and 4.88 mm (sum 9.83) on axes 9.38 mm apart. The point (0, 0, −8.34) mm is 0.29 mm inside one grown hole and 0.16 mm inside the other.
- **Main**: refuses, `MovedCornersPass { cause: Seam }`.
- **The PR**: `Ok`, 4 parted faces, tier 3 passes. The wall's volume is 4.82795e-6 m³. My own integrator (`csg.py`, no kernel code) gives 4.81918e-6. The overlap is counted twice.
- **Second body**: `z22_2` (the same rod with a third hole) also shells with the wrong volume, 5.13741e-6 against 5.12863e-6. I did not run it on main.
- **Main has the hole too**: the same two holes in a rod of two arcs (`clear`) shell to the same wrong volume on both sides, and so does fuzz body `z8_1` (volume 0.39% off, closed mesh, plain origins, both sides alike). `shell.rs`'s module docs say that at `f64` "a curved crossing shells silently wrong", and `work/embedgate/the-f64-cavity-gate-refuses-thirty-two-valid-shells.md` holds the gate.
- **Grade**: MINOR, since the PR did not make the hole and closing it is another program's row. Main's refusal of `h12` was luck. But claim 1 as written falls, and the PR body does not mention it. Whoever holds that wrong answers may not grow in number would call this MAJOR.

### F2. MINOR, sure, DEMONSTRATED. The reason given for `Keeps` over `Borders` is false for some bodies, and it goes into a design page
`names/README.md:556-558`, `emit_shell.rs:96` (`keeps`), and the PR body: "no divider of its own cut it", "nothing foreign cuts such a face", "each of the piece's edges holds a stretch of an edge that the face had".

- **Input**: `r2_names foreign`, a rod in 36 arcs with one hole, 1 mm wall. The hole grows over arcs that it never touched and parts them.
- **What came out**: the two parts of arc 3 are named `Inner(P3).Keeps[…, Inner(Seam(P2 × hole))]`. The last edge is one that its neighbour P2 had, not P3. A foreign divider, the hole, cut P3.
- By N2's own division a foreign divider is `Borders`' case. `Borders` would tie the parts, as the PR says, so `Keeps` may still be the right choice, but for that reason and not the one written.
- The names are unique and loud. The wording is binding text in a naming page, so by CLAUDE.md the choice is Ev's to see. The PR body says that this "applies N2's rule to a case that had no name", and for such a part that does not hold.

### F3. MINOR, sure, BY-INSPECTION. A refusal that nothing reaches is not marked beside its rule
`CutTrouble::WhichFace` (`cuts.rs:111`, `1066`). The PR body discloses that no row holds it. No tracker row does, and the *Not yet* list of `geom-brep/README.md` does not name it. CLAUDE.md asks for both. See claim 4 for what I tried.

- **Its advice**: "turn that wall so that its cut stands elsewhere" cannot be followed on a wall that does not go all the way round.

### F4. MINOR, sure, DEMONSTRATED by mutants. Six faults live through the rows I ran
I ran five `shell_pipe_tee` rows (other faces closed and open, used up closed and open, the joint of two lengths) and the six document rows. Survivors:

| Fault | Rows it survived |
|---|---|
| `alone` picks the first face, no `WhichFace` (admitted) | the five sweep rows |
| `is_there` reads by key alone (a used-up face whose key lives on) | the five and the six |
| the lineage (`state()`) says that a parted face is held | the five and the six |
| `opens` reads the first face only (which void an opening is on) | the five |
| rim sources not made unique | the five |
| `twin_at` returns only the asked face (a corner beside a joined face) | the six |

Three that were caught: a part said to be the whole; `parts_are` reading one piece; `became` ignoring used-up faces. I did not run topo's unit rows or `verbs` against any mutant, so one of those may catch a survivor.

### F5. MINOR, sure, BY-INSPECTION. `origins_stand` passes some faces unread
`test_support_origins.rs:276`, `faces_lie`: where the face and its said origin are not of one surface kind, `Back::of` gives `None` and the row goes on. So an origin of the wrong kind is passed, and it is the grossest wrong one. Planes are not read. That a face is used up is only checked through sampled hits. My own denser grid, which reads both ways, found nothing that this one missed.

### F6. NOTE, sure, DEMONSTRATED. A mouth edge's origin can name an edge on the other half of the hole; main does the same
`MovedCells::arcs`, first rule: a new edge between two corners that one old edge ran between is that edge.

- **Input** (`q2`): rod arcs at 10, 204.8 and 212.4°, a 6 mm hole whose own cuts are at 44 and 224°, 1 mm wall. The hole's cut slides past both of the rod's cuts, so the narrow face's mouth edge now borders the hole's other half.
- `origins_stand` is red on both sides, in the same words. The body is right.
- The PR's search opens more such bodies: fuzz body `z32_9`, 9 parted faces, right volume and closed mesh, is red in the same way.
- By inspection, the name `Inner(Seam(rod face × hole half A))` then stands on half B, silently. Whether that is the same edge is a question of the rule, not of this PR.

### F7. NOTE, sure, BY-INSPECTION. The refusal that comes back is the last one, not the first
`move_past_cuts` returns `unjoined.unwrap_or(last)`. The PR says "Where no cut is there, the first refusal comes back as it was". That is true only where no cut came off. The body discloses one case of the other kind (`UsedUp` to `BranchesTied`) as a case, not as the rule.

### F8. NOTE, sure, BY-INSPECTION. Stale and unused
- `Qualifier::Keeps` (`role.rs:1258`) is still "A Split's same-side face piece or vertex copy". A shell's part is now one too.
- `ShellNaming::became` (`shell.rs:1713`) is new, public, and has no caller and no test.

### F9. NOTE, likely, BY-INSPECTION. One name may hang on key order
`twin_at` takes the first matching row in key order, and `Crossing.face` one of several faces across. At a joint of two lengths with several arcs each, the name could depend on the arena. Main has the pattern; joined faces give it more to choose from. I have no body that shows it.

## Claims

| # | Claim | Result | By what |
|---|---|---|---|
| 1 | no wrong body, nothing lost | **fell** as written | F1. The other wrong bodies (`clear`, `z8_1`) are main's too. Every other volume I could check was right, and no body I ran on both sides was refused only by the PR |
| 2 | the map is true of every cell | held for faces; one edge case is main's | about 30 made and 70 random bodies; dense grid on the made ones; F6 |
| 3 | used up is used up | held | rods at three ε, STEP and a second shell; no body with swallowed cuts and living area found |
| 4 | `WhichFace` | not reached | five hand-written STEP D prisms with sliver arcs: the import comes back with one round face, so no cut is left. Its advice: F3 |
| 5 | names | held, reason wrong | F2, F9. `foreign`, `spoke` and the parted rod: all unique. A parted face's old name goes `Vanished`, and the way back is loud too |
| 6 | `may_turn_on` | held in the main, words off | F7. It ends: each round takes off a line not off before |
| 7 | cost not quadratic | not settled | table below |
| 8 | rows can go red | held for the main faults | F4, F5 |
| 9 | ε, STEP, second shell | held | 1e-6 and 1.37e-12 below; STEP and second shell right |
| 10 | callers read the new answers | held | by inspection: only `emit_shell.rs`, `shell.rs` and tests read `inner`; `verbs` passes it through |
| 11 | text says what code does | fell in places | F2, F7, F8 |

**Two parts that `Keeps` cannot tell apart (claim 5).** I found none. My best try was a pin across a tube's bore, drilled through (`spoke`). Its four parts are told apart, but only by the `Ends` that each cited line still carries: `edge_line` does not read through `Inner`, though its doc says piece qualifiers are removed "at every depth". If a later change made it do so, I expect some of these to tie. By inspection a tie is loud.

**Cost.** One hole, 1 mm wall, arcs in the rod. Single runs on a loaded machine:

| Arcs | 8 | 16 | 32 | 64 |
|---|---|---|---|---|
| Seconds | 12.7 | 18.5 | 35.3 | 117.2 |

It is about linear to 32 and grows faster after that. The filed row (`a-shell-that-lays-cuts-again-marches-every-section-once-for-each`) says "with the number of lines and not faster", which the last step does not bear out. One doubling on a loaded machine does not prove a power.

## Bodies that held

Each was checked for tier 3, volume against the body drawn inset, a closed mesh and `origins_stand`, unless a line says otherwise. The first number is parted faces, the second joined, the third used up.

- **Rods, unlike arcs**: parted 4 (parted), 6, 6, 8; joined 1 to 3; used up 2; two holes; a branch with a hole.
- **Cones with four faces**, both leans: 4 parted each. The PR lists a parted cone as untested; it holds.
- **Bored rod**, hole through both walls and from inside: 4 and 2 parted.
- **Single walls moved out and in, and holes grown and shrunk** on their own: origins and mesh, and three of the four volumes match `csg.py` to 5e-6 of their size, which is its own error. The shrunk hole's volume was not compared.
- **STEP round trip, a second shell inside the first, one or both ends open**: right.
- **A D-shaped bar read from STEP, with a blind hole into its round side**: shells, and its origins stand. My fixture had no inset body to compare with, so its volume check is void. The mesh gives 3.849e-6 m³ and a sum by hand 3.867e-6, 0.5% apart, which I put down to the facets. Main gives the same body.
- **Opening round faces, some used up or parted**: refused in fitting words (`OpenFaceChartPartial`, `OpenFacesDisconnect`), no panic.
- **ε 1e-6**: parted and used up right; two of my fixtures do not build there. **ε 1.37e-12**: parted, joined, unlike arcs and used up right.
- **Refusals in the fuzz**: `MovedEdgesMeet` where the grown holes overlap, a spline-edge refusal, and one `NotValid ShellWinding` where two holes meet inside (loud, poor words). None looked at was a body that should shell.

## Deviations from the PR and its rows

- **Reported**: `WhichFace` unheld; mutants not run again after the last merges; one refusal's words changed; other ε not run.
- **Silent**: F1 (more bodies reach the curved-crossing hole), F3 (no *Not yet* mark or row), F2 (the wrong reason).

## Rubric

- **Idiom and structure: 4.** `FaceOrigin` mirrors `EdgeOrigin`, and the pick by a boundary point became a refusal. One public method has no caller.
- **Test quality: 4.** Volume, mesh and origins on each kind, and mutants listed. Six survivors, one of them admitted, and an oracle that skips what it cannot read.
- **Doc and comment honesty: 3.** The PR body is frank about what is unheld and least sure. The `Keeps` reason is false in general and sits in a design page.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5. Not exercised: Q6, Q7, Q8. The two that matter most are marked **†**.

- **† Q5, sure.** `emit_shell.rs:96` and `names/README.md:556` promise that nothing foreign cuts a parted face and that each edge of a part was the face's own. The code does not require it and takes any parted face (F2). The class is a reason stated as true of all inputs where it was seen on the fixtures. F7's sentence is another of it.
- **† Q4, sure.** The change made a shell's part a holder of `Keeps`, and the type's own doc (`role.rs:1258`) still says that only a split has them. The README table did get its row, so the two now disagree. The class is a variant's doc that lists its users.
- **Q1, sure.** `ShellNaming::became` (`shell.rs:1713`) and `MovedCells::became` (`moved_cells.rs:170`) both read an origin map backwards, each in its own way, and only the second is used.
- **Q2, likely.** `FaceOrigin::Whole` and `PartOf` carry plain `Vec`s. "Sorted, and never of one face for `Whole`" is kept by the one constructor (`moved_cells.rs:396`) and by no type. `EdgeOrigin` is the same, and is main's.
- **Q3, sure.** `faces_lie` (`test_support_origins.rs:276`) goes on without a word where it cannot read a face, so a row over such a face cannot fail (F5). F4 lists the faults that no row I ran turns red.
- **Unnumbered, sure.** `cuts.rs:29`: a sentence was put into the module doc without wrapping it again, so one line runs well past its neighbours.

## What ran and what did not

**Ran**: the frozen head's shell on about 30 made and 70 random bodies; main's on eleven of them; nine mutants on the five sweep rows, or the six document rows, or both, as F4 says; three name scenarios; the volume integrator. Probes, inputs, outputs and the mutant switches are on this branch, under `review-r2/`, `crates/*/tests/r2_*.rs` and `r2_mut`.

**Not run**:

- topo's unit rows (`cargo test -p topo --lib`), by the machine note. I expect the moved-cells and origins rows green on the head. The rows wanted from CI are those for `moved_cells`, `cuts` and `test_support_origins`; whether they catch `is_there` by key alone is what F4 leaves open.
- The mutant "the search ends at a used-up face". The PR reports it red.
- A last names scenario (two parts told apart by plain edges alone). Its build failed because the target directory then held main's `topo`; that is my set-up's fault and no finding.
- `Interval` and `Sym`, where the cavity gate does ask. F1's body should refuse there.
- Verbs after a shell, other than a second shell.
- The rest of the PR's own test table, and the hosted gate.

**Isolation**: one `grep` over the docs printed one row of `docs/DUAL-REVIEW-LOG.md`, about another PR (6041). Process and slot listings showed the command lines of another reviewer's jobs. I opened nothing of either.

**Time**: 2026-12-29 21:29:44 UTC to 2026-12-30 00:53:28 UTC, over the length asked for. Over an hour of it went to waiting for the build slot.

**Tokens**, read from my own transcript, the last few turns not in it: input 172, output 94 198, cache write 4 139 642, cache read 18 157 850. The transcript may not hold every call's final count, so read the output figure as a floor.
