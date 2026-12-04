PR 8233 review, FINAL (part 1/2). Head a2359fb9e9, base 2ec9e86dd9d.

VERDICT: NOT-MERGEABLE-AS-IS.
The check and the door are sound in what they read. I found no wrong sign. They refuse exactly what admesh reverses. They refuse nothing that admesh passes.
Two things block the merge:
(1) The README sentence changes what ratified text decides, and it lands without Ev.
(2) The PR's headline measurement is false: an at-rest body IS refused. That falsehood also undermines the unit's answer to its open question and the pydoor filing's premise.
Both are text and governance fixes, plus one row.

CLAIMS
1 CORRECTED. For meshes that check_mesh passes, per-shell closure holds by inspection (shells share no edge in a manifold mesh). Nothing on the door's path establishes closedness: solid_boundary never calls check_mesh. DEMONSTRATED: a cube mesh with patches[0] removed gives check_mesh Err and check_shell_signs Ok(()); with only 3 of 6 patches kept, also Ok. The door hands an open mesh on as "the boundary". Index out of range panics (unchecked indexing), not typed. In the full sweep run 24 tessellate returns fail check_mesh (main's; short_arcs_at_a_crescents_tip ×12, …_at_the_finest_band ×12). Those reach the door unguarded if a caller skips check_mesh.
2 HELD. Derivation: per term about (3√3 + 3·√3/2)·ε·|a||b||c| ≈ 7.8ε, first order, against an allowance of 8ε plus the area term. Exact rational reference over 20,000 randomized meshes (cube connectivity; offsets 0/1/1e3/1e6/1e9; squash 1e-17…0; needles at 1e-6): 2,667 resolved, 0 wrong signs, 0 exact-zero meshes called resolved, max |computed−exact|/allowance 5e-13. The 2e-9 plate passes (row). The bound is fat but sound. Nothing pins its size (see 10).
3 CORRECTED. Beyond the stated gap:
 (a) Rod∖16-gon prism: the cavity's mesh exceeds the outer octagon's. It is refused, naming the CAVITY shell 2v1 as "a solid's outer shell". That is true of the size rule and false of the body (topo::classify_shells would say Void).
 (b) Exact tie (hollow cube, cavity ×2, ±64): refused only because max_by returns the LAST of equals, so storage order decides; with the cavity first it would pass at net 0. By inspection; only one order demonstrated.
 (c) No net check per solid. DEMONSTRATED: cavity ×2(1−1e-15) passes with a net solid volume of 2e-13, under its 7e-13 allowance, i.e. a two-shell solid with zero material. Hand-built, not a tessellate output.
 Ran also: hollow balls (r 0.9, 0.99, 0.999) at δ 1e9…3e-3, a lump in a cavity (2 solids, 3 shells), offset cavities, ball∖cube (a 0.5–0.57). All pass, as they should. The coarsest sphere mesh is 77% of the ball, so a ball's cavity never outgrows it.
4 HELD by reading and grep. Nothing reachable from check_shell_signs takes a Tol. cert::rounding_allowance and coordinate_scale are 8ε·|p|. δ in the door goes only into NoInside.
5 PARTLY FALSIFIED.
- The guard is a source-text census of `check_shell_signs(` over crates/*/src and the demos. It goes red (the PR's mutant). It is blind to: an alias (`use … check_shell_signs as s; s(…)`), a fn pointer (no paren), `shell_volumes(` re-signed by hand, examples/benches/tools. BY-INSPECTION, sure.
- AtRestBody: the check reads &Body, and roles come off the mesh. The at-rest promise is used by nothing the door computes, and the mesh need not be the body's: the tour tessellates the unfinished sb.body.
- The Display text has runs of 18 spaces mid-sentence in all three arms (a lost line continuation; the bytes of solid.rs lines 26, 31, 43).
- "a body thinner than δ meshes so, and a finer δ is the lever" is false for an Unresolved caused by a missing patch (a shell with no triangles), and the doc names that case.
6 HELD by inspection, with a NOTE. Moving finish up changes only which panic fires first; every tour body was finished before too. CI demos is green on this head. The tour tessellates sb.body and finishes a clone. A user would finish, then tessellate the at-rest body (style).
7 HELD on my count.
- sweep: ALL 651 meshing tests (68 modules) with tessellate patched to log check_mesh and check_shell_signs on every Ok: 3,761 meshes, 0 refused, 24 open (above).
- export_acceptance plus scripts/check_admesh.sh: 13 files, 0 reversed, rc 0.
- stl and mesh new rows green.
- The tour's local admesh: NOT run (CI demos green; nightly owns admesh).
8 FALSIFIED (MAJOR, sent earlier). Rod (r 1, z 0..1) ∖ 16-gon prism (circumradius 0.99, z 0.01..0.99):
- δ 1e9 to 0.1: refused Inverted, outer:true, on the cavity; admesh reverses 88/88.
- δ ≤ 0.03: passes, and admesh reverses 0.
- 32-gon@0.995: refused at δ ≥ 0.1. 64-gon@0.999: refused at δ ≥ 0.03.
For that user the right answer is to refuse, and the finer-δ lever is true. The shell's role in the text is wrong.
9 HELD as written: they are pinned as today's arithmetic, not as a contract (Inverted, volume < -0.03, δ ≥ 0.1, sign −1, in both the split_rulings row and the stl door row). When PR 7573 makes them positive, both go red: "every shell has an inside, where one was to have none" and "has an inside, got …". That names the cell, but reads as a regression where it is an improvement.
10 CORRECTED. The 7 new rows plus the 2 changed ones are green. Mine:
- allowance halved: SURVIVES all;
- anchor at origin: SURVIVES all (no far-body row);
- roles by first shell of the solid: red, the void row only.
The PR's eleven mutants: not re-run (time); their rows are consistent with them by reading. The bodies are as named. The door rows hand the unsplit at-rest ball the split ball's mesh (disclosed); rod∖prism is a real at-rest cell to replace it.
