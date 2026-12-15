# Review — PR 9329 at 9490e5fa58c5 (branch unmoved at report time)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. 3 MINOR, 5 NOTE, 16 style. Conditional on the gate: I resolved the head's check runs myself (all success except `test (kernel)` and `gate ok`; the kernel log shows 14,998 run, 1 failed, `the_football_revolves::a_thin_lemons_lune_and_half_take_no_row` at ε 1e-12, the other two ε passes clean). I did not check that row is red on main.

Scratch probes are pushed on `tesslane/review-one-exact-dyadic` (bbdc7261c, `crates/geom-core/src/exact/review_probe.rs`); not gate-clean, not for merge as written.

## Claims

1. **No caller's result changed but `line_side` — HELD.**
   - `line_side`: 800k delicate draws (near-collinear, at and beside the 2^±300 gate, subnormal, near overflow, half past the gate) against an independent six-term exact sign: all equal, antisymmetric under swap, `None` exactly on a non-finite coordinate.
   - Mesh, by inspection plus a run: `Iv` is read only through `sign!`, so the exact sign decides either way; `bounds`/`ratio_bounds` are the old bodies moved (`pow2` now `geom_core::pow2`, same bits; a zero is now `0·2^0`, read by value only). Head and merge-base binaries pass the same 21 bounds rows against the exact oracle at effort 300 on two pinned seeds.
   - Correction to the brief: `polygon_orientation::exponent` (shipped) moved from `libm::frexp` to `exact::exponent`. 600k random bit patterns agree with `frexp`; its callers pass positive finite values only.
   - `mesh/bounds/pred.rs:229 line_side` is a second spelling of the same determinant `dir · ((a − o) × (b − o))`, with a built rational origin scaled by its denominator. It now reads `det3`; it is not the same function. The only caller of `geom_core::exact::line_side` outside geom-core is `pick.rs:2537` (grep).
2. **Bounds outward — HELD for enclosure; one doc promise FALSIFIED (MINOR 1).** ~32k structured values (2^k, 2^k±1, 53/54/64/65-bit edges, top bit swept across −1085..−1015 and 1015..1030) and 400k random: every value enclosed, a double always a point, width ≤ 2 steps normal and ≤ 3 subnormal.
3. **No behaviour dropped — HELD.** Removed lines read for every copy. What the unnamed files do:
   - `bvh/tests/ray.rs`: its i128 test dyadic becomes `Dyadic`.
   - `real.rs`: a `pow2` row. `weight_scale.rs`: `exponent` reads the one home, its row moved to `dyadic.rs`. `sym/rational.rs`: `Rat::of_f64` reads `decompose`.
   - `test_support.rs`: the `stored_belly` oracle's own dyadic becomes `Dyadic`.
   - `quantity/exact.rs`, `units.rs`: comments only, saying their `ldexp` and decode stay.
4. **`det3` one body, second form named — HELD inside 2^±300; the brief's "equal on finite input" is wrong (NOTE 1).** Readers of `triple_product` are exactly the three named (grep). I did not run a sign-flip mutant on `det3` itself.
5. **Mesh speed — NOT FALSIFIED, weakly.** CI opt levels (dev/test opt 1, mesh opt 2, LTO off), `a_solid_mesh_bounds*` single-threaded at effort 300, alternating: head 17.1 / 14.9 / 15.5 s, base 13.9 / 14.6 / 17.6 s; second seed head 16.8 / 18.5, base 19.7 / 14.4. Run-to-run noise here is about ±20%, so a +20–40% regression is not visible but a 10% one would not be either. No release-profile timing.
6. **Fuzz rows can fail and do not flake — HELD.** `exact::` rows at `CAD_FUZZ_EFFORT=1000`, green on seeds 0x940c9d5a0740ce3d, 0x0748ee18d86396c1, 0xbdd3805d4df01ed9, 0xf551876afaac11d4. Four mutants, all red: no upward step on an inexact subnormal; dropped low bits ignored; `lower()` keeping a round-up; `line_side`'s range gate removed. No row compares bits on a non-finite draw; no codomain assertion found.

## Findings

