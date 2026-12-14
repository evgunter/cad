# Fix list 2: PR 9209, the fitted chart image enters at its door (SCALAR)

The delta review of frozen head `71ba777228` (range `de9475eb00..71ba777228`) is appended verbatim below. It found no MAJOR. Every item here is the orchestrator's ruling.

**How to work.**
- Same branch, same PR. `docs/prompts/implementer-discipline.md` binds, the foreground rule included.
- When you are done:
  - push;
  - confirm a run started;
  - report by send_message to the orchestrator.
- The same reviewer then re-runs its finding-1 probe on your head. No other re-review is planned.

## Rulings

1. **Finding 1 (MINOR, demonstrated): an alias bypasses the census and the seal. TAKEN.**
   - **The census reads names, not call shapes.**
     - Any mention of `admit_net` or of the seal module in a file not listed fails the gate. That includes a `use`, a `use … as`, and a path.
     - So does any `impl … Sealed for`, in any spelling (through an alias module too).
     - The reviewer's probe must go red: the aliased `net_door`, `seal::Sealed for Nothing`, and the `Lift::of` lift.
   - **The seal's name says what holds it.** A module any crate can implement is not a seal. Either make it one, if every implementor is in the crate that declares it, or rename it so its name and doc say that the census closes it, not the type.
   - **The `Lift::of` path.** A fit's `f64` net lifted through `map_scalar` with `Lift::of` spells no `from_` token, so the from-computed census cannot see it.
     - Sweep production for `Lift::…of(` and for `map_scalar(` applied to a net, and give each hit a disposition (discipline §5).
     - Then either make a gate forbid that spelling outside a listed set, or say in the gate's header why it cannot.
   - **The gate's header says what its pattern cannot match.**
   - **The class: every token census in `scripts/gates` is blind to `use … as`.** Check which censuses forbid it (the reviewer suggests none do). File one row on the program that owns `scripts/gates` (`python3 scripts/work.py territory --files -` says which), at P3, listing the censuses and what each misses.
2. **Finding 2 (MINOR, demonstrated): `EXACT_TUBE_PROVED` is reached by no row. TAKEN.**
   - Build a row that reaches the refusal, at the function's own level with a hand-built input if no public input reaches it, and give it a mutant: the reviewer's mutant (the `return Err` removed) must go red.
   - If no input of any kind can reach it, say why in one line at the site.
   - Either way, correct the body's sentence that `spline_pair_arc_rim` asserts it.
3. **Finding 3 (MINOR): the duplicate tracker row. TAKEN.** Delete this PR's `…-at-1e-12-at-5de68847c.md`. Add whatever evidence it holds that main's `work/green/main-red-three-sweep-sliver-and-section-end-rows-red-at-1e-12-on-b1dd121d96.md` lacks, as a dated section on main's row.
4. **Note 4 (pre-existing): a stored fit is labelled `Stated`.** `Pcurve::General` cannot tell a fit from a stated net. That is the question the parked row `work/scalar/an-admitted-fit-is-a-pcurve-arm-of-its-own.md` answers.
   - Add a dated evidence section there, naming the readers of the label: `Walked::into_certified`, the refusal relabel in `decision.rs`, and `boolean/spline_known.rs`. Trace what the last of these does with it.
   - No code change in this PR.
5. **Note 5: seven re-pointed rows accept either outcome. TAKEN.** Pin each row to the outcome it takes today, the one the body records, so a flip turns it red.
6. **Note 6: the `Sym` list covers the first half only. TAKEN.**
   - List the second half's mint-order moves too (the certificate now runs inside the walk, at derivation).
   - Run the `sym|revalue|golden` rows to completion: `setsid`-detached locally, or by `probe.yml` on hosted CI. Then back "five fail, all main's" with the names and their failures on main.
