# Review: PR 8258 `oneround/system-libm` at `7004d9a6d9043eac8dd45f21149cf5d3b52732ff`

Full review (claims C1–C9 and the style lane). Diff reviewed: `git diff d196c12ea6 7004d9a6d9` (72 files, +793/−103, confirmed).

## Verdict: APPROVE-WITH-FIXES

The conversion itself holds up: every respelling I read keeps its arguments and function, no workspace rlib and no kernel function in a linked release binary imports an inexact system-libm function, and a byte-level differential of everything the demo tour stores (85 STL, 85 STEP, 1,788 files in all) shows no moved bit. What does not hold is C2 as stated (two planted production calls pass every lint-job command), the PR body's account of the hosted run (three red steps, not two), and two "ZERO dependencies" statements the diff makes false. None of the fixes needs the conversion redone.

## Findings

### MAJOR

**M1. The guard passes production calls: two plants land green through every lint-job command.** DEMONSTRATED, `sure`.
On the frozen head I planted, in `crates/stl/src/lib.rs`:

- (a) `#[cfg(not(test))] pub fn plant_not_test(x: f64) -> f64 { x.sin() }`. Clippy reports it once (the `lib` target only; the test harness compiles it out), and the census reads "reported once" as test-only code (`scripts/system_libm_census.py`, `if times < 2`). This is production-only code by construction, and it is the shape the census is least able to see. The census header's WHAT IT CANNOT SEE lists `not(debug_assertions)` and `not(feature = ..)` but not this one: `not(test)` code *is* in the lint job's build and is still passed. The tree has such items today (the PR body counts 5 `not(any(test, feature = "test-support"))` items; none calls a listed function now).
- (b) an ungated `pub mod test_support_plant;` whose file `crates/stl/src/test_support_plant.rs` calls `x.tan()`. Reported twice, then classed as a fixture by its path alone (`FIXTURE = /test_support(?:_\w+)?(?:\.rs|/)`) and "listed, not held". The discriminator is the file name; the property it stands for is the `cfg(any(test, feature = "test-support"))` gate, which nothing checks.

With both plants in the tree: lint-job command 1 (`cargo clippy -p stl --all-targets --all-features -- -D warnings --force-warn clippy::disallowed_methods`) exit 0; command 2 (the same, JSON) exit 0; `system_libm_census.py --check`: `OK: no production call into the system libm (1 crates checked); 1 in 1 test-support fixture files, not held`, exit 0; `system-libm-calls.sh` OK; `conic-centre-reads.sh` OK. A control (`x.hypot(1.0)`, ungated) and an `#[allow(clippy::disallowed_methods)]` fn were both named and red, so the instrument was live. `--force-warn` is what lets (a) through: it downgrades each root's `deny` to a warning that `-D warnings` does not raise (the CI comment says so), so in the lint job the census is the only thing standing, and no other job runs plain clippy over the kernel crates. Plants: `review-probes/guard-plants-pass-ci.patch`, `review-probes/test_support_plant.rs.txt`.

Class: any rule keyed on "how many times was this span reported". `scripts/conic_centre_census.py` shares the rule and, I expect, hole (a); I did not plant there.

### MINOR

**m1. The hosted run on the frozen head has three red steps, and the PR body (and this brief) name two.** DEMONSTRATED (red CI row, read from the log), `sure`.
Run 47458223085, job `test (kernel)`: step 11 `test (default eps …)` is red with all 14,000 tests passing, on a timing bar: `geom-brep curve_face::rows::every_door_name_carries_a_listed_prefix costs 0.301 s (… bar: added or edited in this diff: 0.25 s)`. Steps 13 (ε 1e-12, the flush union) and 15 (slow set, `raw_door_census`) are the two the body names; the job's own summary step lists three rows. The bar applied is the "added or edited in this diff" one, so this red is drawn by this diff's token match, whatever the test's cost. I timed the test alone, interleaved, three rounds: base 1.381, 1.376, 1.445 s; head 1.410, 1.462, 1.461 s (my dev build, not CI's shape), so the diff does not slow it; I did not trace which token matched. `gate ok` is red on it either way. The body also cites run 47455017180 on `34e370db7`, not the frozen head's run.

