# Review, PR 9653 `boxfinish/place-node` @ 93e1fcef07 (base 984fda1259)

**Verdict: APPROVE-WITH-FIXES.** The node kind is a sound instance of the decision on every path I could exercise: 10 of 12 mutants of its arms go red (6 under the PR's own rows, 4 more under rows I pushed), the door through a place agrees with every sampled member over 2,466 random asks (87 decided through a place, 0 conflicts), and the main column the PR did not take reproduces the designers' figure. Fixes: one name-keyed map that reads a place at another leaf's number (M1), rows for the arms that have none (M2), gate holes (M3), stale standing text (M5, M6). No MAJOR demonstrated on a production path.

## MAJOR
None. M1 becomes one if a route exists that carries a place node between two leaves that both mint its name; I found none and did not prove there is none.

## MINOR
**M1. `Session::places` is keyed by the place's name alone, so the normal-form method reads a place made in another leaf at this leaf's number. DEMONSTRATED** (`sym/scalar.rs:315` insert, `sym/signed.rs:358-365` read; `sure` of the behaviour, `unsure` it is reachable). Two leaves of one `DriveMemo` each mint a place at the root scope's first ordinal, 0.3 then 0.7 (`mint.rs`: "two sessions mint the same names, and may bind them to two numbers"). A margin made in leaf 1, `x(x+1) − (x²+x) + (p − 0.5)`, is −0.2 at every member; asked in leaf 2 the door answers **Positive**: first order (which reads the node's payload, 0.3) straddles, then `enclose_form` looks the name up and finds 0.7. The PR table's "a node served from the drive memo into another session has no entry there, so that method declines (conservative)" holds only where the serving leaf never mints that name. That rests on `mint.rs`'s content-key argument, written when a name carried no number and a collision cost a false identity, not a misread enclosure; `mint.rs` is untouched and still speaks of `Sym::opaque` only. Row: `review_a_place_made_in_another_leaf_is_not_read_at_this_leafs_number`, RED at the frozen head, in its own commit.

**M2. Four arms of the node have no row; the PR's three rows see 6 of 12 mutants. DEMONSTRATED.**
| mutant | PR's rows | mine |
|---|---|---|
| place keyed by its bits | red (`the_identity_test_keeps_a_place_an_unknown`) | |
| identity test reads the number / place is a literal | red (same; + `a_place_re_values_to_nothing` for the literal) | |
| both door methods decline; `Sym::from_place` opaque (all steps reverted, at `Sym`) | red (`a_place_reads_as_its_point…`) | red |
| re-valuation reads the number | red (`a_place_re_values_to_nothing`) | |
| **first-order walk alone declines a place** | green | red: `review_an_invalid_value_is_decided_through_a_place_at_first_order` |
| **`enclose_form` reads no place / `places` never filled** | green | red: `review_the_normal_form_reads_a_place_the_first_order_reading_leaves_open` |
| **`Dual::from_place` with a unit tangent** | green | red: `dual::tests::a_place_at_a_dual_has_a_zero_tangent` |
| **point reading gives a place no value** (`point.rs:151`) | green | none: survives |
| **`keeps_an_opaque_atom` not counting a place** | green | none: survives |
The first survivor is the unit's own subject: the junction's value is invalid, so the normal form is never asked and the first-order read of the place under `Domain::Checked` is the only thing that lifted 21 invalid asks. The PR's door row is "red when both door methods decline", i.e. it cannot tell that path from the other. A single step reverted to `from_computed` in its own crate is seen by the gate only (PLACE "calls from_place nowhere" + UNMARKED), by no test.

