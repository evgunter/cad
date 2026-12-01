# Second review: PR 7931, `oneround/whole-face-verdicts`, frozen at `d52c143ab389fa4cc27b5d8f3a3ffb5c12f97a3f`

A reviewer lane of the ONEROUND program. This is a full review of the whole unit on the fix pass's head: the rulings, the twelve claims and the style lane.

- The unit's change is the head against its merge base `ec12a5dfeff58e44d23a49a14dc1e4996c6e89a0`: 46 files, +2528 −390, of which 30 files under `crates/` and `scripts/` at +1773 −390. I re-took both counts with `git diff --shortstat` and they match the brief.
- "Base" below is that merge base, built in a worktree and a target directory of its own.
- Probes, the meter, the mutant scripts and their outputs are under `analysis/oneround/whole-face-verdicts/review2/` on `oneround/whole-face-verdicts-review-2`. None is wired into a crate.
- No helper agent was used.
- One commit of mine on the review branch (`1b85e926c`) carries the wrong author identity (`reviewer <evgunter@gmail.com>`, which I typed by hand). The repository's rule is no history rewrite, so it stands; later commits use the checkout's configured identity.

## Verdict: APPROVE-WITH-FIXES

The type work holds on the fix pass's head. Each whole-face type has one mint, I found no other way to build either, the apex graze is back on the base's lever under a type of its own, and every outcome I compared between base and head is the same.

The one MAJOR is not in the diff. It is the reader the brief asked for above all: the boolean's operand gate treats two faces as one plane on a verdict read over the edge between them, and refuses a valid finished body. The unit lists that reader as "refusals; no face kept or dropped" and does not read its lever. It needs a row, a pinned outcome and a corrected table line here; its repair is not this unit's, and it is evidence for the owner's question about the three sentences (see that section).

The fixes owed by the diff itself are MINOR: a roster entry for a new decision name (MINOR-1), an overstated doc on the new apex type (MINOR-2), rows for three surviving mutants (MINOR-3), a sentence on the m-1 row's fixture (MINOR-4), a fifth coupled site (MINOR-5) and the gate's table line, row and pin (MINOR-6).

## What I executed and what I only read

Executed on the frozen head `d52c143ab` in a clean checkout, unless a row says "probe worktree" (the head plus my probe files and an inert meter in geom-brep) or "base". A 4-core box, debug builds, one target directory per worktree.

| What | Where | Result |
|---|---|---|
| `python3 scripts/ci-filter.py --base ec12a5dfef` | head | `TIER=all`, reason `analysis/oneround/whole-face-verdicts/meter.patch`; `EPS_EXTRA=all()`. The author's statement holds |
| `cargo fmt --all --check`, and in `benches/` | head | clean |
| `python3 scripts/work.py lint` | head | 0 problems |
| the lint job's script steps: `dual-review-log.py`, `slow_set.py`, `check-slow-set-names.py`, `check-fast-set-times.py`, `fast_set_alone.py`, `fast-set-drift.py` (each `--selftest`), `payload-rung-sweep.py --check`, `check-python-lint.py` | head | each exit 0 |
| `GATE_BASE=ec12a5dfef… scripts/run-gates.sh` | head | exit 0; 69 gates (NOTE-1) |
| the clippy block as `ci.yml` spells it, tier `all`, under `bash --noprofile --norc -eo pipefail` | head | exit 0; both invocations clean, `conic_centre_census OK: 200 production reads … (18 crates checked)` |
| `scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit` | head | `doc-gate OK`, exit 0 |
| `cargo nextest run --profile ci --workspace`, ε 1e-9 | head | 18,633 passed, 0 failed |
| the same at ε 1e-12 | head | 18,632 passed, 1 failed: sweep's `a_cylinder_wall_through_a_prism_corner_meshes_at_a_coarse_delta`, which I ran on the merge base at 1e-12 and it is red there too |
| the same at ε 1e-6 | head | 18,633 passed, 0 failed |
| the recourse rosters of topo, editor-core and sweep (slow set, `--ignore-default-filter`) | head | 13 rows, 12 passed; topo's is red on `edge_join_far_a_turn_on`, and red on the merge base on the same name |
| the roster's violations alone, past that name (a probe row added to `recourse_roster.rs`) | base and probe worktree | base 26, head 27 (MINOR-1) |
| `cargo test --doc -p topo` | head | 50 passed, 2 failed: `boolean_reduce`'s two examples (lines 6662 and 6687). On the merge base: 43 passed, the same 2 failed. The seven the head adds are the compile-fail rows |
| the new rows' cost, by `scripts/check-fast-set-times.py`'s alone re-run | head | NOTE-8 |
| the seven compile-fail snippets and a positive control, as a crate of their own | probe worktree's sources | E0308 ×5, E0451 ×2, one error each; the control compiles |
| my meter (one line per `normal_alignment` reading and per `pair_door_reading`), topo's whole `ci` profile at ε 1e-9 | base and probe worktree | C2 and C7 below |
| 11 mutants, each against topo's whole `ci` profile | probe worktree | 8 killed, 3 survive (table below) |
| my probes through the public split, extrude and union doors: 104 cylinder poses, 104 long-ruling poses, 158 poses round the oblique cone's rim, 16 hinged-wall bodies | base and probe worktree, ε 1e-9; the hinged walls also at 1e-12 on the head | base and head identical line for line |
| the unit's two sweep apex rows (56 poses) | base, ε 1e-9 | pass: head equals base on every pose at 1e-9. Not run on the base at 1e-12 |

**Not run:** the python suite, the viewer toolkit, topo's release row, k-lint, the interval-backend rows, mesh's budget suite, the stl and step-export jobs' own steps, wasm32, the two demos' clippy, the workflow lint (actionlint, shellcheck), and the slow-set rows the diff's added lines select (I ran the three rosters and one slow row only). My meter was taken over topo alone: sweep's, editor-core's and step-import's readings were not re-taken, so on those crates "no reading moves" rests on the first head's meter and on the suites passing. Hosted CI at my last read: `change filter` and the interval backend crate's job had completed, successfully; the lint job, both test shards and the rest were queued or running, so my own runs are the evidence.

