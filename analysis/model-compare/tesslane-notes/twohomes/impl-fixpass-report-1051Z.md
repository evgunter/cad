PR 9329 fix pass: frozen at 0acb547aac, with origin/main merged first and pushed once. I haven't waited on the hosted run.

CODE
- F1, done. step-import `recognize.rs` `in_range` reads `exact::exponent` (its subnormal arm `-1011 - leading_zeros` is the same value). The shape re-sweep found a second shipped read: mesh `cert.rs` `binade` masked the exponent bits. It now reads `exact::exponent` and `pow2`, with a row holding it to the old mask, bit for bit, over every f64 class and 2,000 random bit patterns, non-finite giving +∞ as before.
  - The item's premise sentence is corrected: shipped decodes are on the home except quantity's two.
  - HIT LIST, the sweep over every crate's src for `leading_zeros`, `>> 52`, `frexp`, `ilogb`, `to_bits()` beside 1011/1022/1023/1074/1075, masks and `log2`:
    - step-import `in_range`: moved.
    - mesh `cert::binade`: moved, with its row.
    - quantity `exact.rs` `ldexp` and `units.rs` `over`: kept, filed (F13).
    - geom-core `real.rs` `pow2`: the home.
    - geom-core `exact.rs` `low_bit` (reads `decompose`), and the −1074 constants in `kept_exactly` and `quartic_sign_algebra`: exponent bounds, not decodes.
    - `sym/rational.rs:99` `leading_zeros`: an integer's bit length, not an f64.
    - `running.rs:392` (is x a power of two): a mantissa-field predicate, not a value decode. Not this class.
    - geom-brep `props/quad/run.rs:631` and mesh `trimmed.rs:2419`: mantissa truncation to k bits, a bit manipulation, not a decode.
    - mesh `nurbs_cert.rs:758`: a `log2` geometric mean, not a decode.
    - Test-module hits (cone_fuzz, segment_fuzz, blossom, exact_q, cert tests): on the filed item.
    - Comments and constants only: `ssi/certify.rs:3555`, the `compensated.rs` comment, the `vec.rs` rows, `curves.rs:3532`, `solid_contain.rs:336`.
- F2, done. `exact::{sub, dot, cross}` over `ExactRing`, in ring.rs; `det3 = dot(a, cross(b, c))`.
  - Readers: mesh `arith.rs` (its own three deleted; same operand and summation order), geom-brep `exact_dyadic::cross`, the `implicit.rs` tests' `dyadic_dot` and `dyadic_cross`, topo quad_lane's rows' `sub`, `cross` and `dot`, the conic rows' `qdot`, and `exact_side` and `line_side`'s dyadic arm, which read `det3` and `sub`.
  - No site left; none differed in anything that matters. Mesh's instrumented hashes below confirm the interval order.
- F3, done. `impl ExactRing for Expansion` is removed, and the trait doc lists two instances.
  - The rows are re-posed: `triple_product_is_det3s_exact_value_within_its_range` (triple_product's value is `det3::<Dyadic>`'s on 2^±300), and `the_instances_agree…`'s expansion leg is now triple_product against the dyadic. `the_two_forms_hold_one_value_in_different_components` is gone with its subject.
  - The item's "What" and "What landing it takes" are re-worded with no instance assumed.