7. **Note 7: `seam_face`'s new `None` is unpinned. TAKEN.** Add a row.
8. **Style.**
   - **Five spellings of `takes_the_general_lane`.** Give it one home that all three crates' tests reach (`test_utils`, if it can see the types). If it cannot, say why.
   - **`entered` ends in `unreachable!`.** Fail-loud on a defect is the house rule. Keep it, with its doc stating the invariant that makes the arm unreachable: only `admit_net` builds the token.
   - **`certify_general`'s cost on every rowless call.** If cheap, time one existing fixture before and after and put the figure in the body. Otherwise leave it.

## The review, verbatim

# Delta review — PR 9209 at frozen head `71ba777228` (range `de9475eb00..71ba777228`)

## Verdict: APPROVE-WITH-FIXES

No MAJOR. The second half does what it says: the mint's fit goes through `admit_net` inside `certify_general`, there is one spelling of the lift, and the walk sees only the admitted row. Both fast sets are green apart from main's own three sweep reds at 1e-12. Three things still need a fix or a ruling: the census is bypassed by an aliased import (finding 1), the new exact-tube refusal is reached and pinned by nothing (2), and the PR files a duplicate of a tracker row main already has (3).

## Findings

1. **MINOR — DEMONSTRATED — the ENTRY census and the seal are bypassed by an alias, and a fit's net can still be lifted without the token.** (`sure`)
   - Probe, appended to `crates/geom-brep/src/pcurve_cache.rs` as a production module:
     - `use geom_core::solved::admit_net as net_door;` then `net_door(&x, |c, lift| Ok(lift.enter(*c)), |_| Ok(Nothing))`;
     - `use geom_core::solved::net_certificate_seal as seal; struct Nothing; impl seal::Sealed for Nothing {}`;
     - `fit.map_scalar(|x| geom_core::lift::Lift::<f64, T>::of(&geom_core::lift::Embed, x))` on a `NurbsCurve2<f64>`.
   - Result: all 74 `scripts/gates/*.sh` green (`from-computed-sites` still reports 131), and `cargo check -p geom-brep` finishes with only dead-code warnings.
   - Why: the census regex needs the literal tokens `admit_net(` and `net_certificate_seal::Sealed for` (`from-computed-sites.sh`, `net_entry_sites`). The seal module is `pub` (`solved.rs:302`), so any crate can implement it for its own type. `NurbsCurve2::map_scalar` takes any closure, and `Lift::of` spells no `from_` token.
   - What does hold: the literal shapes are closed. `|_| Ok(())` does not compile, `NetLift { .. }` does not compile, and a plain unlisted `admit_net(` call reds (gate self-test, 5 ENTRY cases, green).
   - The gate's header says "This census does [close either roster]" and does not say what its pattern cannot match.

2. **MINOR — DEMONSTRATED — the new `EXACT_TUBE_PROVED` refusal is reached by no row and pinned by none.** (`sure`)
   - `edge_nurbs.rs:1968-1979`. Mutant: the `return Err(Unsupported { what: EXACT_TUBE_PROVED })` removed. 53/53 green over the pair, arc-rim and net-entry rows with `--ignore-default-filter`.
   - The PR body says "`spline_pair_arc_rim` asserts none does". That file is unchanged in the range and names neither the constant nor `Unsupported`; its rows assert `TubeNotOneArc` on their own fixtures.
   - This is an `Ok` → refusal change on an input class nobody has produced. Your claim 5 expected a row to reach it; none does, and the body says so.