**m2. An `#[allow(clippy::disallowed_methods)]` hides a call wherever only plain clippy runs.** DEMONSTRATED for the mechanism (plain `cargo clippy -p stl --all-targets -- -D warnings` on the planted tree named plants (a) and (b) and was silent on the `#[allow]` fn), BY-INSPECTION for where it applies, `sure`.
That is the viewer on every `TIER=all` run (`--workspace --exclude viewer`; the viewer job is plain clippy) and `interval-transcendentals` (plain clippy in `interval.yml`, and outside the census altogether: `file.startswith("crates/")`). The viewer holds 18 of the 91 converted sites. The PR body's "the viewer job's plain clippy holds it through the root's deny line" is true of an unannotated call only. Today the viewer has no such scope (grep: the two root `deny` lines only).

**m3. Two crates documented as having no dependencies now have one, and the text was left standing.** BY-INSPECTION, `sure`. A SILENT deviation.
`crates/test-utils/Cargo.toml:11` reads "ZERO dependencies, deliberately. This crate is a LEAF" directly above the new `libm = { workspace = true }`, and line 20 "Nothing here either: the harness is plain `std`"; `crates/test-utils/src/lib.rs:66` "Being a LEAF with ZERO dependencies is the other half of the point"; `docs/DESIGN.md:2484` (the companion table) "A dev-dependency with ZERO dependencies"; `crates/quantity/Cargo.toml:10-14` "a leaf crate with no dependencies". The layering argument survives (libm is below everything), but the stated invariant is now false in four places, one of them DESIGN.md, and the PR body does not mention it. `test_utils::pinned_red` still says "This crate depends on nothing".

**m4. The "nothing pinned moved" comparison could not see pinned fuzz streams, and the claim is worded past what it measured.** BY-INSPECTION for the instrument, DEMONSTRATED for the draw rate, `likely`.
Both sides ran with `CAD_FUZZ_SEED` set. `test_utils::fuzz::pinned_sweep` and `pinned` take the environment seed over their own when it is set (`crates/test-utils/src/fuzz.rs:263`, "OVERRIDDEN by CAD_FUZZ_SEED — exploring, not the pinned gate"), so every pinned-seed fixture ran on a different stream than the one it pins, on both sides. Separately, the new `log_uniform` changes the last bit of about one draw in ten: 377–409 of 4,000 draws at four ranges and four seeds (`review-probes/draws/main.rs.txt`), first changed draw at index 6–12. So "a pinned seed draws different points" is measured true, and the body's closing "Every pin this diff could move agrees on both machines" rests on pass/fail of suites that either overrode the pins or (hosted) skip the slow set. Consequence not measured per row: at least nine OPEN tracker rows record a `CAD_FUZZ_SEED` whose test draws through `log_uniform` (`work/cpair/a-window-reading-…`, `work/cpair/a-touch-window-fuzz-seed-…`, `work/germ/a-circle-of-radius-1500-…`, two in `work/pcert/`, `work/onehome/a-circle-lane-search-…`, `work/sect/a-spline-bounded-wall-island-…`, `work/embedchart/a-corner-curves-return-…`, `work/clear/rect-jet-…`); a recorded counterexample at ε 1e-12 may no longer be the same input, and no row was told. The one pinned text I ran is unmoved (below, C4).

**m5. The fixture exception is ranked P3 with "which pins read these is not swept"; four of the fixtures feed byte goldens, digests or bit pins.** BY-INSPECTION (source tracing, not run), `likely`.
See C3 for the table. The red this class produced (PR 7985) was exactly a fixture's std trig under a pin.

### NOTE

