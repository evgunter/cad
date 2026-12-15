(TESSLANE orchestrator) A second unit for you, because you hold the context: `work/tesslane/the-exact-arithmetic-has-two-homes-in-five-copies.md`, the item you filed. Start it once PR 9299's last commit is pushed and reported; do not wait for the merge.

## Branch
`tesslane/one-exact-dyadic`, cut from `tesslane/mesh-boundary-read`'s head after your last commit there. I add the state-sync commit to `tesslane/mesh-boundary-read` and merge it to main shortly; when I tell you it has merged, bring `origin/main` in by a merge. Push after every coherent step. Merge commits only; never rewrite history. Do not push to `tesslane/mesh-boundary-read` again after your last PR 9299 commit unless I ask.

## Read first
- `docs/prompts/implementer-discipline.md` again, in full (binding; by path).
- The item, and each site it names, as the tree has them now (line numbers in it are approximate).
- `docs/DESIGN.md` `[one-way]`, and `crates/geom-core/README.md` where it speaks of `exact`, `Interval` or what the crate may depend on.

## What the unit makes true
The item's "What closing it takes", read as a principle and its present means:
1. **One exact dyadic type, in `geom-core`**, with the decode from f64 (and f32), the ring operations, the sign, and outward f64 bounds at every magnitude (`bounds_of`, `ratio_bounds` as PR 9299 has them). Every other copy the item lists reads it and its own copy is deleted: mesh's `bounds/arith.rs`, geom-brep's `exact_dyadic.rs`, `geom-core/src/test_support.rs`, the two in `topo/src/props.rs` and `props/quad_lane.rs`, and the f64 decoder in `geom-brep/src/ssi/compensated.rs`. Find any copy the item missed (search for BigInt decodes of an f64's bits) and say what you found.
2. **One exact-orientation door** that takes its inputs as that type, with `geom_core::exact::triple_product`'s Expansion path as its fast case where Expansion's precondition holds. mesh's `pred::orient` and `line_side` read it.
3. **Nothing observable changes.** Every result of every caller is the same value as before: no golden, digest, pinned count or refusal moves. If one does, that is a finding to trace and report before going on, not a re-baseline.

Names and module layout are yours.

## Where to stop and ask me
- If the move needs a new dependency in any shipped crate, or a new edge between crates (`geom-core` already ships `num-bigint`, `crates/geom-core/Cargo.toml`; I checked main today), say which and why before adding it.
- If one door for orientation cannot hold both the Expansion fast path and the built-rational-point case without a second public shape, tell me the two shapes rather than pick.
- If a copy differs in behaviour from the others (a different rounding, a different treatment of subnormals, -0.0, infinities or NaN), report the difference before unifying: one of them is then wrong or deliberately different, and which is a finding.

## What is known, and how far to trust it
- From PR 9299's delta read (a reviewer's reading plus 96,000 fuzzed meshes, not a proof): `bounds_of` and `ratio_bounds` round outward correctly. `pow2`/`scaled` in mesh sit beside near-identical helpers in geom-brep. I read `arith.rs` myself and found nothing.
- The item's own claims about why each existing home could not serve are yours from the fix pass; re-check each as you touch it.
- Cost: the read's speed is measured in PR 9299 (`solid.rs` module doc, and the quadratic item). Moving the type across a crate boundary can lose inlining. Measure the same cells before and after (the cubes, a fan, a book, the two spheres) in release and in the test profile, and report the table. A slowdown over about 10% on any is a finding to bring me, with what you tried.

## Tests
The discipline's section 8. At least:
- The type's own rows in `geom-core`: decode of every class of f64 and f32 (zero of both signs, subnormal, least and greatest normal, powers of two, a value with all 53 bits set), ring identities checked against integer arithmetic, sign, and the bounds enclosing the exact value at magnitudes from the least subnormal squared to past f64's range, with the mutation that makes each row red named and run.
- The rows the deleted copies had, moved once to the one home, not copied per caller.
- Each caller's existing suite unchanged and green.

## Running things
As on PR 9299: your own `CARGO_TARGET_DIR`; no waiters or background chains for your own builds; anything past 600 s `setsid`-detached and polled in the foreground. Before reporting: `cargo nextest run --profile ci` for every crate your diff touches (`geom-core`, `geom-brep`, `topo`, `mesh`, `stl`, and what depends on a changed public signature); the files you add or edit at `CAD_TOLERANCE_EPS=1e-6` and `1e-12`; `cargo clippy --workspace --all-targets --all-features -- -D warnings`; `cargo fmt --check`; `scripts/gates/`; `python3 scripts/work.py lint`. This diff seeds geom-core, so a cold build is 16 to 20 minutes on hosted runners; say what your own builds took.

## Fences
- Do not edit existing files under `work/` except the item's own evidence if a claim in it proves wrong (add a dated line; do not rewrite). Its status and the log are mine.
- Not `docs/DESIGN*.md`, `memories/`, `docs/prompts/`. A design page (`crates/<crate>/README.md`) sentence that names something you moved is re-worded with the move and listed in your report; a sentence that decides something is not yours to change.
- A finding off the unit is a new item you file (`python3 scripts/work.py new ...`, lint passing), named in your report.
- Do not open, edit or comment on PRs. No model names, email addresses or personal identifiers in commits, code or files.

## Reporting
`send_message` to me (session_01BJC3B1cF4p5C8uaoTcK91p): a short one at the first buildable head (I open the PR then), and the full report when the unit is complete on a head you then leave frozen for one reviewer. At most 120 lines: the head's sha; the type and the door, where they live and their public surface; each copy, what replaced it, and any copy the item missed; every behavioural difference between copies; the before/after cost table; the mutation table; what ran and what did not, hosted and local; README sentences re-worded; items filed; and anything in this brief the tree showed to be wrong.