**M3. The PLACE rule has holes its KNOWN GAPS do not list. DEMONSTRATED** (planted in a throwaway tree, gate run each time):
- GREEN: a `#[macro_export] macro_rules!` whose body is `<$t as Real>::from_place($x)` written after `at_place` in `geom/src/places.rs`, used from `geom-brep` (the site is credited to "the last fn before it").
- GREEN: `pub static ENTER: fn(f64) -> Interval = |x| …from_place(x);` after `anchor_step` in `extent.rs` (same cause).
- GREEN: a second private `fn split` in another impl in `topo/src/spline_trim.rs` calling `from_place` on any value (steps are keyed `file:name`).
- GREEN: a `pub fn from_place<T: Real>(x) -> T { T::from_place(x) }` in any file (`fn == "from_place"` exempts every function so named, before the `pub` check); its callers do go red, an aliased `use` included.
- GREEN: `Sym::place(v, x)` (`pub(crate)`) called anywhere in geom-core.
- RED as intended: a `pub` step, a call or point-free use outside a step, a UFCS call, a second fn of another name in a listed file, a macro in an unlisted file, a step that never calls it. `pub(crate)` on a step is green (the rule says crate-private).
- Self-tests: `--selftest` goes red under each of five breaks of the rule (outside-step check, public check, listed-step check, verdicts dropped from the output, any fn of a listed file counted a step).
- Nit: a public step prints a second, false line ("listed and calls from_place nowhere").

**M4. A decided reader whose real margin depends on the place, outside the census. BY-INSPECTION** (`unsure` the door decides it). `dihedral_side::chart_point_normal_at` (`dihedral_side.rs` ~368) decides `|chart(u, v) − p|` Zero/Positive with `(u, v)` entered by `at_place`: the margin is the distance from the chart's point at the place to `p`, so it moves with the place by construction. A box-wide Zero transfers to a member's own (nearer) place; a box-wide Positive returns `ChartPointRefusal::Apart`, a finding no member's own build need make. I did not build a body that reaches it at `Sym<Interval>` over a moving box, so whether the door ever decides it through a place is unmeasured. The value channel already read every place at `[x, x]` on main, so this class predates the PR; the door widens which margins it reaches. `spline_wall::at_place` ("a foot's parameter") and `Schedule::station` ("a bisection iterate") are the next two to open. The census's static claims I checked in code: the junction gap is `|flat| + Σ lever·|turn|` (`closure.rs:500-508`; `Joint`'s construction not opened) and the flux is `R²·A + origin·va` with `va` summed about `origin` (`curved.rs:1669-1674`), so the filed dependence `δ·(â·va)` is right. The rest of the census I read and did not verify.