**Only read:** `merge_faces`, `vtxfac::held_reads`, `census`, `holdings`, `one_record`, `editor-core/coincide/replay.rs`, the sibling branch's diff, PR 7948's README text, and everything this report marks ONLY READ or BY-INSPECTION.

A slow-set row I met on the way and did not chase: `topo::all review_cleave_nurbs_lane::a_disjoint_union_with_the_m7_8_cube_grafts_its_carriers` is red on the head and red on the merge base ("the unminted M7-8 cube is not a finished body"). I did not look for its row.

## The one thing asked above all: a whole-face act on a verdict read over something else

### MAJOR-1. The operand gate reads "these two faces are one plane" over the edge between them, and refuses a valid finished body whose two faces stand 50ε to 500ε apart. Beside the diff, not introduced by it. DEMONSTRATED, sure.

`crates/topo/src/boolean/reduce.rs:755-848` (`gate_maximal_faces`). For each edge with two plane faces it builds "the ball about the edge's start that holds all of it" (`reduce.rs:798-819`) and hands that extent to `geom_brep::oriented_plane_eq`. A Zero there is `BooleanError::NonMaximalFaces` ("a pair the producing op should have merged"); in band it is `CoplanarNeighbours` or the plane rung's escalation.

The verdict is used over the two faces (it says they are one face that was left unmerged). Its lever is the length of the edge they share. A turn of one face against the other about that edge displaces a face by the turn times its depth away from the edge, which the edge's own length says nothing about.

The body is the owner's case built as a solid. Probe `review2_two_walls_hinged_on_a_short_edge_through_the_doors` (`review2/review2_wfv_probes.rs`), through the public doors only: a profile `(0,0) (100,δ) (200,0) (200,50) (0,50)` with `δ = k·ε·50`, extruded by `sweep::extrude`, finished, then united with a brick 100 away so that only the operand gates run. The two walls under the mid-side vertex are each 100 long, turn `k·ε` about the edge they share, and stand `100·k·ε` apart at their far ends. At ε = 1e-9:

| k | walls apart at their far ends | extruded 1 high (shared edge 1 long) | extruded 100 high (shared edge 100 long) |
|---|---|---|---|
| 0 | 0 | 6 faces (the walls are one), union answers | 6 faces, union answers |
| 0.05 | 5ε | the profile refuses (in band) | the profile refuses |
| ±0.5 | 50ε | 7 faces, **finished**; **`NonMaximalFaces { edge 7 }`** | 7 faces, finished; union answers |
| 0.9 | 90ε | 7 faces, finished; **`NonMaximalFaces`** | union answers |
| 2 | 200ε | 7 faces, finished; **`Escalated { Neighbours(Parallel) }`** (in band at 2ε) | union answers |
| 5 | 500ε | 7 faces, finished; **`Escalated { Neighbours(Parallel) }`** (in band at 5ε) | union answers |
| 50 | 5000ε | union answers | union answers |

On every finished row the face-pair door (`carrier_pair_decided`, over the ball of both faces) reads every pair of the body's faces apart: the probe prints the pairs it does not, and the list is empty. So:

- the finish keeps the two walls as two faces, and the merge (which reads the pair's ball) would not merge them;
- the door this unit calls the one mint reads them apart;
- the operand gate reads them one plane and refuses the body as un-merged.

No door can repair that body: there is nothing to merge. Whether a valid body is a legal boolean operand turns on how tall it was extruded, not on its faces. Output: `review2/out/hinged-walls-real-doors-head-1e-9.txt`.

The gate is the base's line for line (`git diff ec12a5dfef d52c143ab3 -- crates/topo/src/boolean/reduce.rs` is empty). I did run it on the base in the end, with the door read through the base's type: the 16 lines are identical to the head's (`review2/out/sweep-probes-base-1e-9.txt`). At ε 1e-12 the head's 16 lines are the same again, the probe's lengths being spelled in ε.

Why it belongs in this review. The PR's table has the line "`reduce::gate_maximal_faces`; `mod`'s `all_on` refusal | refuse | refusals; no face kept or dropped". The reason given is true of what the function writes and says nothing of what it reads. A wrong refusal is one of the three outcomes the brief names. No row of the unit meets it: the worked-case fixture bends the side in by 1/100 "so that the two walls under it are two faces and the slab a finished body" (`parallel_face_rows.rs:20-21`), which turns the walls 2·10⁻² against each other, far outside the gate's band.

The in-crate probe (`review2_gate_probe.rs`) shows the same reading on the `prism` fixture, with the gate called directly and the door beside it (`APART`, margin 5.0e-8 at k = 0.5). There the body is not finished, for a reason that is the fixture's: `test_support_fixtures::describe_as_intersections` (`test_support_fixtures.rs:914-918`) classifies each edge's dihedral at the edge's own chord and leaves a "smooth" one as scaffolding. That is test support, not a kernel reader, and I do not count it.

### The other readers I followed, and what each does

| Reader | Verdict it acts on | Read over | Used over | What I found |
|---|---|---|---|---|
| `reduce::gate_maximal_faces` | two planes are one | the shared edge | both faces | MAJOR-1 |
| `merge_faces::Body::faces_continue` (`merge_faces.rs:2529-2566`) and `carriers_continue` | a bare `CarrierRelation` | the pair's ball (`pair_reach`), or the door | both faces (it moves them onto one record) | read at the right extent, with no type. The author's reason holds and the row is filed. ONLY READ |
| `reduce::parents_distinct_from` (`reduce.rs:4836-4862`) | the door's `Distinct` | the ball of both whole faces | one edge of one of them (it licenses an arc on the other's carrier) | the mirror case, NOTE-3 |
| `vtxfac::one_carrier` in `held_reads` (`vtxfac.rs:3025-3063`, `3339-3368`) | a bare bool Zero | a ball of the pierce's shortest arm | passes a whole face over as "their sibling" | as the author says, seen and not touched; no body built. ONLY READ |
| `census` (`census.rs:6728-6760`, `6904-6911`, `12376-12384`, the three readers) | the door's verdict, turned back into a relation | the pair's ball | findings | on `Apart` each one `continue`s, so a pair the door reads apart is no finding. With M-2 that is a silent pass, not a refusal. ONLY READ |
| `rules::wall_graze` and rule (a)'s `Clear` | the split's oblique | the face's reach from below | sends an On entry across, and the join cuts there | acts on the definite sign beyond refusing, NOTE-2 |
| `fan::meeting`, `recl::require_same`, `vtxfac::read_vertex_on_face`, `tables::*`, `shell_witness::*` | `SameCarrier` | the door | the pair | take the type; no other source. ONLY READ |
| `sectors::tangent_lump` | `LumpPosture` | the corner's arm | one sector's codes | a neighbourhood act on a neighbourhood type; no route to the three whole-face table functions. ONLY READ, and the compile-fail rows hold |

