(TESSLANE orchestrator) Closes `work/tesslane/the-exact-arithmetic-has-two-homes-in-five-copies.md` (P1), filed from both reviews of PR 9299: mesh's boundary read shipped the first exact big-integer dyadic beside four test-only copies and `geom_core::exact`'s predicates, each with its own decode of a float's bits.

## What is true after it

- **One exact dyadic**, `geom_core::exact::Dyadic` (`m · 2^e` over a big integer): `decompose` is the home of an f64's decode; the ring operations, the sign, exact scaling by a power of two, and outward f64 bounds at every magnitude (`bounds`, `ratio_bounds`, `magnitude_above`). A non-finite input has no dyadic (`of` returns nothing), and `-0.0` has one representation.
- **One exact-orientation door**: `det3 = dot(a, cross(b, c))` over the trait `ExactRing`, whose two instances are the interval filter and the dyadic. The vector layer (`sub`, `dot`, `cross`, `scale`, `negv`) has one home beside it. `line_side` is the f64 entry: Shewchuk's static filter, then the expansion, then the dyadic.
- **Every copy reads the home**, and its own body is gone: mesh `bounds/arith.rs` (its `Dy`, decode, `pow2`, bounds and vector helpers; mesh no longer depends on `num-bigint`), geom-brep `exact_dyadic` and the `implicit.rs` rows, the compensated decoder, topo `props` and `quad_lane` rows, geom-core `test_support`, `polygon_orientation`'s exponent, `weight_scale`, step-import `in_range`, mesh `cert::binade`. `Iv` in mesh is now an alias of the shared interval.

## What changed in behaviour

Nothing a mesh reads moved: mesh's instrumented interval and exact decision counts and its sequence hash are identical to main's in all six cells measured (the implementer's figures). Two things outside mesh did change, both toward the exact answer:

- `geom_core::exact::line_side` is three changes. (1) Where the expansion overflowed it used to answer nothing; it now decides, through the dyadic. (2) Where products fell below about 2^-300 the old sign could be wrong; it is now exact. (3) Some non-finite inputs used to answer "equal" through a zero test; they now answer nothing. Its one shipped caller outside geom-core is editor-core's pick (`resolve/pick.rs`), whose doc sentence is updated.
- geom-brep's test helper `gap` said "rounded up" and truncated. It now reads the dyadic's upper bound, so it is smaller than before by about 1e-12 relative above the subnormals. All three of its readers are tests.

## What it does not do, each on its own row

- `triple_product` keeps its six-term body beside `det3`'s: readers of its *components* exist (`harmonic_belly`, topo's `exact_polygon_volume`), so one body everywhere means re-baselining enclosures, which is a unit of its own (`triple-product-keeps-a-second-form-of-det3`, P3).
- Test-only helpers that decode an f64 from its own bits, the new `binade` row's oracle among them (`test-only-f64-decodes-read-their-own-bits`, P3).
- `quantity`'s decode and `ldexp` sit below geom-core and stay (`quantitys-f64-decode-sits-below-its-home`, P4).
- `Dyadic::bounds` is one step wide in the normal range and up to three below it (`dyadic-bounds-are-wider-than-one-step-below-the-normal-range`, P4, with the fix written).
- Found by the review, not this class: an f64 cut to k significant bits is written twice (`truncating-an-f64-to-k-significant-bits-is-written-twice`, P4).

## The sweep, and what it could not match

Swept over every crate's `src` for `leading_zeros`, `>> 52`, `frexp`, `ilogb`, `to_bits()` beside 1011/1022/1023/1074/1075, exponent masks and `log2`. The first sweep keyed on `>> 52` with `0x7ff` and missed two shipped reads spelled otherwise; the review found one and the re-sweep the other.

