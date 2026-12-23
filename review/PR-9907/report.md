# Review of PR 9907 (`oneround/duals-role` into `main`)

Frozen head `d543dca37da6f5664327b208f0bbadd8f59624fb`, checked out by sha; it was also the PR's live head when read. Merge base `7720377759`. The PR has no comments and no review threads.

## Verdict: APPROVE-WITH-FIXES

No MAJOR. No verdict, refusal, limit or record moved in 10,762 compared rows, and the new panic is unreachable by type. The fixes are false or orphaned sentences, stale open tracker rows, and four small rows for claims that no test holds today.

## Findings

### MAJOR

None.

### MINOR

1. **`crates/topo/src/props.rs:10415-10418`, `certifying_arms_are_the_doors`.** The comment says an arm answering `None` from `quad_lane` "would read every role off the walk's sums against the stated bound". That bound is gone. Such an arm now reaches `unreachable!` in `Round::certify`. The sentence explains why the assertion exists, and the body's sweep missed it ("stated" and "bound" are on two lines). Confidence: sure (read).
2. **`crates/pncad-py/tests/test_binding_census.py`, above `"VarRef"`.** The diff deletes the `SignNames` and `RoleNames` entries and leaves their four-line comment ("The names a deciding predicate's decisions are recorded under…"). It now introduces `VarRef`, a variable's identity, which it does not describe. Confidence: sure (read).
3. **`crates/topo/src/props.rs`, `volume_sign` against `reads_roles_at_base`: the panic rests on two answers that no row ties together.** `certify` panics where `quad_lane()` is `None`; `role_walk_set` avoids it where `reads_roles_at_base()` is `true`. `a_scalar_reads_at_its_base_exactly_where_its_base_answers` ties the second to `roles_at_base`, not to `quad_lane`. The trait defaults are `false` and `None`, so a new scalar impl with `NoLane` that overrides neither compiles and panics, where before it refused `SignLimit::Scalar`. The five impls agree today. Row A below pins it. Confidence: sure on the gap (read), and the row passes (executed).
4. **`certify_role` and `certified_of`: a carried refusal and a poisoned end have no row.** Mapping a poisoned read to `Open` (mutant 4), and asking again tight after an untight refusal (mutant 6), each leave topo's whole fast set green, 5660 of 5660. The new two-stage row covers limits only. The gap is older than this PR, but the PR rewrote `certify_role` and claims its read unchanged. Row B catches both. Confidence: sure (executed).
5. **`crates/topo/src/solid_contain.rs`, `AT_INFINITY`: no fast row in topo holds the name.** Recording point containment's sign under check 7's `positive_volume_exact` (mutant 12) leaves topo's fast set green. `tier3_tests` asserts only that the name is absent from one log. The unit's subject is which name a sign is recorded under. Row C catches it. Confidence: sure (executed on topo's fast set; the slow set and other crates were not run on the mutant).
6. **`crates/topo/src/solid_contain.rs:5131`, `at_infinity_side`.** Its doc still says "Margin is scaled to a length (V / surface area, meters)". The PR corrects the same claim in this file's module header and leaves this one. The read is `Margin::sign_of` against `Band::enclosure_sign`, with no length. Confidence: sure (read).
7. **Open tracker rows still cite what is deleted.**
   - `work/honejoin/plan.md:181` lists the closed bound row as P3 work, and `:192` says "the lane-free bound's fix is in reach". `work/honejoin/program.md:55-56` charters it.
   - `work/oneround/a-volume-predicate-at-a-dual-settles-on-the-walks-own-enclosure.md` describes "the stated rounding bound that `certify_role`'s `None` arm reads a role against".
   - `work/onecopy/plain-predicate-sites-have-no-tree-wide-census.md:19` lists `topo::RoleNames::one` and `topo::SignNames` as sites to census.
   - `work/boxfinish/at-sym-each-face-anchor-mints-unknowns-a-margin-through-the-slid-datum-cannot-cancel.md:16,36` describes `rounding_bound` in the present tense.

   Confidence: sure (read).

### NOTE

8. **`props.rs:10672-10674`: the defect's figures do not match the defect I planted.** The row's doc says the brick slid `1e8` missed by `4e-11` and `1e12` by `1.3e-5`. With the origin carried first through today's `planar_face`, the brick misses by 1.8e-10 and 1.4e-6. The 1.3e-5 matches `skew` and `trio` in the sibling row (1.28e-5). 4e-11 looks like the old "110 times the bound" multiplied out. The defect may have been planted another way. Confidence: likely.
9. **PR body, `[geom-brep.face-anchored.bound]`.** The body says PR 9501's two questions do not mention the bound. That is true, but that PR's body also says "The diff is the ratified text", and its diff contains the reworded clause. The deletion is still right (C7). The history given is a little short. Confidence: sure.
10. **`SignReading`'s `lever`: no decision reads it.** `read_sign` matches `Exact { volume, .. }` and never touches `Bracket`'s `surface_area`. `ends()` returns the lever, and its one caller drops it. The deleted arm was the last reader. The filed bracket item does not mention it. Confidence: sure (read).
11. **`Round::interval_volume`'s hard-coded `tight = true` is unpinned.** Passing `false` (mutant 8) leaves topo's fast set green. It affects bracket width, not soundness, and predates the PR. Confidence: sure (executed).
12. **`docs/predicate-dimension-audit.md:991`** still cites "V/A, verbatim the validate.rs `positive_volume` precedent". The PR corrects that row at `:713` and the same precedent in `loop_winding.rs`, but not here. The passage reads as history, so it may be meant to stand. Confidence: likely.
13. **A slow row is red on both sides.** `shell_role_reader::a_needle_cavity_builds_at_every_definite_width_and_holds_it_as_a_void` fails on base and head with the same value (−1.0717441425861982e-16 against its pin). It is filed as `work/nearpoint/main-red-a-needle-cavitys-channel-shell-moves-off-its-pin-at-pr-9529.md` and is not this PR's. Confidence: sure (executed on both).

## The claims

| claim | outcome |
|---|---|
| C1 nothing reaches the panic | **Stands**, by type and by running |
| C2 the evidence is what it says | **Stands (read only)**: the 46 cannot matter |
| C3 no verdict moves | **Stands (executed)**: 0 of 10,762 rows differ |
| C4 two-stage read unchanged | **Stands**, read and executed; two of its arms are unpinned (finding 4) |
| C5 the names | **Stands**: records identical on the battery, no live reader of the old names found; one name unpinned (finding 5) |
| C6 the public surface | **Stands (read only)**, with leftovers (findings 2, 10) |
| C7 the clause | **Stands (read only)**: nothing is lost |
| C8 the tests left | **Stands (executed)**, except the figures in finding 8 |
| C9 the sentences nobody changed | **Falsified**: findings 1, 2, 6, 7, 12 |
| C10 the three items | **Stands**: read, and the needle finding checked by running |

**C1.**
- `Round::certify` has one caller outside tests, `role_walk_set`. The one test caller is at `Interval`. `role_walk_set` calls `members_at_base` first.
- At a dual that returns `None` only for an empty member list, and then the walk has no round to certify. Mixed bodies, a refused copy and a refused round 0 at the base all return `Some` of refusals.
- `AtRestPolicy` has five impls. `f64`, `Probe`, `Interval` and `Sym<T>` answer `Some` from `quad_lane`. `Dual<T, D>` answers `None`, with `reads_roles_at_base` true and `roles_at_base` always `Some`.
- No caller can add a sixth: the supertrait `geom_brep::ScalarLanes` requires a `Sealed` trait in a private module.
- `ScalarLanes` covers duals over `f64` and `Interval` only. `Dual<Sym<f64>>` and `Dual<Dual<f64>>` do not compile at `AtRestPolicy` (E0277, tried).
- `Dual64`, `Dual64x4` and `Dual<Interval>` ran through every door in the battery with no panic, including an empty body, NaN and infinite points, and open sheets. Sending a dual's members to the walk (mutant 2) turned 5 of the rows I ran red.
- `pncad` and the Python doors were read, not run. They reach a sign through the same `settle_on`.

**C2.** The argument in C1 does not depend on which bodies a test builds. Every route to `certify` goes through `role_walk_set`, so the 46 slow tests have no route of their own. I did not run them.

**C3.** 33 bodies, each upright and inside out, at `f64`, `Interval`, `Sym<f64>`, `Dual64`, `Dual64x4` and `Dual<Interval>`, at ε 1e-6, 1e-9 and 1e-12, compared on the full `Debug` text.
- Main battery: 3192, 3154 and 2958 rows. Doors: each shell's volume role with and without the lane, the structural validator (check 7), `Settle::Sign`, point containment at three points, and the records written. **0 differ.**
- The main battery never reached point containment's volume fallback or a `SignLimit`. A supplement called `at_infinity_side` directly, at four scalars, and added a domed cube beside its own reverse (net volume zero under a quadrature pad, `f64` only): 502, 494 and 462 rows. **0 differ.** It reads `VolumeSignUnresolved { limit: Quadrature }` on both sides.
- Refusals covered: `BaseUncopied`, `Escalated`, `Poisoned`, `ZeroVolumeBody`, `VolumeUncertified`, `NegativeVolume`, `OrientationUndecided`, `VolumeSignUnresolved(Quadrature)`. No body reached `WorldOrigin`; the code says no shipped surface does. Only the unit row reads it.
- A dual differs in kind from its base scalar where the copy is refused. Those rows are the same on the merge base.

**C4.** Read side by side, the interval arm is the old one with the `Option` removed: untight, then tight only on `Unresolved(_, WorldOrigin)`, a refusal carried, a NaN poisoned. The re-derivation is called with the same arguments. Always reading tight (mutant 9), and reading a quadrature's width tight (mutant 3), both turn the new row red.

**C5.** `positive_volume` remains in `docs/k-report-data/*.csv`, `docs/K-REPORT.md` and two PERF specs. These are dated measurements that already disagreed with what `f64` records on the merge base. I found no test filter, Python string, baseline or audit row that still expects a deleted name.

**C6.** `{ name }` matches `AtMost` and `AtLeast` and is what a caller would write. Prelude, stub and census agree by reading, apart from finding 2. What survives unneeded: `lever` and `ends`, the bracket arm (filed), and three separate ways to ask whether a scalar is a dual (style S1).

**C7.** `git log -S` on the full history finds the clause written in `215165e60d` (PR 6505) and reworded in `3ca8c48adb` (PR 9501, approved by Ev). Its content, that no term reads a datum beyond the face, is the section's opening ("no datum enters a face's term at a lever beyond the face") and is restated by `.shape` and `.datum`. What goes is the description of a deleted function.

**C8.** The widest miss measured over both rows is 1.15e-14, so 1e-13 leaves a factor of about 9. With the record's offset read after the move (mutant 1), both rows fail. The brick misses by 9.7e-13 at `1e6` and more beyond; `skew` and `trio` miss by 1.7e-13 and 1.8e-13 at `1e4`. `unit`, `tall` and `pair` do not feel the defect at any slide. The deleted cylinder row read only `rounding_bound`, at both scalars, and held nothing else.

**C10.** Both closed findings are gone, not only the function they cite. The needle row's complaint was that structural doors refuse bars at ε 1e-9; the battery's needles are signed there at `f64` and at the duals. The witness row wanted a body for a guard that no longer exists. The filed item is accurate: every production call hands `read_sign` one value. It could add finding 10.

## Spec deviations

All of these are in the body: the names collapsing, three rows re-aimed, the 1e-13 threshold, `base_alone_reads_a_shell` narrowed, `outward_volume` keeping its dual clause, and `deciding_walk` left alone with an item. The item asked for `outward_volume`'s dual clause to go; the body says it stays. SILENT: none of substance. The leftovers in findings 2 and 7 are not disclosed.

## Mutants

Twelve, switched by an environment variable in one build. Mutants 1 to 11 ran against 388 of topo's lib rows. The three that survived there (4, 6, 8), and mutant 12, ran topo's whole fast set.

| # | planted | result |
|---|---|---|
| 1 | the record's offset read after the move | red: 3 rows, both 1e-13 rows among them |
| 2 | a dual's members fall to the walk | red: 5 rows |
| 3 | a quadrature's width read tight too | red: the new row |
| 4 | a poisoned read is open | **survives the fast set** |
| 5 | the base's answers returned in reverse | red: 1 row |
| 6 | an untight refusal asked again tight | **survives the fast set** (costs a read, moves no answer in practice) |
| 7 | the role flipped in `role_at_base` | red: 4 rows |
| 8 | `interval_volume` read untight | **survives the fast set** |
| 9 | always read tight | red: the new row |
| 10 | the base read without its lane | red: 1 row |
| 11 | `role_at_base` answers `None` | red: 2 rows |
| 12 | point containment recorded under check 7's name | **survives the fast set** |

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only in part: `props.rs` is 12,004 lines, and I read the regions the diff touches and their callers, not the file end to end.

- **S1 (Q1, Q7).** `props.rs`, `quad_lane`, `reads_roles_at_base`, `roles_at_base`, `volume_sign`. Whether a scalar is a dual is answered three times on the trait and once more by a function, kept in step by convention. This PR turned a disagreement from a typed refusal into a panic. `likely`
- **S2 (Q7).** `props.rs:912-920`, `deciding_walk`. It asks `interval_volume`, gets `None`, then asks `volume_sign` why, with an `unreachable!` for the answer `None` already excludes. `VolumeSignRead<L>` holding its lane makes one match possible; `certify` was moved to it and this site was not. `likely`
- **S3 (Q1).** `positive_volume_exact` and `bool_point_in_solid_infinity_enclosure`. The suffixes told two names apart. With one name each they distinguish nothing, and the two differ from each other for one kind of read. Keeping recorded names stable is a fair reason, but no comment gives it. `likely`
- **S4 (Q4).** "Names" in the plural, for what is now one name: `props.rs:4465` and `shell_volume_role`'s doc ("under check 7's names"). `sure`
- **S5 (Q2, Q5).** `validate.rs:7806-7808`: "the walk's sums propose it, and the round's interval re-derivation decides it". `certify_role` no longer takes the walk's sums, so at a scalar that rounds nothing proposes. `sure`
- **S6 (Q5).** `props.rs:168-187`, `VolumeEnclosure`: "the V/A lever the +V invariant meters both against" and "check 7's lever". Check 7 meters nothing against a lever. Older than this PR, and the same class as finding 6; I would sweep `V/A` and `lever` over `props.rs`, `validate.rs` and `boolean/shell_witness.rs:159`. `likely`
- **S7 (Q3).** The two 1e-13 rows compute `miss` with `f64::max`, which drops a NaN: a NaN volume gives a miss of 0 and passes the bound. Older than this PR. `likely`
- **S8 (Q3).** `WALK_ROUNDING` is one absolute number for bodies from 0.25 to 4 m³, and three of the five plane-only bodies cannot fail for the defect. The rows work because of the brick, `skew` and `trio`; the doc does not say so. `likely`
- **S9 (Q7).** `role_unread_rows::Off`: half the table now drives `read_sign` with brackets that no production caller builds. The filed item will delete those rows, so they are kept alive for an arm already known to be dead. `likely`
- **S10 (Q2).** Comment lines were joined past the file's wrap: the docs of the two slid-record rows (`props.rs:10665`, `:10728`) and `validate.rs`'s sign-undecided row. `rows.rs:23-25` reads awkwardly after its edit ("a plain site in a wrapper, not a bundle: `TurnRows::exact` / `::bounded` called with a passed-in name. Their uniqueness…"). `sure`
- **S11 (Q1, Q6).** The fix leaves fresh instances of what it closes: two sites of one stale claim fixed and a third left, twice (findings 6 and 12), and an orphaned comment (finding 2). The body's sweep names its blind spot, "a sentence that says the same in other words", and that is where these sat, along with one broken across lines. `sure`

## Rubric

- **Idiom and structure: 4.** A large net deletion, and the lane held in the enum removes an `Option`; S1 and S2 keep it from 5.
- **Test quality: 4.** The new two-stage row kills mutants 3 and 9, and both threshold rows fail for their defect; four mutants survive.
- **Doc and comment honesty: 3.** The body is candid about its gaps, but a load-bearing comment is now false and one is orphaned.

## Rows worth keeping

All four pass on the frozen head at ε 1e-9. Row B fails under mutants 4 and 6, and row C under mutant 12. Rows A and D were not run against a mutant of their own. Row C needs `at_infinity_side` and `Measure` in scope, so it belongs inside `solid_contain.rs`; I made both `pub(crate)` to run it.

```rust
use geom_core::{Band, Decide, Dual64, DualInterval, Interval, Real, Sym, Tol};
use crate::props::{AtRestPolicy, Certified, MassPropsError, SignLimit, SignReading, certify_role};

/// A scalar with no lane is exactly one that reads its roles at its base.
#[test]
fn a_scalar_with_no_lane_is_one_that_reads_its_roles_at_its_base() {
    fn agree<T: Decide + AtRestPolicy>(what: &str) {
        assert_eq!(
            T::quad_lane().is_none(),
            T::reads_roles_at_base(crate::lane_seal::Token(())),
            "{what}"
        );
    }
    agree::<f64>("f64");
    agree::<Interval>("Interval");
    agree::<Sym<f64>>("Sym<f64>");
    agree::<Sym<Interval>>("Sym<Interval>");
    agree::<Dual64>("Dual64");
    agree::<geom_core::Dual64x4>("Dual64x4");
    agree::<DualInterval>("Dual<Interval>");
}

/// An untight refusal is carried, not asked again; a NaN enclosure is
/// poisoned at either limit, not open or unresolved.
#[test]
fn a_certifying_read_carries_its_refusal_and_poisons_a_nan() {
    let asked = core::cell::Cell::new(0);
    let refused = certify_role(
        |_| {
            asked.set(asked.get() + 1);
            Err(MassPropsError::Corrupt { what: "planted" })
        },
        "review_rows",
    );
    assert!(matches!(refused, Certified::Refused(MassPropsError::Corrupt { what: "planted" })));
    assert_eq!(asked.get(), 1, "the refusal is not asked again");
    for limit in [None, Some(SignLimit::WorldOrigin), Some(SignLimit::Quadrature)] {
        let nan = Interval::from_f64(f64::NAN);
        let read = certify_role(|_| Ok((SignReading::exact(nan, nan), limit)), "review_rows");
        assert!(matches!(read, Certified::Poisoned(_)), "{limit:?}: {read:?}");
    }
}

/// Point containment's volume read is recorded under its own name at a
/// certifying scalar and at a dual, never under check 7's.
#[test]
fn the_side_at_infinitys_volume_is_recorded_under_its_own_name() {
    fn names<T: Decide + AtRestPolicy>() -> Vec<&'static str> {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let body = crate::test_support_fixtures::brick::<T>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let faces = crate::query::all_faces(&body);
        let bracket = geom_core::k_stats::Bracket::open();
        crate::solid_contain::at_infinity_side(&body, &faces, band, tol, crate::solid_contain::Measure::ClosedForm).unwrap();
        bracket.finish().verdicts.iter().map(|v| v.predicate)
            .filter(|p| p.contains("volume") || p.contains("infinity")).collect()
    }
    for (what, names) in [("f64", names::<f64>()), ("Interval", names::<Interval>()), ("Dual64", names::<Dual64>())] {
        assert_eq!(names, ["bool_point_in_solid_infinity_enclosure"], "{what}");
    }
}

/// A body whose volume is a quadrature's and holds zero is unresolved at
/// the quadrature's limit by check 7.
#[test]
fn a_net_zero_domed_body_is_unresolved_at_the_quadratures_limit() {
    let tol = Tol::witness();
    let (domed, _) = crate::test_support_fixtures::domed_cube();
    let mut body = domed.clone();
    crate::graft_disjoint_all_keyed(&mut body, &domed.revert().unwrap()).unwrap();
    body.merge_all_solids().unwrap();
    let errors = crate::validate_geometric(&body, tol).unwrap_err();
    assert!(
        errors.iter().any(|e| matches!(
            e,
            crate::ValidationError::VolumeSignUnresolved { limit: SignLimit::Quadrature, .. }
        )),
        "{errors:?}"
    );
}
```

## What I executed, and what I only read

Executed, in target directories outside the worktree, with a separate worktree and target for the merge base. Builds ran one at a time.

- topo's fast set on the frozen head, default ε: 5660 passed, 660 skipped.
- Topo's `props`, role, dual-needle and `validate` lib rows at ε 1e-6 and 1e-12: 252 passed at each. The Boolean-and-split needle rows and the recourse roster: 3 passed at each. These ran in the build that carried the mutants, with none switched on.
- The battery: 9,304 rows, then 1,458 in the supplement, at three ε, on base and head.
- Eleven mutants against 388 lib rows, then topo's fast set under each of mutants 4, 6, 8 and 12.
- The miss probe behind C8, with and without mutant 1.
- The four rows above, with no mutant and under mutants 4, 6 and 12.
- 158 integration rows matching `dual`, `needle`, `role`, `recourse_roster` and `split`, slow ones included: 157 passed, one red on both sides (finding 13).
- `scripts/work.py lint`: clean.

Read only: `pncad`, `pncad-py`, its stub and census, the K data, the three tracker items, the ratification history (full history fetched), and the PR body's other runs.

Not run: the Python suite, clippy, `run-gates.sh`, sweep, editor-core, step-import, the demos, and topo's slow set as a whole.