3. **MINOR — BY-INSPECTION — duplicate tracker row.** (`sure`) After the merge the tree holds two open rows for the same three sweep reds: `work/green/main-red-three-sweep-sliver-and-section-end-rows-red-at-1e-12-on-b1dd121d96.md` (main's, from BOXFINISH, `f69720b7fa`) and this PR's `…-at-1e-12-at-5de68847c.md` (`a17dc88fd3`).

4. **NOTE — BY-INSPECTION — claim 7 confirmed; pre-existing and outside the diff.** (`sure`)
   - `topo/src/pcurves/mint.rs:431-438`: where the body already stores a row, `derived_pcurve_of` returns `ChartImage::Stated { pcurve: cache.pcurve().clone(), .. }` and drops the stored certificate. A stored fitted `General` row is therefore labelled `Stated`; `Pcurve::General` cannot tell a fit from a stated net.
   - Readers of the label:
     - `Walked::into_certified` (`decision.rs:49-56`): not `Certified`, so `certify_walked` re-certifies it at the caller's band, through `fitted_door` → `certify_stated_image` (the stated door at `T`; the net is already at `T`, so no lift).
     - The refusal relabel (`decision.rs:826-831`): a `Stated` refusal keeps its own term instead of becoming the lane's gap.
   - Nothing certified rests on the label. The one consequence is the wording of a refusal on a stored fit, which `FittedLane::general_image`'s doc says is "never a tolerance offer" for a fresh fit.
   - `boolean/spline_known.rs:101` also calls it; I did not trace that reader.

5. **NOTE — BY-INSPECTION — seven re-pointed rows now accept either outcome.** (`likely`) `takes_the_general_lane` returns true for an admitted `General` row or for an undecided incidence refusal. A fixture that flips between the two no longer reds any of them. The body records which outcome each takes today, but the rows do not pin it.

6. **NOTE — BY-INSPECTION — the body's `Sym` list covers the first half's moves only.** (`likely`) The second half also moves mint order: the general image's certificate now runs inside the walk, at derivation, so its unknowns and the certificate's `from_computed` bounds are minted before later walk items' feet. I could not confirm the body's "five fail, all main's": my own run of the `sym|revalue|golden` rows timed out at 560 s with no result.

7. **NOTE — BY-INSPECTION — `pcurve_of` changes from `Ok` to `Err` on an in-band rowless spline half, with no row on `seam_face`.** (`likely`) Disclosed. It is the right direction under DL5.2 (a seam was being read off an unadmitted image), but the new `None` in `seam_face` is unpinned.

8. **NOTE — DEMONSTRATED — the admit-where-derived order is pinned by two rows only.** (`sure`) Under `fit-walked-unadmitted`, exactly `general_lane_rows` ×2 go red; topo's other 5085 fast rows pass.

## Claims

1. **Rulings 1–9 done as ruled — held, with two exceptions.**
   - 1: sealed bound, compile-fail doctest, test door, census with self-test: done. See finding 1 for its limit.
   - 2: `NetLift` token, private field: done.
   - 3: moves listed, nothing re-baselined: done for the first half; see finding 6.
   - 4: both docs fixed, and the doc comment is back on `in_band_rim_rows`: done.
   - 5: doc paragraph and typed refusal: done, but unreached (finding 2).
   - 6: fast rows for the incidence, residual and pair lanes: done.
   - 7: sweep list extended: done.
   - 8: hand copy dropped, `entered_in_lane` gone (`entered` is now infallible and panics on a defect), both citations corrected: done.
   - 9: body says it rides 9200: as expected.
2. **`B` sealed and the token unconstructible — held literally, falsified as a closure.** Doctests: `|_| Ok(())` fails with E0277, `NetLift { .. }` fails with E0451, the dual fails with E0277, the `Interval` twin passes. The path that still works is finding 1.
3. **The census reads every caller — falsified for an aliased caller** (finding 1). The four production callers and five certificates are exactly the tree's (my grep matches the rosters).
4. **The second half — held.** `general_image_lane` returns `NurbsCurve2<f64>`; its marked lift is gone; `from_computed` appears once for nets, inside `admit_net`. `entered` has four production call sites, all inside an `admit_net` builder. The producer sweep, rerun, finds no other lift.
5. **The pair lane — partly.** Typed refusal: yes. A row reaches it: no. `pair-enters-one-image`: the two pair rows red, the other 2901 geom-brep fast rows green. The residual rows stay green under that mutant, which is expected, and have no mutant of their own.
6. **`Sym` — partly** (finding 6). No row was re-baselined.
7. **`derived_pcurve_of` — confirmed, pre-existing** (finding 4).
8. **`gate ok`'s reds are main's — held.** At merge base `0a5da9b4c5`, built clean: the three sweep rows fail at 1e-12, and `lift_agreement_rows::no_file_outside_the_mint_pins_a_chart_branch` fails. The same four fail at the head, and nothing else does. The PR's diff touches none of the census row's files. I did not compare the failure messages byte for byte.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 not done: I read the delta and the functions it touches, not a whole file.

- **Q1** `takes_the_general_lane` — three new copies (two topo test files, one sweep test file) beside two older ones in `geom-brep/src/pcurve_cache/*_rows.rs`: five spellings of one predicate. (`sure`)
- **Q1/Q2** `from-computed-sites.sh` `NET_ENTRY_CALLERS` / `NET_CERTIFICATES` — the fix for an uncensused door is two hand-written lists plus a regex. It is the shape the style brief warns about (a hand census closing a hand list), and it does not say what the regex is blind to. (`sure`)
- **Q5** `solved.rs:302` — a module named `net_certificate_seal` that any crate can implement is a seal in name; the doc is honest about it, the name is not. (`likely`)
- **Q3** `net_entry_rows` residual rows — no mutant is named for them; I did not try one. (`unsure`)
- **Q7** `edge_nurbs.rs:3916` — `entered` now ends in `unreachable!` where it returned a typed error. Fail-loud is the house rule, but a production panic replaced a refusal on the strength of a doc argument. (`unsure`)
- **Q7** `certify_general` now costs a full fitted certificate on every `derived_pcurve_of` / `pcurve_of` call on a rowless spline half, where it cost a fit. No row measures it. (`unsure`)
- **Q4** `mint.rs:2082-2089` — `fitted_door`'s doc still describes the stated image's `None` lane; still true, since it calls `certify_stated_image`. (`likely`, no change needed)
- **Class note.** Finding 1's alias hole applies to every token census in `scripts/gates`; I would check whether any of them forbids `use … as` on a censused name.

## Executed

- Fast sets at the head, `--profile ci -p geom-brep -p geom-core -p topo -p sweep -p editor-core`: default ε 15792/15792; `CAD_TOLERANCE_EPS=1e-12` 15789/15792, the three reds being main's sweep rows.
- Merge base `0a5da9b4c5`, clean build: those three sweep rows at 1e-12 (3/3 red) and the topo census row (red). The census row at the head: red.
- Mutants at the head:
  - `pair-enters-one-image` over geom-brep's fast set: 2 red.
  - Exact-tube refusal removed, over pair, arc-rim and net-entry rows including slow: 53/53 green.
  - `fit-walked-unadmitted` over topo's fast set: 2 red.
- The alias probe: all 74 gates, plus `cargo check -p geom-brep`.
- `solved` doctests (6) and `certify_general` doctests (2): green. `from-computed-sites.sh --selftest`: OK. `work.py lint`: ok.

## Not executed

- The slow set, apart from the rows named above. The `sym|revalue|golden` run at the head timed out without a result.
- The five Sym rows on main, clippy, hosted CI, the editor-core corpus diff.
- Two fast-set builds were OOM-killed and one merge-base build ran out of disk; each was re-run to completion, and the numbers above are from the completed runs.
- I read no PR comments.

## Rows pushed

None; `scalar/review-fitted-chart-r1` was not created.

## Deviations

- **Test-only `FittedLane::fit`** (disclosed): acceptable, `#[cfg(test)]`.
- **`decide_admit` census rides 9200** (disclosed): as ruled.
- **The exact-tube arm has no row** (disclosed, but worded as if a row asserted it): owes a row or a scheduled follow-up.
- **Silent:** the duplicate tracker row (finding 3); the second half's `Sym` order (finding 6); the accept-either loosening is described as "the rows now assert that the lane is reached" (finding 5).