**M5. Ratified and standing text that the code now contradicts. BY-INSPECTION.**
- `crates/geom-core/README.md` EX2: "Inputs are leaves whose number comes from outside: a literal, π, a parameter, an opaque value, the free variable." A place is now a sixth (`scalar.rs:119-127` says so). `sure`.
- DL5.2's row keeps "A place is never a `T`, so it has no tangent" in the cell that now says a place is a node of the graph and leaves inside a result; `Real::from_place(x) -> Self` is the place as a `T`, and `Dual::from_place` gives it a tangent (zero). `likely`. Not an answer to the question for Ev: the re-worded clause itself ("leaves that operation only inside that result") is faithful for the slid axis point.
- The added sentence, "a read over the box that chose it takes that number as its enclosure", says less and more than the code: first order reads the payload in any box or session, and by M1 the normal form can read another number. `likely`.
- E12, "It gives none where the expression contains a value found by iteration": a foot's parameter (`spline_wall::at_place`) and a bisection iterate (`Schedule::station`) are found by iteration and are now `Place` nodes the door encloses. DL5.2 reconciles it ("a solved value that is only evaluated at … is a place"), E12 has no such clause. The line the code draws is which door a number entered by, not how it was found. `likely`.
- `sym/read.rs:63-65` (module Soundness): "An opaque value (a proposal …, an iterate) is no expression of its real: the door declines on it", beside `edge_nurbs.rs:3316` "a bisection iterate … a place node at `Sym`". The list of exceptions there does not mention a place at all. `sure`.
- `sym/signed.rs:14-25` module doc ("the session records, per document parameter, the bracket"; "an opaque real … the read declines"), `sym/mint.rs` whole (names are opaque values'), `sym/deferred.rs:131-134` (`Undischarged::KeepsAnOpaqueAtom`: "([`SymOp::Opaque`])", now also a place, and `editor-core/src/coincide/replay.rs:456` maps it to `Recourse::Assert`), `extent.rs:225` ("the place is chosen and used here and nowhere else", against the PR's own question), `extent.rs:4989` ("the place's own unknown"; the sweep's pattern was "its own unknown"). `sure` each is unedited.

**M6. Tracker. BY-INSPECTION, greps run.**
- `work/readreach/log.md`: "An opaque node now means only a value found by iteration" is false both ways. 116 owed `from_computed` sites remain (the gate's count), many labelled a place by their own marker (`dihedral_side.rs:311` "a place held at T", `chart_region.rs:2265`, `projection.rs:133`), all opaque at `Sym`; and by M5 some `Place` nodes are values found by iteration. `sure`.
- `work/scalar/a-place-entered-through-from-f64-reads-as-a-constant-at-sym.md`: "whose one step to the scalar is opaque at `Sym`" is no longer true; not among the rows noted. `sure`.
- Seams: `work.py territory` puts `extent.rs` in ONEROUND, the gate in CIW, `sym.rs` also in DECIDE, `edge_nurbs.rs` in ISOTAIL/SELECT, `k_stats.rs` in ATTEMPTS/SCALAR/VERDICT. The PR announces READREACH, SYM and NEARPOINT. (The author's brief asked for READREACH's line only.) `sure`.
- The unit row's corrected sentences, title and section, the two P2 rows and SCALAR's two notes say what the code and my measurement show; `work.py lint` ok. The NEARPOINT row belongs there (`curved.rs` is NEARPOINT's).

## NOTE
- **Brief corrections.** (a) `work/boxfinish/log.md` has no "2026-12-20 09:25" entry on the head, on main or on `boxfinish/briefs`; the decision's record is the branch `analysis/design-fork/junction-margin-not-a-number`, which I read instead. (b) Claim 11 has no red to attribute: CI run 50615664968 and closure run 50615664963 are both `success` on 93e1fcef07, no failed step in any job. (c) "All eight place steps call it" is true of the listed steps; a place still enters `Sym` three ways: `Place` (8 steps), opaque (owed `from_computed`, above), literal (owed `from_f64`, e.g. `certify.rs:4592`, `skin.rs:2552`). The first two decline or read differently at the same door.
- **Measurement (claim 8), main column taken.** Merge base 984fda1259, box arm off as the row describes (the `f64` arm's `Leaf`…`take` at `Interval` and `Sym<T>`, `leaf_census` override dropped), a print at `require_junction_closed`, ε 1e-9: **272 Zero, 21 `MarginDiag(Invalid)`**, receipt certified 0 / refused 16 / splits 15, the test red at "should certify SOMETHING". The same as the designers' 272 / 21; the "17 invalid" the PR body sets beside it is, as I read the row's table, a count of replays, not of asks. Delta: the same patch and print on the frozen head 93e1fcef07 gives 440 Zero, 0 invalid, receipt certified 0 / refused 16 / splits 15, the test red at "should certify SOMETHING". So both columns of the PR's junction row reproduce, taken one way on both trees.
- `Dual::from_place` is reachable from one step only: `spline_incidence::Cell::split_at` (`T: Decide`); the other seven bounds exclude a dual. Zero tangent there is `from_computed`'s old claim, tracked by SCALAR's row.
- `Sym::from_place` outside a session mints a thread-token name and fills no map: first order reads it, the normal form declines. Fine.
- No `match` on `SymOp` swallows `Place`: `tag`, `arity`, `combine`, `number`, `read::node`, `point::evaluate`, `report` name it; the `_ =>` arms in `trig.rs`, `turn.rs`, `sym.rs:3928/4059` are inside Sin/Cos/Sqrt/Abs-only helpers. `node.id()` hashes the tag, payload and all three raw slots.

## Spec deviations
- Reported: the test stays red and the row open; the flux reads the place as a point (filed); the census is unfinished (filed); DL5.2 re-worded (asked of Ev).
- Silent: "every arm, so each can be checked" with rows for three arms of ten; no row at any of the eight steps; `mint.rs`'s argument relied on and not restated or re-checked for a node that carries a number.

## Rubric
- Idiom/structure **4**: one arm per site, shaped as `Opaque` is; the name-keyed side map is the one joint that is not the node's own data.
- Test quality **3**: three sharp rows, each red under its named mutant, but 4 arm mutants survive them, among them the path the unit exists for.
- Doc/comment honesty **3**: the PR body is candid about the flux and the census; several standing passages (M5) were left describing the old state and one table sentence is false under M1.

## Style
Exercised: Q1 (both greps over the 13 touched sources, plus a data sweep of owed markers), Q2, Q3 (mutants), Q4, Q5, Q6, Q7, Q8 (`sym/read.rs` and `sym/signed.rs` end to end; their instrument and test bodies skimmed).
- **Three spellings of "a place at `Sym`"** (`from_place`, owed `from_computed`, owed `from_f64`): Q1. The owed rows schedule them, none says its destination is now `from_place`. `sure`.
- **The per-scalar meaning of the step is written five times**: `real.rs:605-622`, `places.rs:112-122`, `dihedral_side.rs:378-384`, `spline_wall.rs:44-62`, `extent.rs:204-209`, each edited by hand in this PR; `spline_wall.rs:44` says of itself "written a second time". Q1/Q2, `sure`. Class: every crate-local step; SCALAR's row owns it.
- **`Session::places` "read by the read door's normal-form method alone, never by the identity test"** (`sym.rs:2442-2446`): an invariant in a comment; the field is visible to all of `sym`. Q2, `likely`.
- **`enclose_form` clones the parameter map and inserts every place of the session on each ask** (`signed.rs:362-363`); `geom::places` mints one per evaluation, and the map only grows. Not how I would do it. Q7, `likely`; cost unmeasured.
- **`read::node`'s `Lit` and `Place` arms are one body twice** (`read.rs:674-677`). Q1, `sure`, trivial.
- **`keeps_an_opaque_atom` / `Undischarged::KeepsAnOpaqueAtom` now mean "opaque or place"** under a name and a variant doc that say opaque. A Zero that keeps a place is a margin whose value moves with the place, which is the soundness condition failing, reported as a recourse to assert. Q5, `unsure` it matters.
- **`signed.rs:268`** notes an unbracketed place as "opaque" in the profile instrument. Q5, `unsure`.
- **`FROM_PLACE_STEPS` is a hand list keyed by a bare fn name** (`split`, `station`, `refined` in files of 1,400 to 4,000 lines). Q7, `likely`; M3 is where it bites.
- **`kids[1].0 as u64`** (`sym.rs:1396`): a truncating cast to recover an ordinal stored widened, where `Opaque` keeps its ordinal in the payload. Two layouts for one name. Q1, `sure`, small.
- **`review_a_decision_over_the_box_is_every_members` ended in `assert_ne!(Sign::Zero, Sign::Positive)`** (vacuous; predates the PR): removed in my commit, replaced by a count. Q6, `sure`.

## Executed
- 12 env-switched mutants of the node's arms over all 998 geom-core lib tests (5 s a run); the switch never committed.
- 15 planted gate violations in a throwaway worktree, the gate run on each; 5 breaks of the PLACE rule against `--selftest`; the gate and `work.py lint` on the head (both ok; 120 markers, 116 owed, 8 steps).
- The row's test on the merge base with the box arm off (above), and on the head (the delta line).
- `cargo fmt` and `cargo clippy -p geom-core --all-targets --all-features -D warnings` on the rows branch (clean).
- Hosted runs read at step level with `gh api` (both success, head SHA matched).
- Not executed: the re-valuation suite three ways (measurement 2), M22e2, a dynamic census of door decisions through a place, any step outside geom-core under a mutant.

## Rows pushed — `boxfinish/review-place-node-B` (on 93e1fcef07)
`72bea253dc`, green:
- `sym::read::review_rows::review_a_decision_through_a_place_is_every_members_at_that_place` — red where the door reads a place at a number not its own, or decides nothing through one.
- `…::review_the_normal_form_reads_a_place_the_first_order_reading_leaves_open` — red where `enclose_form` reads no place.
- `…::review_an_invalid_value_is_decided_through_a_place_at_first_order` — red where the first-order walk declines a place.
- `dual::tests::a_place_at_a_dual_has_a_zero_tangent` — red where a place carries a tangent.
`4c7f3be7fe`, RED at the head (M1): `…::review_a_place_made_in_another_leaf_is_not_read_at_this_leafs_number`. Do not merge it without a fix or a ruling that the route cannot exist.