## The three sentences

Asked: are the three sentences PR 7634 adds sound as written, as far as this unit exercises them, and where could I not tell.

1. **"A length that places or sizes geometry is a read of that geometry, not of a lever."** The unit does not exercise it beyond its fixtures. Could not tell.
2. **"A verdict on the turn between two directions out of one point … when used over the part where both run, is levered at the lesser of the two extents' far distances … A verdict used over more or less reads the extent it is used over."**
   - *The Zero, used over a face, read at the face's far distance from above.* Sound, and the unit builds exactly this for both lanes. One thing the sentence does not say and the split relies on: the split proves "in the plane" as two Zeros, the vertex's own offset (in the band, with no lever) and the tilt at the face's reach, and never as one sum. A face can so stand up to 2ε off the plane and be read in it. The boolean's door does sum them (`coincident_over_extent`). I found no wrong answer from this: every vertex of the face is classed by its own offset, so a far vertex past ε refuses. BY-INSPECTION, likely.
   - *The definite sign.* Not sound for a face as written, which is the first review's M-2 and PR 7948's subject. The unit claims only the Zero (see "Held to the Zero" below).
   - *"The extent it is used over" has to name the direction of the turn as well as the extent.* MAJOR-1 is this in its plainest form: the gate reads an extent (the edge) that the two faces do share, at the right point, and the sentence as written does not obviously forbid it, since "the part where both run" includes that edge. What makes the reading wrong is that the turn is about the edge, so the edge's length is no arm of it at all. The sentence is sound only if "used over the two faces" is read as it should be; a reader can satisfy its words with the edge. Where the sentence is exercised by this unit's own mints it holds.
   - *A direction drawn between them* (the divider). The corner's reading there is levered at the corner's arm and is used only at the corner by everything I followed, except the apex divider under `RulingGraze` (MINOR-2).
3. **"A record whose verdicts all read from one point over one extent may hold that extent's lever, read from below and from above; a record whose verdicts read from different points, or are used over different extents, holds its region, not a lever."** `FaceReach` is such a record (one vertex, one face, both sides) and is built only by `FaceReach::from_vertex`. `SameCarrier`, `PairVerdict` and `VerifiedGlue::one_carrier` hold no lever. The glue re-reads a verdict over the larger ball when it moves more faces than the pair's (`glue.rs:187-203`), which is the second sentence's "used over more"; no row in topo's `ci` profile pins that it does (MINOR-3). Sound as far as exercised.

Where I could not tell: whether the face's far distance from above is from above for every face kind with an unshown or poisoned cover (I read `face_reach_from` and `ExtentBall::of_cover_from`: a missing cover is a poison ball, which escalates; I ran nothing on it); and whether a circle arc's cover is exactly the arc, on which `edge_reach_bounds` rests its "exact" from-below reach (`geom-brep/src/extent.rs:797-804`; ONLY READ).

## The rulings: carried out, right, and did the fix mint a fresh instance

