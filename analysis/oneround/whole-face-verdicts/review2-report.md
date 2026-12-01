# Second review: PR 7931, `oneround/whole-face-verdicts`, frozen at `d52c143ab389fa4cc27b5d8f3a3ffb5c12f97a3f`

A reviewer lane of the ONEROUND program. This is a full review of the whole unit on the fix pass's head: the rulings, the twelve claims and the style lane.

- The unit's change is the head against its merge base `ec12a5dfeff58e44d23a49a14dc1e4996c6e89a0`: 46 files, +2528 −390, of which 30 files under `crates/` and `scripts/` at +1773 −390. I re-took both counts with `git diff --shortstat` and they match the brief.
- "Base" below is that merge base, built in a worktree and a target directory of its own.
- Probes, the meter, the mutant scripts and their outputs are under `analysis/oneround/whole-face-verdicts/review2/` on `oneround/whole-face-verdicts-review-2`. None is wired into a crate.
- No helper agent was used.
- One commit of mine on the review branch (`1b85e926c`) carries the wrong author identity (`reviewer <evgunter@gmail.com>`, which I typed by hand). The repository's rule is no history rewrite, so it stands; later commits use the checkout's configured identity.

## Verdict: APPROVE-WITH-FIXES

The type work holds on the fix pass's head. Each whole-face type has one mint, I found no other way to build either, the apex graze is back on the base's lever under a type of its own, and every outcome I compared between base and head is the same.

The one MAJOR is not in the diff. It is the reader the brief asked for above all: the boolean's operand gate treats two faces as one plane on a verdict read over the edge between them, and refuses a valid finished body. The unit lists that reader as "refusals; no face kept or dropped" and does not read its lever. It needs a row, a pinned outcome and a corrected table line here; its repair is not this unit's.

The fixes owed by the diff itself are MINOR: VERDICT_MINORS.

## What I executed and what I only read

EXECUTED_TABLE

## The one thing asked above all: a whole-face act on a verdict read over something else

### MAJOR-1. The operand gate reads "these two faces are one plane" over the edge between them, and refuses a valid finished body whose two faces stand 50ε to 500ε apart. Beside the diff, not introduced by it. DEMONSTRATED, sure.

`crates/topo/src/boolean/reduce.rs:755-848` (`gate_maximal_faces`). For each edge with two plane faces it builds "the ball about the edge's start that holds all of it" (`reduce.rs:795-819`) and hands that extent to `geom_brep::oriented_plane_eq`. A Zero there is `BooleanError::NonMaximalFaces` ("a pair the producing op should have merged"); in band it is `CoplanarNeighbours` or the plane rung's escalation.

The verdict is used over the two faces (it says they are one face that was left unmerged). Its lever is the length of the edge they share. A turn of one face against the other about that edge displaces a face by the turn times its depth away from the edge, which the edge's own length says nothing about.

The body is the owner's case built as a solid. Probe `review2_two_walls_hinged_on_a_short_edge_through_the_doors` (`review2/review2_wfv_probes.rs`), through the public doors only: a profile `(0,0) (100,δ) (200,0) (200,50) (0,50)` with `δ = k·ε·50`, extruded by `sweep::extrude`, finished, then united with a brick 100 away so that only the operand gates run. The two walls under the mid-side vertex are each 100 long, turn `k·ε` about the edge they share, and stand `100·k·ε` apart at their far ends. At ε = 1e-9:

| k | walls apart at their far ends | extruded 1 high (shared edge 1 long) | extruded 100 high (shared edge 100 long) |
|---|---|---|---|
| 0 | 0 | 6 faces, union answers (not printed for height 1; see the output file) | 6 faces, union answers |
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

What I did not run: the same probe on the base. `git diff ec12a5dfef d52c143ab3 -- crates/topo/src/boolean/reduce.rs` is empty, so the gate is the base's line for line. BASE_GATE_NOTE

Why it belongs in this review. The PR's table has the line "`reduce::gate_maximal_faces`; `mod`'s `all_on` refusal | refuse | refusals; no face kept or dropped". The reason given is true of what the function writes and says nothing of what it reads. A wrong refusal is one of the three outcomes the brief names. The author also met this reader and stepped round it: the worked-case fixture bends the side in by 1/100 "because a collinear vertex leaves two coplanar walls and no finished body" (`parallel_face_rows.rs:21-25`), which puts the walls 2·10⁻² apart and far outside the gate's band.

The in-crate probe (`review2_gate_probe.rs`) shows the same reading on the `prism` fixture, with the gate called directly and the door beside it (`APART`, margin 5.0e-8 at k = 0.5). There the body is not finished, for a reason that is the fixture's: `test_support_fixtures::describe_as_intersections` (`test_support_fixtures.rs:913-917`) classifies each edge's dihedral at the edge's own chord and leaves a "smooth" one as scaffolding. That is test support, not a kernel reader, and I do not count it.

### The other readers I followed, and what each does