- F4: the arm was unreachable, so it is deleted. Inside the gate every nonzero coordinate is within 2^±300, so each of the expansion's 18 products is at most 2^900 and their sum can't reach f64::MAX. The comment at the gate says so.
- F5, done. `old_line_side` is deleted, along with the `held` comparison and its other three uses (the "earlier body" asserts). The differential row is `line_side_answers_the_exact_sign_and_refuses_what_is_not_a_point`.
- F6, done: the free function is `scaled_toward`.
- F7, done. The `Reading` trait is deleted.
  - The five rows that asserted on the approximation now compare exactly: `|F⁗| ≤ q(fourth)`, `q(lo) ≤ ex ≤ q(hi)`, F_n against `over` and `whole`, and `q(over) ≥ |F″(π)|`. The exact comparison is each row's claim; a bounds read would be one step looser.
  - `cmp_f64` became `cmp(&q(x))`. Margin and selection readings use `mag` (the bounds' upper |x|), and messages print `bounds()`.

DOCS, ROWS AND ITEMS
- F8, done.
  - `bounds()`'s doc lists each range: a double gives a point; the normal range two steps; [2^-1074, 2^-1022) three; (2^-1075, 2^-1074) zero and two; (0, 2^-1075] zero and one; past the range MAX and ∞.
  - The row's width check is now by the exact |v|'s range, plus a zero end below the least subnormal.
  - 3·2^-1076, its negation, and its `ratio_bounds` twin are pinned at (0, 2·2^-1074).
  - Item filed: `dyadic-bounds-are-wider-than-one-step-below-the-normal-range` (P4, E), with the floor/ceil fix written.
- F9, done. The pick.rs sentence now reads "`None` where a coordinate is not finite."
  - HITS for the old meaning near `line_side` ("out of reach", "overflow", "gives up"): pick.rs:2532 (fixed), and the triple-product item's "reads only the sign and `is_finite`" (fixed: sign only, within 2^±300). None else; the other "out of reach" and "gives up" hits in topo are unrelated.
- F10, done: `triple_product`'s sentence is qualified to every nonzero coordinate within 2^±300.
- F11, done. exact.rs's module header names `Expansion`, `Dyadic`, `decompose`, `ExactRing`, `decide` and `det3`. The README row calls `decompose` "the home of an f64's decode" and points at the two items listing the readers still on their own bits.
- F12, done: one sentence at `from_parts` (an unchecked i64, the caller's range), and one at `<Dyadic as ExactRing>::coord`.
- F13, done: filed `quantitys-f64-decode-sits-below-its-home` (P4, M).
- F14, done for 7 of 8 copies: `geom_core::test_support::exact`, aliased at geom-brep `exact_dyadic`, `implicit`, `compensated`, topo `props` and `quad_lane`, geom-core `stored_belly`, and the conic `q`. bvh `tests/ray.rs` keeps its own: bvh doesn't enable geom-core's test-support, and adding that edge is beyond this pass.
- F15, done for weight_scale: its wrapper is gone, and `exponent(top)?` replaces the wrapper and the `top == 0.0` check, since exponent(0) is None. polygon_orientation keeps its one wrapper: two call sites, and the wrapper states their precondition once.

MUTATIONS, re-taken and all red:
- R1, det3's cross sign (now in `cross`): 5 rows.
- R2, the dyadic instance's minus adding: 6 rows.
- R3, the interval int: 1 row. R4, the enclosure straddle: 1 row.
- R5, the dyadic arm answering None: 3 rows. R6, the gate loosened: 2 rows. R7, non-finite not refused: 2 rows.
- M1–M7 and M9 in dyadic.rs.
- M10, two steps up where one is promised under 2^-1075: red on the bounds and ratio rows (the bounds row could not go red for this before).
- F4's mutant no longer exists, since the arm is deleted.

MESH AGAINST MAIN, release, the same machine, main at 4e892d66f1:
- Instrumented interval/exact counts and the sequence hash are identical in all six cells, as before. For example, fan iv 83974818 / ex 3 / h cc3bc937df3446a9; book iv 14808180 / ex 0 / h 31549c08e7881b0c.
- Cost, best of 3 alternating rounds, main against here:
  - cubes 1000: 0.095 against 0.090 (−5%);
  - fan: 8.14 against 7.73 (−5%);
  - book: 0.877 against 0.856 (−2%);
  - sphere 64×32: 0.041 against 0.042 (+2%);
  - sphere 200×100: 0.452 against 0.418 (−8%).
  - cubes 125, a 10 ms cell: +33% in that run, but over 5 more rounds 0.0112 against 0.0100 (−11%). Noise.

RAN LOCALLY on 0acb547aac:
- fmt; workspace clippy --all-targets --all-features -D warnings; scripts/run-gates.sh; work.py lint;
- nextest --profile ci on geom-core, geom, geom-brep, topo, mesh, stl, bvh, quantity, editor-core and step-import: 14,807 of 14,807, at the default ε and at 1e-6 and 1e-12;
- demos tour and wild clippy: clean.
- A first `ci` attempt was OOM-killed compiling topo's tests. I reran it at CARGO_BUILD_JOBS=2 with 4 test threads.

NOT RUN: hosted CI on this head (pushed just now); the Python suite; sweep's, profile's and persist's suites; the nightly lanes.