**MINOR 1 (DEMONSTRATED) — `Dyadic::bounds` breaks its own promise just under the subnormal range.** The doc (`dyadic.rs:192`) says `(0, least subnormal]` below the range. For `|v|` in `(2^-1075, 2^-1074)` the upper end is two steps: `3·2^-1076` gives `(0, 1e-323)`, and `ratio_bounds(3·2^-1076, 1)` the same; 1,382 of 400k random draws. The enclosure holds. Site: `dyadic.rs:272-284`. The body is mesh's, moved; the per-range promise is new with this doc. The in-tree row pins it only at `2^-1100` (`dyadic.rs:542-544`).

**MINOR 2 (DEMONSTRATED, grep) — a shipped exponent decode was missed.** `step-import/src/recognize.rs:319-327` (`in_range`) reads `⌊log₂ m⌋` "off its bits (a subnormal's from its leading one)": the read `exact::exponent` replaced at `weight_scale` and `polygon_orientation`. step-import already depends on geom-core. The unit's sweep (`>> 52` with `0x7ff`) cannot match it: no mask, `leading_zeros`. `work/tesslane/test-only-f64-decodes-read-their-own-bits.md` says the unit moved "every shipped decode"; that is off by this one, which is not among its 14 sites.

**MINOR 3 (BY-INSPECTION) — `pick.rs:2532` still says "`None` where the exact value is out of reach".** `None` now means a non-finite coordinate only. The doc rotted; the code is right (`crossed` turns it into a miss with `?`).

**NOTE 1 (DEMONSTRATED) — the two determinant forms differ in value on finite input outside 2^±300.** Coordinates at 2^±700: of 62,614 draws with both forms finite, 145 differ in value and 54% of each form is not the exact value. First draw: p = [-3.1863861246952453e-84, 1.6323387613720284e18, 1.4967590378180709e-123], q = [1.9376886014700602e-123, 5.286743393638491e-185, 2.6849852156523715e-158], r = [-2.5830290681013415e193, 6.042906170377509e-52, 5.032472930260036e-34]. The row and the item scope this correctly; the sentence at `triple_product` ("It is `det3`'s value in a six-term form") is unqualified.

**NOTE 2 (DEMONSTRATED) — a dead arm in `line_side`.** `if !exact.is_finite() { return exactly(); }` (`exact.rs:640-642`) sits behind the range gate. Mutated to `return None`, every unit row and my 800k probe stay green.

**NOTE 3 (BY-INSPECTION) — unchecked exponents behind public `from_parts`.** `scaled`, `times` and the free `scaled`'s `k + n` add `i64`s unchecked, and `plus` shifts by the exponent gap (`from_parts(1, 0) + from_parts(1, -10^12)` allocates 10^12 bits). Not reachable from `f64` callers.

**NOTE 4 (BY-INSPECTION) — `<Dyadic as ExactRing>::coord` panics `unreachable!` on a non-finite input** (`ring.rs:91`), where mesh's old `Dy::coord` decoded garbage silently. `read_bounds` refuses non-finite first (`bounds.rs:228`), so nothing reachable changed.

**NOTE 5 — one `CARGO_TARGET_DIR` cannot serve two worktrees of this repo.** Head's mesh linked the base worktree's geom-core rlib and failed to compile (37 unresolved `geom_core::exact::*` errors). I used a second target directory for the base. Worth a line in future briefs that ask for a main differential.

## Rubric

- **Idiom and structure: 4.** One type, one trait, one `det3`; mesh's arith drops 400 lines and two dependencies. A test-only trait instance and a dead arm remain.
- **Test quality: 4.** Rows state what makes them red, and the four mutants I tried were red. One doc promise is unpinned and one comparison is tautological.
- **Doc and comment honesty: 3.** MINOR 1 and 3, an unqualified sentence at `triple_product`, a stale module header, and "the one decode" in the README.

## Style

Exercised Q1 (prose and constants sweeps, both run), Q2, Q3, Q4, Q5, Q6, Q7, Q8. For Q8 I read `dyadic.rs` and `ring.rs` end to end and `exact.rs` lines 1-270 and 540-870; not `harmonic_belly` (270-540) nor the tests past 870.

