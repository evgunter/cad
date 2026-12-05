# Confirming read: PR 8258 fix pass at `8c46b3392b` (merge base `ddcc86f33b`)

The branch tip was `8c46b3392b` when fetched. Unit commits since my review: `7e166c2e70`, `8c46b3392b`.

## Verdict: APPROVE-WITH-FIXES

M1 is closed by my own plants. One MINOR remains open in part (the plain-clippy lanes), demonstrated; the rest are notes. Nothing found against the conversion.

## My findings, on this head

| finding | state | by |
|---|---|---|
| M1 census passes production calls | **closed** | plants (a) `cfg(not(test))` and (b) ungated `test_support_plant.rs` both named and red; both controls red |
| m1 third red step | closed (2 red steps on run 47498182891, read from the log) | by slow-set moves, see D3 |
| m2 `allow` hides a call under plain clippy | **open in part** | D1 |
| m3 ZERO-dependency text | closed | `test-utils/Cargo.toml`, `lib.rs:66`, `quantity/Cargo.toml`, `docs/DESIGN.md` row reworded |
| m4 seeds | closed for the row I replayed | claim 5 |
| m5 fixtures | closed, wider than asked | claim 2, D2 |

## Findings

**D1. MINOR. A call still hides in the two plain-clippy lanes, three spellings and one place.** DEMONSTRATED, `sure`.
The scopes gate matches `#[allow(` / `#[expect(` naming `clippy::disallowed_methods`. Planted in `crates/stl/src/lib.rs`: `#[cfg_attr(not(test), allow(clippy::disallowed_methods))]`, `#[allow(clippy::style)]` (the lint's group), `#[allow(clippy::all)]`, each over a std call, plus two controls. The gate named one scope (the plainly spelled control) and plain `cargo clippy -p stl --all-targets -- -D warnings` named one call (the bare control): the three plants pass both. Separately, a `x.exp() + x.hypot(1.0)` added inside `interval-transcendentals/src/trig.rs`, under its existing pinned `#![expect]`: that job's `cargo clippy --all-targets -- -D warnings` exit 0, `cargo fmt --check` 0, gate OK. The gate header's "any other call is a plain clippy error in its job" is false inside the two trig modules, which is the interval scalar's backend. The pin counts scopes by name and does not read what a scope covers. In the lint job's crates the census catches all of these; this is the viewer on a full-tier run and `interval-transcendentals` only. Plants: `review-probes/fixpass-scope-plants-pass-gate-and-plain-clippy.patch`.

**D2. NOTE. "Nothing moved because the constants give the same bits" covers the constants only.** DEMONSTRATED, `sure`.
The twelve constant arguments I tried (`tan` of π/8, π/6, π/16, π/12, π/4, π/3; `asin` 0.6, 0.5, −0.25; `acos` 0.96, 0.4) agree bit for bit under glibc 2.39 and `libm`. Many converted fixture arguments are not constants: `arc_polygon`'s `cos`/`sin(2πi/n)` differ in 114 of 4,221 evaluations for n = 2..64, among them n = 3 (i = 2), 5, 6, 9, 10, 12 and `tan(π/2n)` at n = 11, 30. Those fixture bodies moved by an ulp. That no pin moved is shown by the diff (no golden, digest or pinned literal changes between `ddcc86f33b` and the head outside `work/`) and the hosted suites, not by the constants. The equality of the constants is stated in prose; no test holds it.

**D3. NOTE. The timing bar was met by moving tests to the slow set.** BY-INSPECTION, `likely`.
`8c46b3392b` adds `mesh cert::tests::cert_cone_bounds_the_true_deviation_on_triangles_built_to_break_it` to the slow set. That is the adversarial soundness row for `cert_cone`, whose `sin`/`cos` this unit respelled. It still runs when its file is edited and nightly.

**D4. NOTE. `CERTIFICATION_SITES` is keyed by (file, callee), not by enclosing function.** BY-INSPECTION, `sure`.
A count rise is red (planted `libm::sin` in `iso_arc_rate`: `3 libm::sin call(s), CERTIFICATION_SITES holds 2`). A site moved to another function of the same file, or one added as another is removed, keeps the count. "Held per (file, function, count)" reads stronger than what is held.

**D5. NOTE. The scope pin is 153 by the file's own sum (70 files), judged against the lane's 152.** EXECUTED, `sure`.
151 of them sit in crates the forced census already reads through any attribute; the pin does libm work only for the viewer (0 scopes) and `interval-transcendentals` (2). The rest is a per-file count of another door's scopes that conic work will now have to move.

**D6. NOTE. One seed row contradicts itself.** DEMONSTRATED, `sure`.
`work/germ/a-circle-of-radius-1500-…`: the bullet for `0x8b36961a61c3e5d1` says "1e-12: red → red (same failure text)" and the paragraph below gives a before/after that differ in `depth`'s last digit. The before/after is the true one (below).

## The claims

1. **Census: holds.** EXECUTED on the head: the two library passes over the workspace less viewer, census OK (19 crates, 7 certification sites); gate and its selftest OK. Planted in `stl` and run as the lint job does (`-p stl`): `cfg(not(test))` fn, ungated `test_support_plant.rs`, bare `hypot`, `#[allow]` fn, a `src/bin` binary, a local macro's expansion, a type alias (`PlantAlias::ln`), a fn pointer (`f64::log2`), a method reference (`.map(f64::atan)`): nine of nine named, exit 1. A `cfg(not(debug_assertions))` call was not named, as the header says. Not planted: a feature-gated item (the `--all-features` pass compiles it), a `test_support` module under the feature (the 73 converted sites reading zero is that case), a macro from another crate. The header's "cannot see" matches what I found; one thing it omits, `unsure`: on a scoped run a `macro_rules!` defined in an unselected crate reports its span in that crate's file and is dropped by the scope filter.
2. **Fixtures: converted; the reason given is partial (D2).** The all-features library pass reports no listed call in any `test_support` file. `step-export/tests/common/mod.rs` is converted (read, not linted by me).
3. **Scopes: plain spellings pinned; D1 for the rest.**
4. **Hosted reds.** Run 47498182891, kernel job, read from the log: (a) the flush union at 1e-12, (b) `raw_door_census` in the slow-set step; default ε and 1e-6 14,054 of 14,054. **(b) is red on the merge base.** EXECUTED on `ddcc86f33b`: `FAIL`, sixteen lines, `sweep/src/test_support/keyed.rs` 46, 132, 151, 304, 308, 338, 339 and `test_support.rs` 128, 1059, 1179, 1217, 1293, 1345, 1455, 2180, 2242. On the head: the same nine in `test_support.rs`, and `keyed.rs` 46, 135, 154, 307, 319, 349, 350 (shifted by the fix pass's edits). A main red; the PR carries a GREEN row for it.
5. **Seeds: the row I took holds.** EXECUTED, `a_circle_of_radius_1500_…` at 1e-12 on `ddcc86f33b` and the head: `0x8b36961a61c3e5d1` red → red, `depth 6.335210560086177e-4` → `…178e-4`, as the row's before/after says; `0x0ca449810f9ad01d` red → red, same text. The lane's eleven rows are a superset of the nine my first review traced. Not verified: the 28 functions, the moved tally, the other ten rows, the helper-in-another-file blind spot.
6. **The rest.** `libm_trig_is_reals_f64_trig`: passes clean; with `<f64 as Real>::cos` re-pointed at `f64::cos` it goes red (EXECUTED). It covers `sin`, `cos`, `sin_cos`, `atan2`, which is what the seven sites use. One list: the gate now reads `clippy.toml` and holds its shape with a floor of 25 (a hand-kept number, small). `for_node` is restored and `no-extra-real-bounds` narrowed with a selftest row (read only). Dependency wording: as m3.

## Class question

Two small mints: D4 (a count that excuses a swap) and D5 (a gate that counts a name across 151 scopes it does not need). The census itself no longer has one: no repeat count, no path class.

## Executed and only read

EXECUTED (glibc 2.39, own target directories): everything marked above. ONLY READ: the hosted log; the fix diff's fixture hunks; `step-export`'s builder; the viewer (not built); the other ten seed rows.
