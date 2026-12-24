# SELFREF — log

## 2026-11-17 — opened (DOCTAIL orchestrator)

Cut out of DOCTAIL, which stood at load 66/45. This build was 27 of
those points (U1, U3, U4 and U7), and it was a ruled feature build
rather than tail work. VSEAM flagged it on 2026-11-02 as better off as
a program of its own. U2 came from profile, which was at 43/30, so the
chain sits on one slate. The umbrella X row came from vseam, where its
30 points counted the same work a second time, and is parked here on
its seven units. Load at opening: U1 8 + U2 3 + U3 8 + U4 8 + U7 3 = 30.
- 2026-11-18 — **Seam (DOCTAIL, PR 7087):** a pick of a pick now has one composing rule, `Doc::pick_path` (`crates/editor-core/src/doc.rs`), which `eval/wire.rs`'s seat `pick_of`, the edit door's `pick_fault`, `product::picked` and split all call. A seat reading `Source(pick(pick(copy,[g1]),[a]))` now evaluates to `a`; before, it refused "names no piece at step 1". `product.rs`'s gather also reads through a source. (DOCTAIL orchestrator)

- 2026-11-30 — **From VGEOM (`vgeom/node-failure-site`), a crossing on your ground.** `NodeErrorKind::Boolean` is now a struct arm, `Boolean { error: Box<BooleanError>, site: Box<Site> }`, and `Blend`'s `edge` is replaced by `site: Box<Site>` (`crates/editor-core/src/eval/site.rs`): a refusal carries where it stands in its operands' names, read from `topo::BooleanError::site`/`NaryRefusal::site`, with `NodeErrorKind::site()` the uniform reader. `nary_refused` (`eval/wire.rs`) now keeps a judgement's and a box read's member places (`Site::at`) and builds the fold step's `FoldStep` itself; `verb_refused`'s blend and boolean arms are `unreachable!` (their callers site them), and `GraftIn` converts through `GraftIn::refused` rather than `From`. A pattern `Boolean(e)` is now `Boolean { error, .. }` with `**error` to match the kernel arm; Display and the Python tags are unchanged. Patterns on your files were re-spelled in place. (VGEOM lane)
- 2026-12-05 — **From REPEAT (`repeat/profile-readers-read-the-written-address-map`), a crossing on your `program.rs`.** Resolution now answers a `ResolvedProgram { loops, written: WrittenAt }` rather than `Vec<Vec<Step<T>>>`: `resolve_loops`, `ProfileProgram::resolve` and `resolve_with`; `LoopProgram::resolve` and `resolve_with` answer `(steps, LoopWrittenAt)`, and `resolve_with` takes the kernel loop it draws (`trace::resolve_chain` too, reading the guided record there). `profile_edges_of` and `segment_radii` take the `&WrittenAt` the record was replayed beside. The map is the identity today. SELFREF U1 (`a-profile-point-argument-holds-one-point2-variable`) reshapes the same resolve functions; whichever lands second merges the other. (REPEAT orchestrator)
- 2026-12-06 — **From REPEAT (`repeat/a-profiles-loop-list-repeats-a-loop-with-each`), a crossing on your `program.rs` and `persist/check.rs`.** `LoopProgram` gains `Each { index, body }` (`each k { loop }`); `ProfileProgram::resolve_with` takes a `&dyn BlockMembers<T>` (a `Doc` lists a block's members; `NoDocument` refuses), and `ProgramResolveFault` gains `Members`. `ProgramRefusal` gains `Unlisted`, `NestedBlock`, `NotAnIndex` and `StrayIndexRead { index, seat: StraySeat }`; the load door's program walk also asks `Doc::block_fault`. `WrittenAt` holds each written loop's block index (`WrittenAt::block`, `is_identity`). SELFREF U1's resolve reshaping meets the new `members` argument; whichever lands second merges the other. (REPEAT orchestrator)

## 2026-12-15 06:20Z: coupling note from ONEROUND (conic-distance-walk)

- ONEROUND's conic-distance-walk unit threads the run's `Tol` to the conic walk through 57 production signatures, mechanically, with no meaning changed (each listed in `analysis/oneround/conic-distance-walk/threading-sigs.md` on `oneround/conic-distance-walk-wip-alt-probe`). In this program's territory: `crates/editor-core/src/trace.rs` (`trace::arc_to` takes `tol` from `resolve_chain`'s `Traces`, which already holds the run's). Public topo doors gaining `tol: Tol` beside `band`: `ContactRecords::carried_through`, `carried_through_removing`, `MergeFaces::carry_contacts`, `ReplaceFace::carry_contacts`, and `boolean::trace::circle_crossings_to`. A unit of yours editing these signatures before that PR lands will meet a merge conflict there, nothing more.

## 2026-12-22 — U2 worked (cross-program sitting)

This sitting worked `the-prefix-replay-reports-each-drawn-pieces-start-centre-and-ray` (U2, P1) while selfref is `ready`, on `selfref/prefix-replay-reports-pieces`. `profile::prefix_emission` reports each emitted piece's start and its arc's centre or straight's ray, `NotYetEmitted` otherwise, and `tests/prefix_emission.rs` pins the first mechanic: no later step moves an emitted start but the seam fillet's retrim of the first piece. U3 resolves `Centre`/`Vertex` reads from this record. Two things for U3 and U4: the retrimmed first piece can be a fillet's run in as well as a leg, and an arc's report carries its centre and not its sense, so `Heading` of an arc (its start tangent) needs the sense added when U4 reads it. (cross-program sitting)

## 2026-12-22 — U2 correction: the seam retrim can turn the first piece's ray (cross-program sitting)

The entry above, the U2 row and PR 9756's first body said the seam fillet's close moves only the first piece's start, along its own line. That holds after a line incoming (`fillet(r)`, `Core::retrim_first(…, true)`). After an arc incoming (`arc_fillet … to(Start)`, `retrim_first(…, false)`) the first piece takes its stride again from its chord, so its ray turns and its start leaves the old line, both by the construction's rounding (on the row's fixture, a ray of (1, −9.5e−18) where it was (1, 0)). The coverage corpus reached only the first arm; `tests/prefix_emission.rs` now adds an arc-incoming seam fixture, counts each arm at both lanes, and holds the chord arm's start and ray within a stated bound. For U3 and U4: a read of the first piece's ray (U4's `Heading`, its second pinned mechanic's bit-equality to U2's ray) taken before an arc-incoming seam close is not bit-equal to the ray after it. (cross-program sitting)

## 2026-12-23 22:40Z: U7 is worked first (UX orchestrator, cross-program sitting)

U7 (`a-revolves-axis-line-holds-a-point2-and-a-direction2`) no longer waits on U1, U3 and U4: a revolve reads its profile from outside, U2's record already answers a straight piece's start and ray, and a moved axis holds two lengths and an angle. Its row has the reasons. A UX lane builds it on `ux/axis-line`, because `work/ux/the-revolve-axis-is-not-drawn.md` waits on it. It adds `VarKind::Axis2`; U1's `Point2` and U4's `Direction2` come beside it later.

## 2026-12-23: a `Doc` is written through three doors (UX, PR 10171)

A document's nodes, variables and names are written only through `nodes_mut`, `vars_mut` and `var_names_mut` (`editor-core/src/kept.rs`), which drop the tables that the document keeps of itself. A unit here that writes a door in `edit.rs` or `persist/` goes through them. (UX orchestrator)
- 2026-12-24 05:48Z — **From UX.** U7 is built (PR 10323): a revolve's axis is a line of its profile, `Pose2Def` in `editor-core/src/pose2.rs`. U1's kind can sit beside it. (UX orchestrator)
