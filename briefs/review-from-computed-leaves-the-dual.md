# Review: `from_computed` leaves the dual by type

Common brief: `briefs/reviewer-common.md`. Tier: single, STYLE, by reading: the change is a signature, and the compiler says who is hit by it. Row: `work/scalar/from-computed-claims-a-zero-tangent-at-a-dual.md`.

## What it does

`Real::from_computed(x: f64)` answered at `Self`, with a tangent of zero at a dual. It answers at `Self::Value` now, so no dual comes out of it. DL5.2 (`crates/geom-core/README.md`) says so. `geom-brep` does not compile on the branch yet, by one call (`Cell::chosen` in `pair_section/ruling.rs`), which another unit takes away. That is disclosed, and no finding.

## What to look at beyond the style lane

1. **The README's paragraph.** It states Ev's ruling on PR 9223 as a rule, and the type as its current means. Read Ev's comments there (`gh api repos/evgunter/cad/issues/9223/comments`, and the review comments). Does the paragraph say what Ev said, no less and no more? Does another sentence of DL5.2, DL5.3 or DL12 now say something else (a zero tangent, "a scalar's own impl", the three callers)?
2. **Prose that relied on the old answer**, over the whole tree: comments, READMEs, tracker rows and gate headers that say a computed value has a zero tangent at a dual, or that name `from_computed` as a way to a `T`. Which went stale, and which show code that has drifted?
3. **The other ways to a fake zero.** The type closes one door. `Dual::constant`, `still`, `from_f64` and `from_place` are still open. Does any production call use one of them for a number that a computation found? Say what you searched with, and what that could not match.
4. **The tests that changed.** Did one lose what it was there for? The in-place refinement row entered unknowns at `Sym` by `from_computed`, and enters literals by `from_f64` now. The allowance table's lift at the dual is `Dual::constant`. Is there a row that holds what is new, beside the `compile_fail`?
5. **The gates.** `-> Self(::Value)?` marks a scalar's own impl in two scripts. Can a call hide under it now that could not before?