| Ruling | Carried out | Right | Fresh instance |
|---|---|---|---|
| **M-1** apex graze back to the reach it is used over, under a type of its own | yes. `rules::RulingGraze`, made only in `apex_reading` (`rules.rs:404`), levered at `bound.reach.lever()`, which is the base's line | yes, by outcome: the unit's two sweep apex rows pass on the base at 1e-9 (I copied the file into the base worktree), so head equals base on all 56 poses there; I did not run them on the base at 1e-12. My own 104 long-ruling poses are identical on base and head | **yes, a small one: MINOR-2.** The type's doc says "at that ruling's reach"; for a ruling the star cut the corner at, the reach is the corner's arm |
| **M-2** claim only the Zero; say what each mint reads; pin today's outcomes | yes. Both module docs and the body say it and name the row; the two rows run and pass at each ε I ran | yes | no. Two consumers act on the definite sign beyond refusing and one outcome of that is not pinned (NOTE-2) |
| **m-6** the worked-case row asserts the verdict | yes; the row is renamed and asserts Zero at the corner's arm and oblique through the door; the refusal is filed under `work/splitdoor/` | yes | no |
| **m-1** rows that kill M1, M3, M6 | yes. I re-ran all three against topo's whole `ci` profile: each is red on `a_tilt_within_the_band_at_one_reach_and_past_it_at_the_other_refuses` and on nothing else | the row does what is asked | **the row's body is not a finished body (MINOR-4)** |
| **m-2** stop saying the codes are checked | yes, in the body. I compiled the seven snippets as a crate of their own: E0308 ×5, E0451 ×2, one error each, and a positive control with the right types compiles | yes | no |
| **m-3** state the coupling | four names stated | **incomplete: MINOR-5**, a fifth site | n/a |
| **m-4** | struck | yes | no |
| **m-5** read the one home; refuse typed | yes: one fold, two doors, `SplitReduceError::FaceReachUnread` | the second door is argued and I accept the argument (a null edge holds no point of the face) | **yes: MINOR-3.** Neither the difference between the two doors nor the typed lone-vertex refusal is pinned: both mutants survive |
| **m-7** two faces over two reaches | yes (a 1 × 2 × 3 brick's two walls) | yes; the corner-lever mutant reds it | no |
| **n-4**, **S-4** | yes: the merge is in the split table; the trait and the witness are gone (`rg OneCarrierVerdict\|DecidedBy` finds nothing) and `one_record.rs` and `merge_faces.rs` are untouched by the diff | yes | no |

## The twelve claims

**C1. Two types, each with one mint.** Holds. `SameCarrier { … }` is written in `carrier_pair/verdict.rs` only: in `read`, in `carried` and in the `#[cfg(test)]` `fixture`. `ParallelFace { … }` is written once, in `face_alignment`. `FaceReach { … }` once, in `from_vertex`. `RulingGraze(…)` once, in `apex_reading`. No `Default`, `From`, public field, trait object or `transmute` (the crate forbids `unsafe`). Both verdicts are `Copy`, so one pair's verdict can be handed to an actor on another pair, and `face_alignment` takes a `FaceReach` and an outward normal that nothing ties to one face and vertex; the first is the next unit's stated subject, the second is S-9. Two types and not one: earned, for the reasons given. The ladder cannot hand `read` a one-carrier verdict holding `Distinct` (I read every producer: `carrier_eq.rs:543`, `613`, `1049`, `plane_eq.rs:176-200`), so the new `unreachable!` at `verdict.rs:181` is one.

**C2. The lever each mint reads.** Split: from above for the Zero, from below for the definite sign, and the straddle refuses; mutants M1, M3, M6 and my MD (the Zero read at the lower reach) are each red. "From below" is the farthest boundary edge's reach, each edge's from below, which is a lower bound on the face's far distance for every kind because every such point is a point of the face. On a finished plane, cylinder or cone face it is also close to tight, since tier 3 requires a chart singularity to be a vertex (MINOR-4 has the evidence). `wall_graze`'s clear reading from below: right in direction (the README's lever bullet owes a definite sign the bound from below), and subject to M-2 like every definite sign here. Boolean, "lever unchanged": confirmed by measurement for topo. Over topo's whole `ci` profile the base makes 33,553 pair-door readings (12,577 distinct by carriers, extent ball and outcome). Every one occurs on the head with the same ball, the same outcome and the same count; the head makes 266 more (167 distinct), which are the unit's new rows. `review2/out/meter-topo-ci-base-vs-head.txt`. Not taken for sweep, editor-core or step-import.

**C3. The actors.** The list of functions that take the types is right. Its completeness fails on one reader's lever (MAJOR-1). Sweep by shape: every call of `oriented_plane_eq`, `carrier_eq` and `carrier_eq_reading` in `crates/topo/src` outside rows is in `merge_faces.rs:2565`, `vtxfac.rs:3352` and `reduce.rs:821`; every production reader of `carrier_pair_relation` is `merge_faces.rs:2592`, `holdings.rs:156`, `reduce.rs:4850` and the planar door at `carrier_pair.rs:59`. sweep, step-import and editor-core reach a one-plane verdict only through the pair door or `one_record_across`. What my sweep could not match: a verdict carried as a `bool` or as surface-key equality after the one-record act.

**C4. Not converted.** Each reason is true of the code. `faces_continue` reads the pair's ball, so leaving it leaves a bare relation and not a neighbourhood verdict. The gate is the one whose stated reason ("refuses") does not cover what the brief asked.

**C5. `tangent_lump`.** Holds. `LumpPosture::of` runs one way; `eq15_3_lump`, `lump_keeps_one` and `surviving_copy` take `SameCarrier` only; `GlueClass::carrier_relation` is `#[cfg(test)]` (`contact.rs:98`), and what still reads it is `#[cfg(test)]` too.

**C6. The apex graze, as the ruling left it.** A verdict over the ruling at the bound's reach. Is there a valid body the base splits and the head refuses? **None found.** What I built: the unit's own cone and pit, split through the apex tangent along the long ruling (about 100 long, no edge, a divider of the star) as well as the short one, turned `c·ε` along and about it, c ∈ {0, ±0.05, ±0.2, ±0.5, ±0.9, ±2, ±12}, both normals, 52 poses a body at 1e-9; a cylinder 100 long grazed along its seam from either end, 104 poses; the 158 poses round the oblique cone's rim; and the unit's own 56 apex poses, which pass unchanged on the base. Base and head are identical line for line on all of them. No pose answers on one and refuses on the other. The long-ruling poses that answer are right: turned away the cone lies whole on its side, turned in by 12ε it is two pieces, and between it refuses.

**C7. "No suite reading moves."** Re-taken my own way for topo only, with a meter in geom-brep that both worktrees share. The base makes 6,801 readings of `split_sector_coplanar` (6,501 oblique, 300 parallel); the head makes each of them again at the upper reach, and a second at the lower reach for each oblique one. Seven distinct readings are the base's alone, and all seven are the two unit tests the diff rewrote (`reading(…, 3.0, …)` and `reading(…, 1.0, …)` with fixture arms). No lower-reach reading of a base decision is in the band or Zero, so no decision of topo's `ci` profile moves. The apex lever is the base's line again, so nothing there can move. Sites no suite reaches, by lane: the straddle refusal on a finished face (MINOR-4); the lone-vertex refusal (MINOR-3); and, on the boolean lane, any row whose outcome turns on the glue's re-read over moved faces (MINOR-3). The gap on a real face: NOTE-5.

**C8. The rows and the mutants.** The bent slab still poses the owner's case: the bend puts the two edges' far ends 0.005ε off the hinge plane, the corner is still wider than a half-turn and still cut at a divider, and the row asserts both. The boolean row shows the door's verdict as well as the refusals. Is a refusal right there? The tool's whole bottom lies within 0.25ε of the slab's top, so the pose has an answer the kernel does not give; the row pins a refusal of it under a title that reads as correct behaviour. That is the same shape as m-6 and wants the same sentence (NOTE-4). The mirror case has a reader (NOTE-3). Mutants: table below.

**C9. Seven compile-fail rows.** Each fails for its stated reason and no other, compiled outside rustdoc. The guarantee for the crate-private actors is true by the sweep under C1 and counted by no gate, as the body now says.

**C10.** `all_on` has one reader (`boolean/mod.rs:7575`) and its doc is true. Two vertices of one face can read rule (a) differently only when one is in the band: the reach from below at one vertex is at most twice the reach from above at another, so a Zero at one and an oblique at the other needs K ≤ 2, and the run's K is 10 (`CAD_AMBIGUITY_K` admits any K > 1, so the argument is K's, not the code's). The apex-divider sentence: ONLY READ, unsure.

**C11. The coupling.** Four names are stated. A fifth site: MINOR-5.

**C12. What ran.** Table above. A red I call main's is shown red on the merge base: the sweep row at 1e-12, topo's roster, and the one slow row.

## Held to the Zero

Does any doc, table, type name or row still say an `Oblique` or an `Apart` is true of the face? The two module docs and the body are careful. What remains:

- `FaceAlignment::Oblique`'s doc: "Definitely not parallel" (`parallel_face.rs:114-116`); `WallReading::Clear`: "A face read definitely not parallel to the plane" (`rules.rs:456-457`); the comment "Definitely not coplanar: rule (a) is silent" (`rules.rs:340`). Each is true of the two normals at that lever and reads as a statement about the face. NOTE.
- `PairVerdict::Apart`: "Two carriers of one kind: the reading that decided them apart", and `PairVerdict::relation` returns `Distinct` for it (`verdict.rs:105-121`). The module doc carries the caveat; the variant does not. NOTE.
- `scripts/gates/cover-kind-match.readers`, the new line: "which levers the split's coplanarity sine where it claims a definite sign". NOTE.

Does any consumer act on one beyond refusing? Yes, in both lanes: see the readers' table and NOTE-2, NOTE-3.

## MINOR

### MINOR-1. The diff adds a decision name in a `const` that topo's recourse roster does not declare. DEMONSTRATED, sure.

`splitting/parallel_face.rs:38` and `:42` add `COPLANAR` and `COPLANAR_STRADDLE`; the base spelled `"split_sector_coplanar"` as a literal at each `normal_alignment` call. `crates/topo/tests/recourse_roster.rs` reads a name "out of a carrier declared in `CARRIERS`: a `const` the name is spelled in", and says a site whose name is a `const` the file does not declare is a red row (its header, lines 12-19). `rg COPLANAR crates/topo/tests/recourse_roster.rs` finds nothing, and the diff does not touch that file. The row is in the slow set and the author did not run it ("red on main … it stops before this diff's names"). I added a row to that file that prints `roster_violations` alone, past the door check that reds first: the base prints 26 violations and the head 27, and the one line the head adds is "a site names the const `COPLANAR_STRADDLE`, not declared a carrier: splitting/parallel_face.rs: COPLANAR_STRADDLE" (`review2/out/roster-violations-*.txt`). `COPLANAR` itself is not flagged, since `normal_alignment` is not a site the census reads. The roster is red on main for 26 reasons of its own, so this one would surface only when those are cleared; it is still the diff's.

### MINOR-2. `RulingGraze` says "at that ruling's reach"; for a ruling the star cut the corner at, the reach is the corner's arm. The fix for M-1 mints a small instance of what the unit closes. BY-INSPECTION, sure of the code, likely of the reading.

`rules.rs:411-418` documents the type as "a cone's outward normal along a ruling out of its apex, parallel to the split plane's at that ruling's reach", and `apex_reading`'s doc (`rules.rs:367-386`) says the bounds it reads are "an edge, or a ruling the star cut the corner at". For an edge, `bound.reach` is the edge's. For a cut ruling it is `BoundSupport::straight_bisector(s.arm)` (`star/walk.rs:289`, `:365-370`, `bound_side.rs:174-181`): the sector's arm, the lesser of its two edges' reaches. On the unit's own sweep fixtures the ruling opposite the seam is about 100 long in the face, is no edge, and is read at 1.

So a graze along a cut ruling is a corner's neighbourhood Zero under a type whose doc says it is a verdict over the ruling, and its consumers (`KnifeEdge`, `wall_graze`) do not ask which kind of bound made it. The ruling on M-1 rests on "the ruling, which is a real edge"; that covers half of what `apex_reading` reads. Behaviour is the base's, and my long-ruling probe (52 poses a body) found no wrong answer, so this is the doc's and the type's claim, not an outcome.

### MINOR-3. Three mutants survive topo's whole `ci` profile: the plain boundary door passing scaffolding over, a lone-vertex loop passed over, and the glue never re-reading a verdict over the faces it moves. DEMONSTRATED (the survival), sure.

- **ML**, `cover.rs:480`: `None if past_scaffolding` made `None if true`, so `boundary_reach_below` is `boundary_reach_below_past_scaffolding`. 4,354 passed. The fix pass split one door into two that "differ in one arm", and the body says what stops a caller taking the wrong one is "nothing in the types" and a table line. Nothing in topo's `ci` profile reads the plain door's refusal either: `rg 'BoundaryReachUnread::(Uncertified|NoEdge|StaleFace)'` finds no row in any crate.
- **MM**, `cover.rs:477`: a lone-vertex loop filtered out of the fold. 4,354 passed. The ruling asked that a lone-vertex loop "refuses typed as that door does"; the refusal exists and no row reaches it. The only test that names `FaceReachUnread` is editor-core's roster, which builds the error value by hand. The author says so for suite bodies (a planted panic, 0 hits); `test_support_fixtures::box_with_a_lone_ring` (a box whose top face holds a ring that is one vertex) looks like a body that would reach it; I did not try it.
- **MG**, `glue.rs:188`: the condition made always true, so the pair's first verdict (read over the two faces) is used whatever the glue moves. 4,354 passed, `a_verdict_moves_only_the_faces_it_read`'s rows among them. This is the base's logic and the diff only retyped it; it is here because it is the boolean lane's one use of "a verdict used over more reads the extent it is used over", and the PR's table says the mint reads "the ball of both faces (and every face the glue moves)". I also ran MG against about 1,200 slow-set rows of topo (names matching glue, moved, verdict, carrier, census, split and a few more) until one ran past 600 s and I stopped it: one row was red, and it is red without the mutant on head and base alike. The stale-build accident under "Mutants" shows what MG changes: in `verbs_f7_r2_probes` the door is asked 12 fewer times, over the larger ball, and all three rows pass.

### MINOR-4. The one row that kills four of the split mint's mutants is built on a body no door can finish, and its doc does not say so. On a finished face the straddle refusal it pins was not reached by anything I built. DEMONSTRATED (the fixture), sure; the reach of the straddle, unsure.

`parallel_face_rows.rs:94-149` reads `test_support_fixtures::cone_cap(atan 0.01, 100)` from a rim vertex: the boundary reaches 2 and the cover 100. My probe `review2_seamless_cone_near_tangent_at_a_rim_vertex` hands that body to the finish:

`NotFinished { findings: [ChartSingularityNotAVertex { face, point: Apex, lies: Interior }, JoinableVertexAtRest ×2] }`.

A finished cone face holds its apex as a vertex, so its boundary reaches the apex and the two reaches are close. The split takes no sphere face at all (`Reduce(CurvedBooleanUnsupported { kind: Sphere })` on a ball, my probe). So the ratio of 50 the row needs is a property of an unfinishable fixture.

What the meter shows on finished faces:

- the suites, by the author's first-head meter: below / above ≥ 0.967;
- the unit's own oblique cone, by mine: its elliptic cap reads 100.005 from below and 110.37 from above from the seam's rim vertex, a ratio of 0.906; its cone face and the long cylinder's wall read one value from both sides.

`split_sector_coplanar_straddle` needs a Zero at the lower reach and a definite sign at the upper, which is a ratio under 1/K = 0.1 at the run's K. Nothing I measured on a finished face comes near it, so the new refusal row is, as far as I can show, reachable only through the fixture. That does not make the row wrong: a looser cover would reach it. It makes the row's premise worth a sentence, and the gap that finished faces do have is the in-band one, which goes out as `SliverSector` on the old name (NOTE-5).

### MINOR-5. C11's coupling has a fifth site: the fold under the new lower reach. BY-INSPECTION, likely.

`cover::reach_below` (`cover.rs:469-486`) reads `cover::edge_reach_bounds(body, edge, pivot)` and takes `.below()`. `oneround/sector-departure` rewrites that function: it becomes `departure_reach(body, e, pivot).map(geom_brep::EdgeReach::bounds)`, over a new `geom_brep::EdgeReach::of_edge`, and `departure_reach`'s doc reads "`e`'s reach from `pivot`, one of its vertices". This unit calls it with a pivot that is a vertex of the face and of at most two of the edges it folds over. The signature survives, so the merge compiles; what the fold reads from below for an edge the pivot is not on is then the sibling's new code, and that is the lever of every definite sign this unit's split mint claims. The body lists `Bound::real`, `Bound::reach`, `Bound::dir` and `Sector::arm` only.

### MINOR-6. The table's line for the operand gate, and a row for it.

The fix this unit owes for MAJOR-1: the gate's line in the PR's list says what it reads (the shared edge's ball) and not only that it refuses; a row is filed with the body above; and the outcome is pinned as a row that cites it, as M-2's were, so its repair turns the pin red.

## NOTE

- **NOTE-1. 69 gates, not 70.** `GATE_BASE=<merge base> scripts/run-gates.sh` exits 0. It runs 69 gate scripts (69 timing lines; `scripts/gates/` holds 69 `*.sh` besides `lib.sh`) and prints 70 lines carrying "OK". The author's "70 gates OK" looks like a count of those lines. Sure.
- **NOTE-2. Rule (a)'s oblique is acted on, and one outcome of that is the join's invariant arm.** `wall_graze` sends an On entry across on `Clear` (`rules.rs:636`), and the module doc calls that "a safety default … it mints the null edge, and the join cuts there". A cylinder of radius 1 and length 100, split through an end of its seam by a plane that holds the seam and is turned 0.2ε or 0.5ε about it, stands within about 2·c·ε of the plane over the whole wall and returns `Join(SectionInvariant { what: "tangent section chord endpoints coincide along the ruling" })`, on base and head alike (`review2/out/cylinder-*.txt`). That is M-2 on a curved wall; the unit's two pinned rows cover the plane face only. DEMONSTRATED, sure; pre-existing.
- **NOTE-3. The mirror case has a reader.** `reduce::parents_distinct_from` (`reduce.rs:4836-4862`) takes the pair door's `Distinct`, read over the ball of two whole faces, and on it licenses an edge of one as an arc on the other's carrier (`reduce.rs:3100`, `3677`): a definite sign used inside a smaller region than it was read over. The unit's own boolean row is a pose where it would matter: the tool's bottom lies within 0.25ε of the slab's top over its whole footprint and the door reads the pair apart. The body lists the function as "certify, check, route: read-only" and says of the mirror case "no reader in my fence does it". I did not show that the row's ops reach that line, and they refuse. BY-INSPECTION, likely.
- **NOTE-4. The boolean worked-case row pins a refusal of a pose that has an answer.** `tests/a_face_a_hundred_deep_is_not_one_carrier_with_a_plane_its_corner_reads_flat.rs`. The door's `Apart` is right (the slab's far side is 50ε off the tool's plane) and the row asserts it. The five refusals it also asserts are of a tool resting on the slab to within 0.25ε. The file's doc presents them as the outcome; m-6's ruling asked the split row to stop doing exactly that. Likely.
- **NOTE-5. The gap between the two reaches on a finished face.** The first head's meter found the lower reach within 3.4% of the upper across the suites. Mine finds a finished face at 9.4%: the elliptic cap of the unit's oblique cone, 100.005 from below and 110.37 from above from the seam's rim vertex. Between those the head reads a tilt past the band at the upper reach and in it at the lower, and refuses (`SliverSector`, the door's in-band arm) where the base read oblique. I tried to stand a split in that window (the cap's own plane turned `c·ε` about the ellipse's minor direction, c from 0.085 to 0.12, 38 poses): every one refuses on the cone face first, on base and head alike, so I did not show what the head does there through the door, only by reading `face_alignment`. In topo's `ci` profile no decision sits in the gap: of the base's 6,801 readings of the row, none has a lower-reach reading on the head that is not oblique (the 23 such readings on the head all carry the arms of the unit's new rows). Stated negative; unsure whether a valid body the base splits is refused in the window, since I built none that reaches it.
- **NOTE-6. Two vertices of one face.** They cannot read rule (a) apart silently at K > 2 (C10 above). `CAD_AMBIGUITY_K` admits any K > 1. By-inspection, sure of the arithmetic.
- **NOTE-7. `face_extent`'s doc and the new door disagree about scaffolding.** `face_reach.rs:23-26` says a face "whose boundary holds an edge with no cover (null scaffolding among them)" is refused; `cover::face_reach_from`'s doc says it "reads no null scaffolding as a bound"; and the fix pass added a door because the split reads faces that hold null edges. One of the two older sentences is stale. Pre-existing; the unit's new door is where a reader meets it. Likely.
- **NOTE-8. The new rows' cost.** In the workspace run the two sweep apex rows read 0.351 s and 0.324 s; re-run alone by `check-fast-set-times.py` (on a box also building) they read 0.180 s and 0.148 s, under the 0.25 s bar for an added row. Judged against the bar on this box, not a hosted runner.

## Mutants

Each ran against topo's whole `ci` profile at ε 1e-9 in the probe worktree (4,354 tests: the head's 4,352 and my two in-crate probes). "Killed" names the rows that went red. Judged against: a mutant in the unsound direction should be red on a row whose name says why.

| Mutant | Where | Result |
|---|---|---|
| M1 (first review's): the two reaches swapped | `parallel_face.rs:75` | killed: `a_tilt_within_the_band_at_one_reach_and_past_it_at_the_other_refuses` |
| M3 (first review's): a straddle served as its Zero | `parallel_face.rs:193` | killed: the same row |
| M6 (first review's): the definite sign read from above only | `parallel_face.rs:189` | killed: the same row |
| MD (mine): the Zero read at the reach from below | `parallel_face.rs:75` | killed: the same row |
| MA (the author's claim): both reaches the shortest boundary edge's | `cover.rs:485`, `parallel_face.rs:75` | killed, 8 rows: the split worked case, the two-reach row, `a_grazed_walls_reading_refuses_by_how_it_stands`, `a_strip_within_the_band_of_the_plane_over_its_whole_top_refuses_the_split`, and four older rows |
| ME (the first head's defect): the apex graze levered at the face's reach | `rules.rs:398` | killed: `a_graze_at_a_cones_apex_is_read_along_its_ruling` (topo only; sweep's rows not run against it) |
| MB (mine): the pair's ball shrunk to one face, the second's | `verdict.rs:163` | killed, 8 rows: the boolean worked case, `wedge_flush_on_a_block_top`, `contact9_side_codes`, two of `carrier_pair::lever_rows`, and three more |
| MF (mine): the given path's restated verdict under the opposite orientation | `mod.rs:1731-1732` | killed: three rows of `glued_pair_rows` and `nary` |
| **MG (mine): the glue never re-reads a verdict over the faces it moves** | `glue.rs:188` | **survives**, 4,354 passed |
| **ML (mine): the plain boundary door passes scaffolding over** | `cover.rs:480` | **survives**, 4,354 passed |
| **MM (mine): a lone-vertex loop is passed over** | `cover.rs:477` | **survives**, 4,354 passed |

A trap I fell into and then fixed, so that nobody takes my first numbers: my runner restored a mutated file with `mv`, which keeps the original's timestamp, so cargo did not rebuild after the last mutant and the probe build stayed mutated (MG) until the next source change. Each mutant's own run was built from that mutant's sources (each one rewrites a file, which rebuilds the crate). What was taken on the stale build, and re-taken clean afterwards: the head's metered topo run, and the last sweep probes. The first, stale meter showed 12 pair-door readings on the base that the "head" never made, in `verbs_f7_r2_probes`: that was MG at work, and it is the direct evidence that MG changes what the door is asked while every row stays green. `mutants/run.sh` now touches what it restores.

## Style

Questions exercised: Q1 (the prose sweep and the constants sweep over `crates/topo/src/splitting` and `crates/topo/src/boolean`, and the touched types read for parallel roles), Q2, Q3 (by mutant), Q4, Q5, Q6, Q7, Q8. For Q8 I read `splitting/parallel_face.rs`, `splitting/parallel_face_rows.rs`, `boolean/carrier_pair/verdict.rs`, `boolean/tables.rs` and the non-test part of `splitting/rules.rs` end to end. I did not read `boolean/mod.rs` (over 9,000 lines) end to end, which is the largest file the diff touches; I read its hunks and the functions round them.

- **S-1 (Q1). `ParallelFace`, `RulingGraze` and `Graze`: two newtypes over one `geom_brep::ParallelNormal`, and an enum no consumer tells apart.** `rules.rs:411-447`, `parallel_face.rs:137-165`. `Graze::material_side` and `Graze::margin_and_band` match both arms to the same body; `wall_graze`, `tangency_readings` and the `KnifeEdge` test all match `Grazed(_)`. The whole-face-ness of `Graze::Wall` is a name: no function downstream of rule (a) asks for it. Sure.
- **S-2 (Q5, Q7). One function in the split lane has `ParallelFace` in its signature.** `goes_with_its_material` (`rules.rs:357-367`), private, with one caller, in the function that holds the mint's call. `wall_graze` takes a `WallReading`, whose `Clear(MarginDiag)` and `InPlane` anyone in `splitting` can write. The table's "takes the type" for `wall_graze` and for rule (a)'s curved wall is true of one arm of an enum. The boolean lane's conversion is real by comparison. Likely.
- **S-3 (Q5). "Its one door is `parallel_face::face_alignment`"** (`rules.rs:27-30`) is said of the row `split_sector_coplanar`. `apex_reading` decides the same row by calling `geom_brep::normal_alignment(COPLANAR, …)` itself at a bound's reach (`rules.rs:393-400`), and `COPLANAR`'s own doc says "levered at the face's reach" (`parallel_face.rs:36-38`). One K name now pools a whole-face reading and a ruling's. Sure.
- **S-4 (Q1). The typed verdict is turned straight back into the bare relation in three places with one closure.** `census.rs:6732`, `6907`, `12379`: `verdict.one().map(|(one, margin)| (one.relation(), margin))`, then a match on `CarrierRelation::SameOriented`. `carrier_pair_relation`, `PairVerdict::relation` and `SameCarrier::relation` keep the relation a public exit, and `merge_faces`, `holdings` and `reduce` read it. Where else to look: every `.relation()` on a `PairVerdict`. Sure.
- **S-5 (Q1, Q7). Verdict and margin travel three ways.** `PairVerdict::One { verdict, margin }`, `Glued::OneCarrier { verdict, margin, kept }`, and a `(SameCarrier, MarginDiag)` tuple into `GluedPair::one_carrier` (`mod.rs:1828-1832`), while `VerifiedGlue::one_carrier` keeps the verdict and drops the margin to a separate row. The body says the margin sits "beside" the verdict and leaves it to the next unit. Likely.
- **S-6 (Q3). The m-1 row can go red, and its premise is a body the finish refuses.** MINOR-4. Sure.
- **S-7 (Q3). `a_grazed_walls_reading_refuses_by_how_it_stands`** now builds a second fixture inside two nested loops for one assertion pair (`rules.rs:1219-1243`). The brick does not depend on the loop variables but for the plane's sign. Taste; unsure it matters.
- **S-8 (Q2). `tangency_readings` calls `wall.margin_and_band()` twice to take one half each time** (`rules.rs:663-665`). Sure, trivial.
- **S-9 (Q7). The split's mint takes its two halves untied.** `face_alignment(&reach, plane_normal, outward, band)`: `FaceReach` is `Copy` and holds neither its face nor its vertex, so the reach of one face levers another's normal as far as the types go. In `apply_rule_a` the two are four lines apart from one sector. This is the split's share of the first review's S-3, and the next unit's row speaks of `SameCarrier` only. Likely.
- **S-10 (Q4). The fix pass made `BoundaryReachUnread` `pub` to carry it in `SplitReduceError::FaceReachUnread`.** `cover.rs:490`. The enum's doc still says "Why [`boundary_reach_below`] read no reach" and has no word on the second door or on being public surface now. Sure, small.
- **S-11 (Q6). A claim that rests on a measurement not re-taken.** "46,922 tangent-plane readings, none moved … The meter was not re-taken after the fix pass" (the body, "What moved"). `meter.patch` on the branch is the first head's and no longer applies (it patches `apex_reading`'s old signature). I re-took it for topo with a meter of my own (C7). Where else: `split-door/tally.txt` and `levers.txt`, which describe a head that is gone.
- **S-12 (Q6). Disclosed deviations.** The gate for m-2 is not built and the claim is narrowed: scheduled, on the next unit's row. The second door for m-5: argued and accepted, with nothing that goes red if a caller picks the wrong one (MINOR-3). `analysis/oneround/whole-face-verdicts/part2-wip.patch` (379 lines of unapplied code) is committed on the unit's branch: I would not land a work-in-progress patch with a unit. Taste.
- **S-13 (Q1, the sweeps).** Over the diff's added lines under `crates/`: the prose pattern (`verbatim|re-derived|ported from|mirror of|one dimension down|the twin of`) finds nothing; the Q2 pattern finds "restated" three times (`verdict.rs:18`, `:65`, `mod.rs:1725`), which is `SameCarrier::carried` saying what it is; the constants sweep finds the bent slab written three times, with `const BEND: f64 = 0.01` and the five-corner profile in `splitting/parallel_face_rows.rs`, `tests/a_face_a_hundred_deep_is_not_one_carrier_with_a_plane_its_corner_reads_flat.rs` and `tests/a_definite_sign_over_a_face_is_levered_past_its_displacement_arm.rs`, each with the same doc sentence and no word that the other two exist. On `carried`: it is the owner's question and I checked only its shape: one constructor, `pub(in crate::boolean)`, called from `GluedPair::verdict` alone (`mod.rs:1731-1732`), documented as no mint from the faces. A clean prose sweep says nothing of undisclosed copies; S-4 is one the prose did not declare.

## Ratings

- **Idiom and structure: 4.** Private fields, one literal per type, the reading built inside the mint (`verdict::read`); the split lane's type reaches one private function (S-2) and wraps one `ParallelNormal` three ways (S-1).
- **Test quality: 3.** Eight of eleven mutants are red, each on a row named for it; three survive the whole of topo's `ci` profile (MINOR-3), the row that carries four of the kills stands on an unfinishable body (MINOR-4), and the reader that matters most has no row (MAJOR-1).
- **Doc and comment honesty: 4.** The two module docs say what is not shown and name the row, and the body lists its own blind spots; what is left is `RulingGraze`'s "that ruling's reach" (MINOR-2), "its one door" (S-3) and the gate's table line.

## Wrong or imprecise premises in the brief

- "When this brief was written (01:13Z) no hosted job had concluded on the head (two checks queued, two skipped)." At my first read (`gh api …/check-runs`) there were five check runs: `merge ref` twice, completed and successful; two cache primes, skipped; `change filter`, queued. At my last, the change filter and one interval job had completed and every test and lint job was still queued or running. The conclusion (my own runs are the evidence) holds.
- C12 quotes "70 gates". 69 run (NOTE-1).
- C12 quotes topo's `ci` profile as 4,328 and the fix-pass report as 4,352. The head's is 4,352 by my count (4,354 in the probe worktree less my two probes).
- C7 quotes "the tangent path's lower reach is within 3.4% of the upper". True of the suites the first head's meter ran. The unit's own sweep fixture holds a finished face at 9.4% (MINOR-4).
- The brief's C2 asks whether the farthest boundary edge's reach is a lower bound "for every face kind (… a face with a lone vertex, a periodic face …)". A finished body holds no lone-vertex loop (tier 2, `ScaffoldingEmptyLoop`) and no chart singularity off a vertex (tier 3, `ChartSingularityNotAVertex`), so those kinds reach the door only mid-operation or through a fixture.