1. **Q1, sure.** `exact.rs:655-703` `old_line_side` is a self-declared "verbatim" copy of the body that still stands as `line_side`'s in-range path. The fix for a duplication mints one, in tests.
2. **Q3, sure.** The differential row's `held` comparison (`exact.rs:757-768`) compares `line_side` with that copy only where both run the same code. It cannot go red apart from the exact-sign assertion above it.
3. **Q3, sure.** `bounds_enclose…`'s width check allows three steps whenever `min(|lo|, |hi|) < MIN_POSITIVE` (`dyadic.rs:494`), which admits the under-range two-step case. The row cannot go red for MINOR 1.
4. **Q1, likely.** `det3` is "the one body", but the vector layer under it has no home: exact `cross`/`dot`/`sub` over `Dyadic` stand in `geom-brep/exact_dyadic.rs:22`, `implicit.rs:1376-1390`, `topo/props/quad_lane.rs:2511-2522`, the conic rows' `qdot`/`qscale`, and mesh's `arith.rs:99-110`. `exact.rs:706-718` `exact_side` writes the dot-of-cross a second time beside `exactly()`.
5. **Q1, sure.** `fn of / d / dy / q / exact (x) -> Dyadic { Dyadic::of(x).unwrap() }` is minted eight times (`exact_dyadic.rs:15`, `implicit.rs:1359`, `compensated.rs:308`, `props.rs:10551`, `quad_lane.rs:2502`, `test_support.rs:490`, `bvh/tests/ray.rs:358`, the conic rows' `q`).
6. **Q1, likely.** The conic rows keep `to_f64_report`, their own top-62-bit read of a dyadic, in a new `Reading` trait. geom-brep's `to_f64` was retired to `bounds()` in this same PR.
7. **Q1/Q6, likely.** quantity's decode and `ldexp` are disclosed by comment (`quantity/exact.rs:648`, `units.rs:227`: "its own… reads nothing"). They are shipped, and neither filed item lists them: a disclosure with no schedule. The comment reconciles two spellings because the home sits above one of its users.
8. **Q6, likely.** The test-only-decodes item is a work order, not a discharge: 14 sites, no unit named. It is a filed item, which is what Q6 asks. Its premise sentence is wrong by MINOR 2.
9. **Q6, likely.** The triple-product item keeps a second implementation because "topo's props rows pin volumes by `to_bits`". That is the tell `memories/output-stability-as-justification.md` names. The item says "by ruling"; I could not verify a ruling without reading threads.
10. **Q5, sure.** `exact.rs:1-14` still describes the module as error-free transforms "without any wider arithmetic type". It now exports a big-integer `Dyadic`, `ExactRing` and `decide`.
11. **Q5, sure.** `geom-core/README.md:17` calls `decompose` "the one decode of an `f64`", with the item's 14, step-import's and quantity's two still standing.
12. **Q7, sure.** `impl ExactRing for Expansion` (`ring.rs:155-191`) has no reader outside `ring.rs`'s tests. The trait doc holds its exactness by convention ("which its reader checks").
13. **Q7, sure.** `dyadic.rs` has two things named `scaled`: the method (`:137`, exact) and the free function (`:255`, rounding).
14. **Q7, unsure.** Mesh's `Iv` was a newtype with ring operations and a sign; it is now an alias of `DInterval`, so every interval method is reachable in the read. `Ring` is left as a one-method extension.
15. **Q7, unsure.** `plus`/`minus`/`times`/`negated` rather than `core::ops`, and `ExactRing for Dyadic` is six forwarding functions. Taste.
16. **Q2, sure.** `weight_scale.rs:22` and `polygon_orientation.rs:196` each keep a local `fn exponent` wrapper with its own `unreachable!`, a precondition held by the caller's earlier check.

Class note for 1, 4, 5, 6: all four are the same class, a duplication fix leaving or minting small copies in test code. Other places I would look: `crates/*/tests` and `interval-transcendentals/tests` for exact `cross`/`dot` helpers, which I did not sweep.

## Not run

- The pinned suites of geom-core, geom, geom-brep, topo, bvh, mesh and sweep: they ride the gate, whose state is above.
- A sign-flip mutant on `det3`; any mutant on `ratio_bounds`'s remainder or on `enclosed_sign`.
- Release-profile or isolated `read_bounds` timing; the timing above includes the fuzz row's own oracle.
- The earlier six-term mesh body the implementer measured at +20–40%.
- Whether the football row is red on main.