- **n1. The certification exception is 44 files wide, not three.** The census admits `libm::` trig anywhere in any `CERT_IMPORTERS` file (44 listed; 5 sites in 3 files use it today) and anywhere in `real.rs`. "Five sites, those files" is today's count, not what is held. BY-INSPECTION, `sure`.
- **n2. Nothing ties `libm::sin` to `<f64 as Real>::sin`.** They are the same function today (`real.rs:3051`, and `sin_cos` is `(libm::sin, libm::cos)` at `:3035`; `libm::sincos` agreed with the pair on 2,000,000 of 2,000,000 inputs). The five `#[expect]` reasons say "the same function"; no test or gate does. If `Real`'s f64 impl changes, the certification sites stay behind silently. `sure`.
- **n3. `atan2-sites` now exempts three more whole files** (`real.rs` 4,026 lines, `k_stats.rs` 3,312, `sym/point.rs` 937). The count rose 61 → 64 (base and head gate runs), so nothing was hidden today; a later raw `atan2` in those files is unread. `sure`.
- **n4. GREEN's fixture row lists 72 sites and omits `seamless_cone_band_on`** (`crates/topo/src/test_support_fixtures.rs:327`, `atan`); the census prints 73. BY-INSPECTION, `likely`.
- **n5. The dependency explanation is incomplete.** In the linked release tour binary the one non-demo caller of an inexact system-libm function is `num_bigint::biguint::convert::to_radix_le` → `log2` (`convert.rs:682`), a `Vec::with_capacity` estimate for decimal conversion, not an integer-root guess. Harmless (capacity only), but not the reason given. `sure` for the caller, `likely` for harmless.
- **n6. The local conic census reds on the frozen head as the author says** (`crates/topo/src/region.rs geom::Curve3::circle: 1 production use(s) of a frame mint, pinned at 0`; reproduced) while the hosted lint job passes. The new census shares the counting rule, and the author's own row says why hosted differs is not measured. A rule whose answer depends on how often a diagnostic repeats, with an unexplained difference between two machines, could in principle under-count as well as over-count. `unsure`.
- **n7. A pinned-red row is red on base and head alike:** `geom-brep curve_pair::pose::window::oracle::a_window_reading_the_dense_distance_contradicts_is_pinned_red` (slow set) fails at the default ε on `d196c12ea` and on the frozen head with the same text; the pin expects `radius: 457.44658154992277` and the tree prints `radius: Size(457.44658154992277)`. Not this unit's, and not in the author's list of 21 (their runs overrode its seed). DEMONSTRATED, `sure`.
- **n8. The PR body's local tables are of an older tree.** They were taken at `6cd202bdd` against the pre-merge head; the real merge base is `d196c12ea`, 251 commits later, and commit `3e6f07eed` (the certification-file respelling) came after the merge. Only the hosted run covers the frozen head. `sure`.

## Claim by claim

**C1 (no production call reaches the system libm): holds, with stated limits.**
EXECUTED: `nm -u` over all 66 rlibs of a dev, no-feature build of the workspace less viewer: only `num_bigint` (`cbrt exp log log2`), `num_integer` (`cbrt exp log`) and `spade` (`asin`) import an inexact name; no workspace rlib does. Linked check, which the rlib table cannot give: the release `demo-tour` binary on base imports `acos asin atan atan2 cos cosh exp2 hypot log log10 log2 pow sin sincos sinh tan tanh`, on head `acos asin atan2 cos cosh hypot log2 pow sin sincos sinh tan tanh`; disassembly of the head binary gives 28 (caller, function) pairs, 27 in `demo_tour::` scene code (out-of-workspace roots set `disallowed_methods = "allow"`) and n5's one. A kernel function inlined into a `demo_tour` caller would be charged to the demo; I did not rule that out per site.
ONLY READ: `spade`'s `sin`/`cos`/`powf`/`asin` are in generic refinement and interpolation code; mesh's rlib imports none, so none is instantiated there. The kernel has no `nalgebra`/`simba` dependency, and `num_traits` is used only for `Signed`/`ToPrimitive` (`sym/rational.rs:27`); note `num_traits::Float::sin` would reach std (the `std` feature is unified on by `num-bigint`) and clippy would not see it. `libm` is pinned `=0.2.16` by `interval-transcendentals`, and every lockfile agrees. The exact list (`sqrt`, `mul_add`, `%`, `rem_euclid`, `powi`, `to_degrees`): I agree by inspection; Rust never contracts `a*b+c`, `powi` at a constant and at a variable exponent use the same square-and-multiply order, `to_degrees` is one multiply by a compile-time constant.
NOT DONE: release/`ci`-profile rlib tables, `pncad-py` with `python` (the no-feature cdylib imports nothing), the viewer and wasm32. The `--all-features` clippy census covers `python` and `budget` (0 production calls, 19 crates).

**C2 (the guard): falsified in part.** M1, m2. Also EXECUTED: empty input → red ("no package"); 200 KB truncation of a red run → red; a stream with artifacts and no messages → green, which is right only because the step's `cargo clippy` exit status guards it (`shell: bash` runs with `-eo pipefail`). "Errs toward red" is true of double reporting. Not the only blind spot: M1(a) is the opposite error.

