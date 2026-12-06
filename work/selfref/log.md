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
