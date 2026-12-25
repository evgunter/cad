# Style review, PR 11126 (`from_computed` leaves the dual by type)

Frozen head `19693529468`, merge base `1b61fcd651c`. By reading. The gates were run; nothing was built.

**Verdict: APPROVE-WITH-FIXES.** There is no MAJOR. The type change is right, and it is the smallest one that keeps a dual out. What is wrong is prose that still gives the old answer, one gate left half-updated, and a rule whose "not yet" points at the wrong list. By its own body the PR does not compile until the witness unit lands (`Cell::chosen`), so it cannot merge before that.

## Findings

**1. MINOR, BY-INSPECTION. `crates/geom/src/places.rs:78-87` is false now.** It says that an `f64` read off a value view "re-enters only through `from_computed` or `from_f64`". In code open to a dual, `from_computed` now gives a `T::Value` and never a `T`. The ways back are `from_f64` and `from_place`, and `from_place` is not named. The same sentence is in the open row `work/scalar/dl5-3-says-a-selection-and-the-tree-holds-no-t.md:22-24`.

**2. MINOR, BY-INSPECTION. `crates/geom-core/src/real.rs:689-691` (`from_f64`'s doc).** "A computed value stays in `Self`, or enters through [`Real::from_computed`]". At a dual nothing enters `Self` that way any more. This is the doc read by someone choosing between the two methods.

**3. MINOR, BY-INSPECTION. The new README rule's *Not yet* names the wrong list** (`crates/geom-core/README.md:153-162`).
- The rule is now "a proposed value is given no tangent that nothing found". Its *Not yet* sends the reader only to `from-computed-sites.sh`.
- Through `from_computed` a dual can no longer break the rule. The breaches that remain go through `from_f64`, so the other gate lists them:
  - `pcurve_cache/projected.rs:1175-1186`: `held_param<T: SpanLocate>`, whose own marker says "a computed value, laundered".
  - `extent/near_run.rs:511-534`: `cut_middle` and `turned_span` read held ends down by `point_value()`, shift them, and enter them again.
- `Dual` implements `SpanLocate`, so the types allow a dual at both. I did not trace whether one runs there in production.
- `CLAUDE.md` asks for the gap to be marked beside the rule, with a link to its row. The rows exist: `work/inlane/an-edges-parameter-ends-enter-a-carrier-piece-as-constants` and `the-near-runs-cutter-lifts-its-f64-parameters-to-the-runs-scalar`.

**4. MINOR, BY-INSPECTION. The README now answers twice for a solved place.** Line 74: "A place claims a zero tangent". "*Which values*" (~144): "A solved value that is only evaluated at is a place". The new paragraph says that the call for "an evaluator handed a solved place" answers with no tangent. Both can be held, since a chosen place has a zero tangent and a solved one has none, but no sentence says so.

**5. MINOR, DEMONSTRATED. `scripts/gates/from-f64-allowlist.sh` got the regex and nothing else.**
- The header (97-102) and the comment (218-221) still describe only `-> Self`.
- No selftest fixture plants `-> Self::Value` (456 and 564 are `-> Self`). Only the real tree (`interval.rs:594`) exercises the new arm. The sibling gate got its comment and its clean fixture.
- One shape that the base refuses now passes; see point 5.

**6. MINOR, BY-INSPECTION. No row runs `from_computed` at a dual or at `Sym<Dual>`.** Nothing in the tree calls it there except `Cell::chosen`, which is leaving. So a wrong body in `Dual`'s impl (`dual.rs:875-880`) would stay green. `from_place` has two such rows: `a_place_at_a_dual_has_a_zero_tangent`, and `every_scalars_place_is_its_number_and_moves_with_nothing` in `sym/place_review_rows.rs`. A mutant would settle it, and that needs a build.

**7. MINOR, BY-INSPECTION. `predicate/allowance_rows.rs` header (5-9)** still says that the bound is "lifted through [`Real::from_computed`]" at all four scalars. Now it is `|x| x` at `f64` and `Dual::constant` at the dual. The new doc on `lifted` ("an unknown that nothing is proved over") is true at `Sym` only.

**8. MINOR, BY-INSPECTION. The row `work/scalar/from-computed-claims-a-zero-tangent-at-a-dual.md`.**
- "What is left, by mark" lists 6 sites and says that no dual reaches those owed. The gate counts 7. The missing one is `Cell::chosen` (`pair_section/ruling.rs:545-551`), which a dual does reach. The PR body says so and the row does not.
- The title and "## What" (line 17) still state the old impl in the present tense.

**9. NOTE, BY-INSPECTION. A dead section name in a doc comment that the PR extends.** `real.rs:754-755` cites the README section "Reading a bracket where nothing certifies", which was renamed on 2026-12-22 (`9c7282043d1`). The same dead name is at `real.rs:2531` and `dual.rs:1591`.

**10. NOTE, BY-INSPECTION. `from-computed-sites.sh` header (2-16)** says that every call but the door's and an impl's is owed. The gate and the README also have the `found` class. The PR edited inside this paragraph.

**11. NOTE, BY-INSPECTION. Stale before this PR, and about the same hazard:**
- `sole-bounds.sh:64-78` and `curve_pair/polish.rs:34`: the polished pair at a dual or at `Sym`. `polish.rs:95` and `:154` are now `Decide<Value = T>`, so no dual gets there, and at `Sym` the number is an unknown and not a literal.
- `real.rs:~2536` and `dual.rs:~1593` say that `mid`'s condition "currently fails". Its callers are `CertifiedBounds`, so no dual reaches it.

**12. NOTE, BY-INSPECTION. Other open rows that this PR makes stale:**
- `work/embedsmooth/a-duals-marks-leave-a-spline-beside-crease-unmarked-…:33-35` proposes a route through `from_computed` at the dual that no longer compiles.
- `work/certread/census-rows-whose-bracket-read-re-enters-…:24-42` cites a `Dual` doc that this PR removes. It also cites `crates/geom-core/tests/bounds_census.rs`, which does not exist.

## The five points

**1. The README paragraph against Ev's words.** Ev on PR 9223: "either that parameter is some quantized thing where the derivative really is 0 … or it should not have fake zeros in the first place".
- *Faithful* on the second half. The type as the means also has support that the PR does not cite: on PR 7155 Ev objected to "a runtime exclusion when we need a compile-time one".
- *More than Ev said:* the rule covers any tangent that nothing found, not only a zero. "A zero one least of all" is a ranking that Ev did not give.
- *Less than Ev said:* the quantized case is left out. DL5.3's "selection" holds it, and nothing points there.
- "A dual holds one only where…" can be read as "holds a zero one".
- It is a new bold principle in a ratified page, so the PR body should say which of Ev's words it rests on and where it goes past them.
- *Neighbouring sentences:* DL5.2 line 74 and "*Which values*" are finding 4. DL5.3 (209-211), "a number solved there and re-entered would claim a zero tangent", is still true, but now only through `from_f64` and `from_place`. **DL12 does not exist** in the tree: `docs/DUAL-DESIGN.md` has DL1 to DL6. That is a correction to the brief.

**2. Prose that relied on the old answer.** Made stale by this PR: findings 1, 2, 7, 8 and 12. Stale already: 9, 10 and 11. The code moved in finding 11, and there it moved to the safe side (the bounds got narrower). I found no prose that shows code drifting the unsafe way.

**3. The other ways to a fake zero.**
- *`Dual::still` / `constant` / `new` in production outside `dual.rs`: none is a fake zero.*
  - `editor-core/src/analysis.rs:703` is an authored axis that is not seeded, so its zero is true.
  - `curve_face/store.rs:553, 580, 581` hold the root still to read `∂F/∂p`, then build the dual with the solved tangent.
  - `UnitVec2::lifted` makes a constant jet. All its callers are tests or `test-support` code.
- *`from_place`:* eight steps have a bound that a dual meets, and each argues that it is a place. One is held by prose only: `on_carrier.rs:1899`, `at_a_point`. Its doc says that at a dual the rate is "that of the chosen parameter, another at another choice" and that callers must not read it.
- *`from_f64`: yes.* Finding 3's sites enter computed numbers as constants at a bound that a dual meets. They are marked owed. Others of the kind: `curves/nurbs.rs:1056`, `spline/knot_values.rs:243`, `closed_bound.rs:545`, `replace_face.rs:1813`.
- *Searched with:* `rg` for each name over the production sites that `scripts/gates/production_sites.py` gives (`crates/*/src`, `demos/*/src`), then each site and its marker read.
- *What that cannot match:* an alias (`let f = T::from_f64`), a helper that takes an `f64` and returns a `T`, a macro's expansion, `share` / `integer` / `station` fed a cast, and whether a caller's number was found or chosen.

**4. The tests that changed.**
- None lost what it was for. In `allowance_rows` the new lifts have the bits of the old ones at each scalar.
- `plan_inputs.rs`, `in_place_agrees`: it runs at `f64`, `Interval` and the two duals, and **never at `Sym`**, so the brief's account of it is wrong and `from_f64` loses nothing. The `Sym` row is `one_unknown_per_entered_value`; it keeps `from_computed` and both its scalars.
- `mate/value.rs` gained `Value = T` on three fixtures. The use that I saw is at `f64`. I did not list every instantiation.
- *A row for what is new:* only the `compile_fail` and its passing twin. They pin the signature well. Nothing pins the value (finding 6). The row in `value_view.rs` does not see this change: it reds on `Self::Value` in and `Self` out, and `from_computed` takes an `f64`, so it stays green with the old signature.

**5. The gates' `-> Self(::Value)?`.** I planted probes in a scratch copy and ran the base and head scripts on them.

| Planted, with a `scalar` marker where the gate wants one | base | head |
|---|---|---|
| `from-f64`: trait default `from_computed -> Self::Value`, after an `impl Real for` in the same file | refused | **passes** |
| `from-f64`: `from_f64 -> Self::Value` in an `impl Real for` | refused | passes |
| `from-computed`: `from_place -> Self::Value` in an `impl Real for` | refused | passes |
| `from-computed`: `from_computed -> Self::Value` under `impl NotReal for` | refused | passes |
| `from-computed`: trait default `-> Self::Value` | refused | refused |
| `from-computed`: free function `-> T::Value` | refused | refused |

- The first is the only real widening. `from-f64-allowlist.sh` does not reset `under` at a `trait` item, and its sibling does. The gate's header discloses that gap (line 152), and the base already passes the `-> Self` form of it. By reading, the planted code would compile.
- Rows 2 and 3 are a scalar's own impl under another spelling, so nothing hides there. Row 4 comes from the unanchored `Real[ \t]+for`; no trait in the tree has such a name.
- Nothing new hides **silently**: rows 1, 2 and 4 still need a `scalar` marker that a reviewer reads. No site in the tree uses any of these shapes.

## Style

Questions exercised: Q1 to Q8. ★ marks the ones that matter most.

- ★ **Q5/Q8, likely.** This door is closed and the one beside it is open. The E0308 that a caller now gets goes away with `T::from_f64(x)`, which compiles and gives the same fake zero. Only a marker gate stands there. Neither the PR body nor the row says that this way stays open. *Class:* a number that a computation found, entered by a method whose contract is "exact constant" (point 3's `from_f64` list).
- ★ **Q4, sure.** Docs that name the way back from an `f64` to a scalar were not swept when the answer changed: findings 1, 2, 7 and 8. *Class:* prose that lists a function's callers or routes at a distance from the function.
- ★ **Q3, likely.** The new behaviour is pinned by type and by no value (finding 6). *Class:* an impl body that nothing calls.
- **Q1, sure.** At a scalar open to a dual, `T::from_computed(x)` and `T::Value::from_computed(x)` are two spellings of one call. `from_f64` and `from_place` answer at `Self`, so of the three embeds this one alone changes scalar.
- **Q7, likely.** The reason given against a `where` bound on the method ("a body that nothing may call") holds for the chosen form too, since nothing calls the dual's body. It does not separate the two designs.
- **Q2, likely.** `at_a_point`'s "takes the value and never the rate" is an invariant held by a comment.
- **Q2, likely.** `dual-doors-only-through-the-record.sh` does not see `Self::still(..)` inside a generic `impl … for Dual<B, D>`. `curve_face/store.rs` is one and is on no list, so a new one could write a fake zero unseen.
- **Q7, unsure.** `rows` in `allowance_rows.rs` takes `at` and `lifted` side by side with one type, so a swap compiles. Interval and `Sym` pass the same function for both.
- **Q6, sure.** The two disclosed deviations (the stub, the wait for the witness unit) are each scheduled by a row. Nothing is left without an owner.
- **Q4, sure.** One gate was updated in full and its sibling in the regex only (finding 5). *Class:* a rule copied between two gate scripts.

## Executed

- On the head: `from-computed-sites.sh` (17 marked, 7 owed), `from-f64-allowlist.sh` (98 owed), `dual-doors-only-through-the-record.sh`, `sole-bounds.sh`, `pin-cites-an-open-row.sh`. All pass.
- `--selftest` of the first two: OK.
- The six probes above. The base `from-computed-sites.sh` also refuses the head's own clean fixture (it now plants `-> Self::Value`), so I read the refusal at the planted line only.

**Not executed:** any build, test, doctest, clippy or mutant, and the whole of `run-gates.sh`. So these stay unchecked: the PR's test counts, "one error, at `Cell::chosen`", the E0308 row, and that the first probe's code compiles.

## Deviations

- The probes ran in the scratchpad and are deleted. The worktree is unchanged (`git status` clean). Nothing was posted or pushed.
- Two corrections to the brief: DL12 does not exist, and the in-place row never ran at `Sym`.