**C3 (fixtures).** `test_support_impl` is the only test-support module a production build compiles (`debug_assertions`); it is 165 lines with no transcendental and no call into the fixture files. No non-dev edge enables `test-support`. ONLY READ, via source tracing of the 73 sites:

| fixture | std call | feeds |
|---|---|---|
| `elbow_path` (`sweep/src/test_support.rs:1150`, `tan(π/8)`) | bulge of `swept_elbow` | byte-golden STEP (`step-export/tests/export.rs:574`), mesh digest (`mesh/tests/d9_mesh_goldens.rs:447`) |
| `rod_chord_at` (`:2069-2073`, `atan2`, `tan`) | D-profile bulges | `editor-core/tests/edit_placement_corpus_bits.rs:147` pinned bits |
| `narrowed_boss`, `domed_boss` (`test_support/keyed.rs:269, 286`) | dome bulge | `to_bits()` equalities in `sweep/tests/ring_clearance_forms.rs:335, 406` (arithmetic from bulge to reading not traced) |
| `arc_polygon` (`:2704-2708`) | n-arc circle | a bit-level claim about its own rounding (`review_closed_chain_junctions_r1_probes.rs:497`) |

Twenty of the 73 take a constant argument, so each is one double per libm. Special-position verdicts (flush, in-band, tangent) hang off `CylFrame::tilted`, `wedge_on_a_block_top`, `fin`, `sunk_on_an_edge` and the hole-meeting fixtures. `step-export/tests/common/mod.rs` builds the byte-golden corpus with std trig directly, outside the 73. On recorded seeds: m4.

**C4 (nothing pinned moved): true of what I measured, for a different reason than agreement.**
EXECUTED: the two libms differ by one ulp on 3.1% (`sin`, `cos`), 3.8% (`tan`), 6.0–7.6% (`asin`, `acos`, `atan`), 17.8% (`atan2`), 13.8% (`hypot`), 8.8–9.8% (`pow`), 9.6% (`exp`), 2.0% (`ln`), 1.7% (`log10`), 0.04–0.09% (`log2`, `exp2`), 0% (`cbrt`) of 2,000,000 inputs each, glibc 2.39 against `libm` 0.2.16. `log2(2^k)`, `exp2(k)` and `log10(10^k)` are exact in both. So the sites do compute different bits. Yet the release demo tour, base `d196c12ea` against the frozen head: 1,788 output files (85 STL, 85 STEP, the UV charts, `scenes.json`, the assembly documents) and the 780-line narration with its mass properties are byte-identical. The converted sites on those paths feed counts, steps and bounds (a `ceil`, a certified sag, a pad), not stored coordinates, and the difference rounds away. The pinned-red window-oracle text (17 digits, pinned seed, through `log_uniform`) is also identical on both (n7). I found nothing a user stores that moved, so no re-baseline was owed on this evidence. Not measured: solved mate poses (`chain_turns` now reads `libm::hypot` and `Real::atan2`), the viewer's renders, the 12,889/5,900/938 suite counts (ONLY READ).

**C5 (interval enclosures): the premise is wrong; nothing changed.** `interval-transcendentals` gains two `#![expect]`, one root `deny` and a manifest `allow`; no evaluation changed. It called the `libm` crate before and after, for `sin cos tan asin acos atan atan2` only, each padded by `PAD_ULPS`; it has no `hypot`, `pow`, `exp` or `log`. The oracle job (`cargo test --release --features oracle-inari`, 60 tests, `certify_{sin,cos,tan,asin,acos,atan,sqrt,atan2,powi,arith,constants,exact_ops}`) covers that crate against MPFR and nothing in the kernel. What did change implementation is kernel certification code at `f64` that reads a point `sin`/`cos` unpadded (`speed.rs` `iso_arc_rate`, `harmonic_range`, `harmonic_extremes`; `on_built.rs` `arc_on_circle`, "read as exact"; `mesh/src/cert.rs`). Those assumed no stated bound before and assume none now; both libms are within an ulp, so I see no enclosure made worse. BY-INSPECTION, `likely`.

**C6.** n1, n2, and Style S1.

