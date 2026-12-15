one-exact-dyadic: FULL REPORT. Head 9490e5fa58, frozen for one reviewer.

THE TYPE: `geom_core::exact::Dyadic`, in crates/geom-core/src/exact/dyadic.rs. It is `m · 2^e` over BigInt; equality and order are by value.
- Construction and parts: `zero`, `of(f64) -> Option`, `of_f32 -> Option`, `int`, `from_parts`, `parts`.
- Arithmetic and sign: `plus`, `minus`, `times`, `negated`, `abs`, `scaled(n)` (exact ·2^n), `sign`, `is_zero`.
- Bounds: `bounds() -> (f64, f64)`, and `ratio_bounds(num, den) -> Option`.
- Free functions: `decompose(f64) -> Option<(neg, mantissa, exponent)>`, the one decode; and `exponent(f64) -> Option<i32>`.
- `of` returns None on NaN and ±∞ (D9: no panic on input), and a zero of either sign is `zero()`.

THE DOOR, in crates/geom-core/src/exact/ring.rs:
- `trait ExactRing { coord, int, plus, minus, times, negated }`. Its doc states what an instance guarantees: an interval encloses, a dyadic is exact, an Expansion is exact while its precondition holds.
- Instances: `Dyadic`, `DInterval` (interval-transcendentals, which geom-core already depends on), `Expansion`.
- `det3<R>(a,b,c)`, the one body: b×c, then the dot with a, 9 products.
- `enclosed_sign`, `decide(iv, exact)`, `enclosure(&Dyadic)`.
- Shape 1, `exact::line_side` on f64, calls Shape 2's body: its dyadic tier is `det3::<Dyadic>` (exact.rs, `exactly`).
- `triple_product` keeps its six-term Expansion form, by ruling E. Its doc says why, and it is filed as `work/tesslane/triple-product-keeps-a-second-form-of-det3.md`.
- mesh's predicates read the door: `pred::orient` is `det3(q−t0, t1−t0, t2−t0)`; `line_side`, `turn` and `jump` call `det3`. mesh's private `Ring` is now `ExactRing` plus its own `held`.

EACH COPY AND WHAT REPLACED IT:
- mesh `bounds/arith.rs`: Dy, decode, pow2, scaled and bounds are deleted. `Dy` and `Iv` are aliases of `Dyadic` and `DInterval`; `sign!` reads `exact::decide`. mesh no longer depends on num-bigint or num-integer.
- geom-brep `exact_dyadic.rs`: its type is deleted. `sin_cos` and `cross` remain, over Dyadic.
  - `Dy::to_f64` is gone. FINDING: `implicit.rs` `gap` said "rounded up" but truncated, with its exponent clamped at −1070, so it was wrong in the subnormals. It now reads `bounds().1`. Its `(1 + 1e-12)` existed only to cover that truncation and is removed. The new row: 3·2^-1074 was read 16× too large before.
- geom-brep `implicit.rs` tests' second Dyadic (with `sqrt_bracket`): now Dyadic; `sqrt_bracket` is a local function.
- geom-core `test_support::stored_belly`: Dyadic. The oracle is still independent of the Expansion code it checks.
- topo `props.rs` and `props/quad_lane.rs` row types: Dyadic.
- geom-brep `ssi/compensated.rs` test decoders: Dyadic. The row's named mutation, the `4u²` term dropped, is still red.
- Shipped decodes: `Rat::of_f64` and `exact::low_bit` read `decompose`; weight_scale's and polygon_orientation's `exponent` read `exact::exponent`.
- pow2: mesh's folds into `geom_core::pow2`. That one is exact on [−1074, 1023], gives 0 below and ∞ above; mesh's shifted out of range, but no caller reached that.
- quantity `units.rs` decode and `exact.rs` `ldexp`: kept, with a comment at each site. quantity is a leaf below geom-core.
- TYPE copies the item missed: bvh `tests/ray.rs`'s i128 Dyadic, and geom `conic/polynomial_rows.rs`'s Q. Both are now Dyadic.
  - FINDING: `Q::to_f64_report` is kept as that file's own reading. One row there asserts on that approximation (`ex <= fourth`), and its value is unchanged.