| Reader | Verdict it acts on | Read over | Used over | What I found |
|---|---|---|---|---|
| `reduce::gate_maximal_faces` | two planes are one | the shared edge | both faces | MAJOR-1 |
| `merge_faces::Body::faces_continue` (`merge_faces.rs:2529-2566`) and `carriers_continue` | a bare `CarrierRelation` | the pair's ball (`pair_reach`), or the door | both faces (it moves them onto one record) | read at the right extent, with no type. The author's reason holds and the row is filed. ONLY READ |
| `reduce::parents_distinct_from` (`reduce.rs:4837-4862`) | the door's `Distinct` | the ball of both whole faces | one edge of one of them (it licenses an arc on the other's carrier) | the mirror case, NOTE-3 |
| `vtxfac::one_carrier` in `held_reads` (`vtxfac.rs:3025-3063`, `3339-3368`) | a bare bool Zero | a ball of the pierce's shortest arm | passes a whole face over as "their sibling" | as the author says, seen and not touched; no body built. ONLY READ |
| `census` (`census.rs:6728-6760`, `6904-6911`, `12376-12384`) | the door's verdict, turned back into a relation | the pair's ball | findings | on `Apart` each one `continue`s, so a pair the door reads apart is no finding. With M-2 that is a silent pass, not a refusal. ONLY READ |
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
| **M-1** apex graze back to the reach it is used over, under a type of its own | yes. `rules::RulingGraze`, made only in `apex_reading` (`rules.rs:404`), levered at `bound.reach.lever()`, which is the base's line | yes, by outcome: BASE_APEX_NOTE | **yes, a small one: MINOR-2.** The type's doc says "at that ruling's reach"; for a ruling the star cut the corner at, the reach is the corner's arm |
| **M-2** claim only the Zero; say what each mint reads; pin today's outcomes | yes. Both module docs and the body say it and name the row; the two rows run and pass at 1e-9 | yes | no. Two consumers act on the definite sign beyond refusing and one outcome of that is not pinned (NOTE-2) |
| **m-6** the worked-case row asserts the verdict | yes; the row is renamed and asserts Zero at the corner's arm and oblique through the door; the refusal is filed under `work/splitdoor/` | yes | no |
| **m-1** rows that kill M1, M3, M6 | yes. I re-ran all three against topo's whole `ci` profile: each is red on `a_tilt_within_the_band_at_one_reach_and_past_it_at_the_other_refuses` and on nothing else | the row does what is asked | **the row's body is not a finished body (MINOR-4)** |
| **m-2** stop saying the codes are checked | yes, in the body. I compiled the seven snippets as a crate of their own: E0308 ×5, E0451 ×2, one error each, and a positive control with the right types compiles | yes | no |
| **m-3** state the coupling | four names stated | **incomplete: MINOR-5**, a fifth site | n/a |
| **m-4** | struck | yes | no |
| **m-5** read the one home; refuse typed | yes: one fold, two doors, `SplitReduceError::FaceReachUnread` | the second door is argued and I accept the argument (a null edge holds no point of the face) | **yes: MINOR-3.** Neither the difference between the two doors nor the typed lone-vertex refusal is pinned: both mutants survive |
| **m-7** two faces over two reaches | yes (a 1 × 2 × 3 brick's two walls) | yes; the corner-lever mutant reds it | no |
| **n-4**, **S-4** | yes: the merge is in the split table; the trait and the witness are gone (`rg OneCarrierVerdict\|DecidedBy` finds nothing) and `one_record.rs` and `merge_faces.rs` are untouched by the diff | yes | no |

## The twelve claims

**C1. Two types, each with one mint.** Holds. `SameCarrier { … }` is written in `carrier_pair/verdict.rs` only: in `read`, in `carried` and in the `#[cfg(test)]` `fixture`. `ParallelFace { … }` is written once, in `face_alignment`. `FaceReach { … }` once, in `from_vertex`. `RulingGraze(…)` once, in `apex_reading`. No `Default`, `From`, public field, trait object or `transmute` (the crate forbids `unsafe`). Both verdicts are `Copy`, so one pair's verdict can be handed to an actor on another pair, and `face_alignment` takes a `FaceReach` and an outward normal that nothing ties to one face and vertex; the first is the next unit's stated subject, the second is S-9. Two types and not one: earned, for the reasons given. The ladder cannot hand `read` a one-carrier verdict holding `Distinct` (I read every producer: `carrier_eq.rs:543`, `613`, `1049`, `plane_eq.rs:176-200`), so the new `unreachable!` at `verdict.rs:179` is one.

**C2. The lever each mint reads.** Split: from above for the Zero, from below for the definite sign, and the straddle refuses; mutants M1, M3, M6 and my MD (the Zero read at the lower reach) are each red. "From below" is the farthest boundary edge's reach, each edge's from below, which is a lower bound on the face's far distance for every kind because every such point is a point of the face. On a finished plane, cylinder or cone face it is also close to tight, since tier 3 requires a chart singularity to be a vertex (MINOR-4 has the evidence). `wall_graze`'s clear reading from below: right in direction (the README's lever bullet owes a definite sign the bound from below), and subject to M-2 like every definite sign here. Boolean, "lever unchanged": METER_PAIR_NOTE

**C3. The actors.** The list of functions that take the types is right. Its completeness fails on one reader's lever (MAJOR-1). Sweep by shape: every call of `oriented_plane_eq`, `carrier_eq` and `carrier_eq_reading` in `crates/topo/src` outside rows is in `merge_faces.rs:2565`, `vtxfac.rs:3352` and `reduce.rs:821`; every production reader of `carrier_pair_relation` is `merge_faces.rs:2592`, `holdings.rs:156`, `reduce.rs:4850` and the planar door at `carrier_pair.rs:59`. sweep, step-import and editor-core reach a one-plane verdict only through the pair door or `one_record_across`. What my sweep could not match: a verdict carried as a `bool` or as surface-key equality after the one-record act.

**C4. Not converted.** Each reason is true of the code. `faces_continue` reads the pair's ball, so leaving it leaves a bare relation and not a neighbourhood verdict. The gate is the one whose stated reason ("refuses") does not cover what the brief asked.

**C5. `tangent_lump`.** Holds. `LumpPosture::of` runs one way; `eq15_3_lump`, `lump_keeps_one` and `surviving_copy` take `SameCarrier` only; `GlueClass::carrier_relation` is `#[cfg(test)]` (`contact.rs:98`), and its one production reader is now `GluedPair::verdict`'s `#[cfg(test)]` arm.

**C6. The apex graze, as the ruling left it.** A verdict over the ruling at the bound's reach. Is there a valid body the base splits and the head refuses? **None found.** What I built: the unit's own cone and pit, split through the apex tangent along the long ruling (about 100 long, no edge, a divider of the star) as well as the short one, turned `c·ε` along and about it, c ∈ {0, ±0.05, ±0.2, ±0.5, ±0.9, ±2, ±12}, both normals, 52 poses per body at 1e-9 on the head; a cylinder 100 long grazed along its seam, 52 poses, base and head identical line for line; APEX_BASE_COUNT. No pose answers on one and refuses on the other. The long-ruling poses that answer are right: turned away the cone lies whole on its side, turned in by 12ε it is two pieces, and between it refuses.

**C7. "No suite reading moves."** METER_SPLIT_NOTE

**C8. The rows and the mutants.** The bent slab still poses the owner's case: the bend puts the two edges' far ends 0.005ε off the hinge plane, the corner is still wider than a half-turn and still cut at a divider, and the row asserts both. The boolean row shows the door's verdict as well as the refusals. Is a refusal right there? The tool's whole bottom lies within 0.25ε of the slab's top, so the pose has an answer the kernel does not give; the row pins a refusal of it under a title that reads as correct behaviour. That is the same shape as m-6 and wants the same sentence (NOTE-4). The mirror case has a reader (NOTE-3). Mutants: table below.

**C9. Seven compile-fail rows.** Each fails for its stated reason and no other, compiled outside rustdoc. The guarantee for the crate-private actors is true by the sweep under C1 and counted by no gate, as the body now says.

**C10.** `all_on` has one reader (`boolean/mod.rs:7575`) and its doc is true. Two vertices of one face can read rule (a) differently only when one is in the band: the reach from below at one vertex is at most twice the reach from above at another, so a Zero at one and an oblique at the other needs K ≤ 2, and the run's K is 10 (`CAD_AMBIGUITY_K` admits any K > 1, so the argument is K's, not the code's). The apex-divider sentence: ONLY READ, unsure.

**C11. The coupling.** Four names are stated. A fifth site: MINOR-5.

**C12. What ran.** Table above. RUNS_NOTE

## Held to the Zero

Does any doc, table, type name or row still say an `Oblique` or an `Apart` is true of the face? The two module docs and the body are careful. What remains:

- `FaceAlignment::Oblique`'s doc: "Definitely not parallel" (`parallel_face.rs:114-117`); `WallReading::Clear`: "A face read definitely not parallel to the plane" (`rules.rs:456-458`); the comment "Definitely not coplanar: rule (a) is silent" (`rules.rs:340`). Each is true of the two normals at that lever and reads as a statement about the face. NOTE.
- `PairVerdict::Apart`: "Two carriers of one kind: the reading that decided them apart", and `PairVerdict::relation` returns `Distinct` for it (`verdict.rs:105-121`). The module doc carries the caveat; the variant does not. NOTE.
- `scripts/gates/cover-kind-match.readers`, the new line: "which levers the split's coplanarity sine where it claims a definite sign". NOTE.

Does any consumer act on one beyond refusing? Yes, two in the split and three in the boolean: see the readers' table and NOTE-2, NOTE-3.

## MINOR

MINOR_SECTION

## NOTE

NOTE_SECTION

## Mutants

Each ran against topo's whole `ci` profile at ε 1e-9 in the probe worktree (4,354 tests: the head's 4,352 and my two in-crate probes). "Killed" names the rows that went red. Judged against: a mutant in the unsound direction should be red on a row whose name says why.

MUTANT_TABLE

## Style

STYLE_SECTION

## Ratings

RATINGS_SECTION

## Wrong or imprecise premises in the brief

PREMISES_SECTION