**C7.** Bit for bit: yes. `mid_param(a, b)` is `(a + b) * 0.5` (`geom-core/src/param.rs:46`), the same operation as `0.5 * (a + b)`; the `for_node` hoist only names three pure values. Both are slightly worse to read and exist to step around a regex. Gates EXECUTED on head: `atan2-sites` 64 (base 61), `from-computed-sites`, `from-f64-allowlist`, `certification-doors` (44 files), `no-extra-real-bounds`, `system-libm-calls` and its selftest: all OK. No count moved downward.

**C8.** m1. From the log: ε 1e-12 `Summary … 14000 tests run: 13999 passed (1 slow), 1 failed`, the flush union at `carrier_endpoint_end`, enclosure `[0, 1.3642420526593924e-12]` (the panic text does not name the scalar); slow set 95 run, 1 failed, the sixteen lines in `sweep/src/test_support{.rs,/keyed.rs}`, neither file touched by this diff. Doc-tests ran after the red steps: 235 passed, 0 failed (editor-core, mesh, viewer, pncad, verbs are excluded from that step). The run tested the merge ref (`Merge 7004d9a into 6eb9ab4a05`). The lint job printed `system_libm_census OK: … (19 crates checked); 73 in 5 test-support fixture files, not held`. I did not re-run the author's bisection of the flush union. Timings follow.

Timings, EXECUTED: `benches` `tessellate/*` (criterion, this 4-core box), base `d196c12ea` and the frozen head, three rounds interleaved (base-head, head-base, base-head), raw readings in `review-probes/tessellate-bench-interleaved.txt`:

| row | base (3 rounds) | head (3 rounds) | head/base, round by round |
|---|---|---|---|
| `washer/1e-4` | 3.47, 3.33, 3.32 ms | 3.81, 3.61, 3.41 ms | +10%, +8%, +3% |
| `washer/1e-6` | 227.8, 204.9, 200.1 ms | 224.4, 224.9, 200.3 ms | −1%, +10%, 0% |
| `torus/1e-3` | 3.02, 2.76, 2.85 ms | 3.06, 2.93, 2.78 ms | +1%, +6%, −2% |
| `torus/1e-4` | 32.7, 28.4, 28.6 ms | 31.4, 29.4, 28.3 ms | −4%, +4%, −1% |

Three of the four rows scatter around zero. `washer/1e-4` reads slower on head in all three pairings (+3 to +10%), which is at the bench header's "~5% is noise, ~10% to believe" line: a small cost there is possible and not shown; `unsure`. I did not reproduce the author's first-pair 18–31%. The timing-bar test of m1 is not slowed by the diff.

**C9.** Converting every workspace library is the better state; the guard is per root and a held-out site would cost more than its respelling. What it reaches: the viewer's sRGB table (23 of 256 `u8 → linear f32` entries change, 24 of 2^24 `linear → u8` encodes change, no round-trip failure under either libm), the dolly factor (`exp` differs at 9 of 101 notch counts by an ulp), `tan(fov/2)` (identical at the eight common fields of view I tried). None of that is a displayed digit. `quantity`'s `log10` feeds an estimate that `decade` corrects. The python binding has no site. Rows: the two GREEN rows and the CENSUSREAD evidence match what I read in the log and reproduced (n6); the MSOLVE note matches the diff; n4 for the fixture row.

## Spec deviations