- The test-only decode helpers and the rationals' decodes are not this unit (ruling B). They are filed as `work/tesslane/test-only-f64-decodes-read-their-own-bits.md`, with 14 sites each marked oracle (stays, and why) or helper copy.

BEHAVIOURAL DIFFERENCES BETWEEN COPIES:
- Non-finite input: decoded silently as garbage by mesh, geom-brep and topo props; asserted by test_support and quad_lane; None from Rat and low_bit. Now one door returns None, and rows show each reader's answer is as before.
- −0.0: the value was the same everywhere, with exponent 0 or −1074. Now one representation, with a row.
- `to_f64` and `gap`: above.
- No other difference in rounding, subnormals or infinities between the copies.

THE BEHAVIOUR CHANGE (PR-body paragraph): `geom_core::exact::line_side` now answers the exact sign of `dir · ((p − o) × (q − o))` for every finite input, and `None` only where a coordinate is NaN or infinite. Before, it answered `None` where a product overflowed. It also answered a wrong sign, usually `Equal`, where products fell below the normal range (any coordinate under about 2^-300): at 2^-385 scale it was wrong in 199,921 of 200,000 drawn cases. And it answered `Some(Equal)` for some non-finite inputs through its zero test. Inside 2^±300 it answers exactly as before. Its one shipped reader is editor-core `resolve/pick.rs` `side_of`. `crossed` there already refuses a triangle whose f64 normal or ray direction is not finite, and its own f64 crossing overflows at the magnitudes where `line_side` used to give up. On the far-ray case I built, pick misses as before.

THE BOUNDS' THIRD STEP, traced: in `dyadic.rs` `scaled`, below the normal range, `let r = steps * pow2(-1074)` rounds the exactly scaled value to the NEAREST subnormal, and `r.next_down()` / `r.next_up()` then steps outward once. So lo lands on ⌊s⌋ or ⌊s⌋−1 and hi on ⌈s⌉ or ⌈s⌉+1: three steps at most. Floor and ceil there would give one. In the normal range the width is at most two steps: `lower` and `upper` give floor and ceil of the top 64 bits, and `+ dropped` can add one ulp. The doc of `bounds()` now states this as principle and current means.

MESH AGAINST MAIN, the same machine:
- Decisions: I temporarily instrumented `decide` in both trees (never committed) to count interval-decided and exact-decided signs and hash their sequence. Over the cost cells the counts and hashes are identical. For example, fan iv 83974818 / ex 3 / h cc3bc937df3446a9, the same on both sides. So the same predicates are decided by the same tier, with the same signs, in the same order.
- d9 goldens: main re-pinned the five tilted digests (PR 9159, `0bfbbfb65e`), and the merge brought that in. Both d9 rows pass on this head against main's committed digests, so this unit moves none. Until that merge, my tree gave the same five wrong digests before and after every change. The mesh, stl, bounds and fuzz rows are green.
- Cost, best of 3 per round, release 3 rounds and test profile 1 round, main 0b779be07c against this head:
  - release: cubes 125, main 0.0113–0.0116 against 0.0105–0.0123 here (−7%, best against best);
  - release: cubes 1000, 0.098–0.110 against 0.102–0.116 (+4%);
  - release: fan 2000, 7.82–8.05 against 7.63–7.92 (−2%);
  - release: book 200, 0.88–1.06 against 0.88–0.95 (−1%);
  - release: sphere 64×32, 0.038–0.045 against 0.041–0.042 (+7%);
  - release: sphere 200×100, 0.42–0.50 against 0.42–0.49 (−1%);
  - test profile, one round each: cubes +4% and +2%, fan 0%, book +9%, sphere 200×100 +1%;
  - test profile, sphere 64×32: +13%. That is a single sample on a 0.25 s cell, where main itself varies ±15% between rounds here; flagged.