- moved: step-import `in_range`; mesh `cert::binade` (with a row holding it to the old mask bit for bit);
- kept and filed: `quantity` `exact.rs` `ldexp`, `units.rs` `over`;
- the home: geom-core `real.rs` `pow2`; `exact.rs` `low_bit` reads `decompose`;
- not a decode: the −1074 bounds in `kept_exactly` and `quartic_sign_algebra`; `sym/rational.rs` `leading_zeros` (an integer's length); `running.rs` (is x a power of two); geom-brep `props/quad/run.rs` and mesh `trimmed.rs` (mantissa truncation: the pair filed above); mesh `nurbs_cert.rs` (a `log2` mean);
- test modules: on the filed item;
- blind to: `crates/*/tests`, `tools/`, `demos/` (the reviewer grepped `src` and `tools` for f32 decodes and `log2` floors: none).

## Cost (the implementer's figures)

Release, best of three alternating rounds, main `4e892d66f1` against this branch on one machine (before main's rewrite of `cert.rs`, which is not on the boundary read's path):

| cell | main | here |
|---|---|---|
| cubes 1000 | 0.095 s | 0.090 s |
| fan | 8.14 s | 7.73 s |
| book | 0.877 s | 0.856 s |
| sphere 64×32 | 0.041 s | 0.042 s |
| sphere 200×100 | 0.452 s | 0.418 s |

An earlier six-term `det3` body cost mesh's read 20–40%; the dot-of-cross body is main's form and cost.

## Review

Single FULL review (claims to falsify and the style lane), then a delta read of the fix pass by the same reviewer.

- Review at `9490e5fa58`: APPROVE-WITH-FIXES, no MAJOR, 3 MINOR, 5 NOTE, 16 style. It ran 800,000 `line_side` draws against an independent exact sign, 600,000 exponent patterns, and four mutants.
- Fix pass F1–F17 taken, except three style findings argued down (the item's wording is not an output-stability argument; two matters of taste).
- Delta read: APPROVE at `9e11c1bcea`. It held the vector layer's operation order term for term, ran two more mutants (both red), and walked the new soundness argument in `line_side`'s doc step by step.
- Six small follow-ups from the delta read (G1–G6: two leftover copies of the vector layer, `scale`/`negv` and the |x| read given one home each, one list entry, one filed item, one sentence) are commit `749a8655af`, read by the orchestrator.
- Not taken: a test (`exact_side`) that repeats the dyadic arm's expression; the ring rows pin that determinant directly.

Mutations (the implementer's, all red): the cross sign; the dyadic's minus; the interval's int; the enclosure straddle; the dyadic arm answering nothing; the gate loosened; non-finite input not refused; eleven on `dyadic.rs`, among them a bound one ulp loose.

## Checks

Hosted, on the final code head `415258be0f` (the last commit after it is tracker text only): every job green except `test (kernel)`, which is red on one row at ε 1e-12, `sweep::all the_football_revolves::a_thin_lemons_lune_and_half_take_no_row`. That row is red on main and is on GREEN's slate (`work/green/main-red-a-thin-lemons-lune-refuses-limb-2-at-1e-12-on-60b1bd35595.md`); it is not this change's. The same job's default-ε and 1e-6 passes ran 15,097 of 15,097, and its 1e-12 pass 15,096 of 15,097. The demos' tour walk at ε 1e-12 passed, in 39 minutes.

Local, the implementer's, on the fix pass: fmt; workspace clippy with all targets and features; `scripts/run-gates.sh`; `work.py lint`; nextest `--profile ci` on geom-core, geom, geom-brep, topo, mesh, stl, bvh, quantity, editor-core and step-import, 14,807 of 14,807 at the default ε and at 1e-6 and 1e-12; the demos' clippy. On the merged tree: mesh, geom-core and step-import, 2,327 of 2,327. On the follow-up commit: fmt, clippy, the gates, lint, and nextest `--profile ci` on geom-core, geom, geom-brep and mesh, 5,699 of 5,699; after the second merge of main, topo's clippy and the `quad_lane` rows, 27 of 27. Not run locally: the Python suite; sweep's, profile's and persist's suites; the nightly lanes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B1cF4p5C8uaoTcK91p