- Reported: clippy census chosen over the row's `nm -u` gate (with a table of what each cannot see); scope widened from kernel crates to every workspace library; fixtures listed, not held; two sites restructured for textual gates.
- SILENT: m3 (the ZERO-dependency statements); m1 (the third red); M1(a) (a blind spot not in the census's own list); the fixture row's count (n4).

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 in part: I read `scripts/system_libm_census.py`, `scripts/gates/system-libm-calls.sh` and the new `clippy.toml` block whole; of the large touched sources (`real.rs`, `speed.rs`) only the regions around the sites.

- **S1 (Q1, Q2).** Trig at `f64` now has three spellings held by three instruments: `Real::sin` (clippy), `libm::sin` in 44 certification files (census, reading another gate's list), and std's in fixtures (nobody). `crates/geom-brep/src/pcurve_cache/speed.rs:120, 612, 657`, `crates/step-import/src/on_built.rs:273`, `recognize_curve.rs:865`: the same `#[expect]` reason four times, each asserting "the same function". `certification-doors` rule REAL says it exists to keep a certification file off `Real::is_poison` "and the transcendentals"; the exception satisfies its regex by naming the transcendental directly. One gate forcing a second spelling that another gate then admits reads as the rule wanting one home. `likely`.
- **S2 (Q1, the structural-fix trap).** The function list is written twice by hand: `clippy.toml` (58 entries) and `INEXACT`/`LIBM_TRIG` in `scripts/gates/system-libm-calls.sh:42-43`, and the gate checks the first against the second. A function in neither (a newly stabilised method) is seen by nothing. A lane closing an unguarded class added a hand list and a gate that agrees with it. `sure`.
- **S3 (Q1).** Three notions of "fixture file" now coexist: the census's `/test_support(_\w+)?(\.rs|/)` with a one-entry exception list, `atan2-sites`' `^test_support` or `_rows.rs`/`_fuzz.rs`, and `raw_door_census`, which reads the same files as production (the red the author filed). `scripts/system_libm_census.py:68-73`, `scripts/gates/atan2-sites.sh:106`. `sure`.
- **S4 (Q3).** The census selftest exercises `census()` only; `main()`'s "no package" refusal and the `held` filter by crate have no case, and the once-reported production call (M1a) is encoded in the clean fixture as correct behaviour (`scripts/system_libm_census.py:143`). The gate's selftest plants dropped entries, never a call. `sure`.
- **S5 (Q2).** `crates/editor-core/src/eval/mod.rs:4068-4072` and `crates/mesh/src/nurbs_cert.rs:756`: code shaped by a gate's regex, with the reason only in the PR body. A reader of `for_node` has no way to know why `shift` is hoisted. `likely`.
- **S6 (Q4).** m3 is this question's first sub-case (the doc rotted, the code is right), except for DESIGN.md's row, which is a ratified table and wants a sentence from someone who can change it. `sure`.
- **S7 (Q5).** The census docstring says "no production call, in any workspace crate"; it holds crates under `crates/` that the run selected, less viewer on a full run, less M1's shapes. `scripts/system_libm_census.py:18-20`. `sure`.
- **S8 (Q6).** The fixture exception is disclosed and has a row, but the row has no owner and P3, and says its own sweep is not done; by this lane's rule that is disclosed and thinly scheduled. `likely`.
- **S9 (Q7).** `crates/step-import/src/on_built.rs:301`: `(libm::sin(theta), libm::cos(theta))` re-derives by hand what `Real::sin_cos` documents as a deliberate choice of two calls over `libm::sincos`. Bit-equal today; it is the copy that will not follow. `likely`.
- **S10 (Q7).** `clippy.toml`'s reasons point `f64::powf` at `libm::pow` and `f32::powf` at `libm::powf`, and `f64::ln` at `libm::log`; fifty-eight near-identical lines where the differences that matter are easy to miss. Taste. `unsure`.

## Ratings

- Idiom and structure: **4**. The respellings are mechanical and argument-faithful; the two gate-shaped restructurings and the three-spelling state cost a point.
- Test quality: **2**. The guard's own tests cannot go red on the two shapes that pass it, and the selftests never plant a call in real code; the "nothing moved" evidence is pass/fail under an overridden seed.
- Doc and comment honesty: **3**. The blind-spot table is unusually candid; against that, four "ZERO dependencies" statements left false, a blind-spot list missing the hole that matters, and a hosted account one red short.

## Executed and only read

EXECUTED (glibc 2.39, the pinned toolchain, own target directories): the lint job's forced clippy over the workspace less viewer and both censuses on its JSON (0 production, 73 fixture, 19 crates, judged against the author's same figures); the plants of M1/m2; six gates and one selftest; `nm -u` on 66 dev rlibs; release builds and full runs of `demos/tour` on base and head with a byte comparison of 1,788 files; disassembly of the head tour binary; a 2,000,000-input bit differential per function; the draw differential; the viewer-site probe; the pinned-red window-oracle row and the timing-bar row on base and head; the `tessellate` benches on base and head, interleaved.
ONLY READ: the hosted run's logs (through a delegated reader, with the decisive lines re-read by me for the timing bar); the fixture and seed tracing (delegated, source only, nothing run); the author's suite counts, bisection and bench table; the viewer's `app` clippy; wasm32; PR 7985.

Brief premises corrected: the run is red on three steps, not two tests (m1); the interval lane evaluates no `hypot`, `pow`, `exp` or `log` and was not re-pointed (C5); the certification exception is as wide as `CERT_IMPORTERS` (n1).