- What I tried: the six-term det3 was +20–40% (sent to you), and `#[inline]` alone did nothing then. With the dot-of-cross body the book still lost 12–25%, from the interval instance's calls across the crate boundary. `#[inline]` on the DInterval impl recovered it.

MUTATIONS, each run and the source restored:
- dyadic.rs: M1 subnormal decode given the implicit bit; M2 `plus` lifting by the wrong side; M3 a step outward on an exact subnormal; M4 no step on an inexact one; M5 the remainder ignored (it survived mesh's old rows); M6 the dropped bits ignored (also survived mesh's old rows); M7 a subnormal exponent read as normal; M9 no zero arm. All red.
- ring.rs and exact.rs: R1 det3's cross sign; R2 Expansion `minus` adding; R3 an interval int rounded past 2^53; R4 an enclosure deciding a straddle; R5 no dyadic fallback; R6 the expansion trusted below 2^-300; R7 a non-finite input not refused. All red.

FUZZ ROWS: dyadic-ring, dyadic-bounds, dyadic-ratio, det3-triple-product, det3-instances and line-side-differential.
- Each logs its seed in every assertion message: "reproduce with CAD_FUZZ_SEED=0x… CAD_FUZZ_EFFORT=…", from `test_utils::fuzz::replay()`. That is how I replayed both hosted reds.
- 40 random seeds at CAD_FUZZ_EFFORT=50 were all green (293 s), as were both CI seeds.
- The two hosted reds:
  - The bounds row's tightness claim: test bug, fixed and pinned.
  - The NaN-bits row: removed. No row of mine compares `to_bits` on a draw that can be non-finite. The `to_bits` comparisons left are on finite decodes (dyadic.rs decode table, f64 equality) and none in ring.rs.

WHAT RAN:
- Local, on 9490e5fa58:
  - fmt;
  - workspace clippy `--all-targets --all-features -D warnings`;
  - all scripts/gates;
  - work.py lint;
  - nextest `--profile ci` on geom-core, geom, geom-brep, topo, mesh, stl, bvh, quantity and editor-core: 14,312 of 14,312;
  - 1e-6 and 1e-12: 6,125 of 6,125 on geom-core, geom, bvh, mesh, stl, quantity and editor-core, plus 516 of 516 filtered on geom-brep and topo;
  - demos tour and wild clippy: clean.
- Local, at 1e-6 earlier: two geom-brep slow rows red, both main's, with work/green items.
- Hosted: on 9490e5fa58, `gate ok` is red only on the inherited `sweep::all the_football_revolves::a_thin_lemons_lune_and_half_take_no_row` at 1e-12. Every other job is green: lint, test (app), the slow set, python, demos, the tour at 1e-12, tools, wasm, corrupt input, step export and sym. Kernel ran 14,998 tests per ε. The closure run is green.
- Builds: a cold release build of mesh's graph took about 17.5 min here; a geom-core change rebuilds the workspace in 3–5 min.

README RE-WORDED: crates/geom-core/README.md "Exact arithmetic" row now names exact/dyadic.rs and exact/ring.rs. The other roots' lockfiles drop mesh's num-bigint and num-integer.

ITEMS: filed `test-only-f64-decodes-read-their-own-bits` (P3) and `triple-product-keeps-a-second-form-of-det3` (P3, M). `exact-line-side-could-decide-past-overflow` was filed and is now deleted: closed by this unit, and it was never on main.

WRONG IN THE BRIEF OR THE ITEM:
- The item's six sites were about 22 in all.
- "triple_product's Expansion path as the door's fast case" could not hold with one body without slowing mesh, or without moving harmonic_belly's and topo's enclosure bits: rulings D and E.
- The old `line_side` doc's "the one loss inside the range … no coordinate within 2^±300 reaches" was true, but the door then answered silently wrong below that range.
