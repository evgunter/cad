# Delta read of PR 9004 — the fix pass

Frozen head `7a06d9b81eb3b1c35068bcdab04feb184d165eb8`, fetched by sha and
read detached. First report: `review/PR-9004/report.md` on this branch, on
`ff9177a077`. Probes for this read: `review/PR-9004/delta_probes.rs` (append
to `crates/geom-brep/src/claim/rows.rs`; `dp2` and `dp6` are green rows the
lane can lift as they stand, `dp3` is red against the contract).

**What I glimpsed of the other review**, all of it through material the
dispatch pointed me at or the lane committed: the fix list (the adjudicated
union, which names the other review's findings), the filed tilt row (which
quotes one of its demonstrations), `analysis/oneround/claim-types/mutants.py`
(which carries its mutants' names), and one line of `work/oneround/log.md` on
`origin/main` that a `git grep` for a test name returned. I did not open
`briefs/claim-types-review/`, any other review branch, or the PR's comments.

## VERDICT: APPROVE-WITH-FIXES

All three MAJORs of my first report are fixed in the code, the six of my
mutants that still apply are red, the roster row passes on the hosted run,
and every red of the hosted run is main's (below). What is left is small and
none of it is a false claim reachable from a number a production caller
holds: three unpinned behaviours the fix pass added (mutants below), a `NaN`
known point that becomes a claim, and a door name that collides with topo's.

No MAJOR.

## 1. My first report's findings on the head

| First report | On `7a06d9b81` | How checked |
| --- | --- | --- |
| **M1** tilt is the caller's numbers; disjoint bounds decided | **fixed**: `Tilt`, `DatumAt`, `Bound`, `bounded`, `Proved` are gone; `all_as(reach, &Surface, [far, floor], band)` reads one bound, the cover's range | read `claim.rs` whole; `rg 'Tilt\b|DatumAt|Bound::'` over `crates/` finds only topo's unrelated `CarrierTilt` |
| **M2** `over` moves a tilt claim off the extent | **fixed**: `over` is `ranged_within` (the part's own range inside the claim's held range) and nothing else; doc says it is a re-proof | read; `dR3`, `dO4`, `dN4` red |
| **M3** a claim says neither its carrier nor its band | **fixed**: all three claims hold `against: Surface<T>` and `band: Band` and read them back; `AllNonzero::at` carries both into its `SomeNonzero` | read; `dN1` red. `AllNonzero`'s own `band()` and the reach `over` returns are unpinned (MINOR 1) |
| MINOR 1 `Against::Line` is a plane | **fixed** (removed; noted on the dihedral row) | read |
| MINOR 2 containment decided at `Band::rounding()` | **fixed**: `Band::least()`; outside by 1e-15 refused, inside by 2.5e-15 accepted, one ulp past the high end refused | `dp1` green; in-tree row; `dO4` red |
| MINOR 3 compile-fail codes unenforced | **not fixed here, by the list's item 13**; row filed `work/ciw/a-compile-fail-rows-error-code-is-not-compared-on-stable.md` | read the row |
| MINOR 4 roster red three more ways | **fixed**: `geom-brep::all recourse_roster::every_decided_name_is_read` PASS on the hosted slow-set job (578/1591) | run record |
| MINOR 5 a caller places a point of its own | **fixed in the form D4 chose**: an unreasoned production caller is a clippy error; docs re-worded to what is held | planted, below |
| MINOR 6 `AllNonzero::margin` is the far reading | **fixed**, with a row | read; in-tree row; `dR2`/`dO2` turn it red |
| MINOR 7 no row through the tilt paths | moot (paths gone) | |
| MINOR 8 no row off `f64` | **not fixed**: one sentence in the PR body instead (the list allowed it). `dp6` is that row, green; `dN5` survives without it | executed |
| NOTE 1 `SomeRefused::Zero` two meanings | fixed (`NothingShown`), with a row | read |
| NOTE 2, 3 line along its normal; `DatumAt` | moot | |
| NOTE 4 corners listed thrice | kept, stated in the PR body | |
| NOTE 5 `of_closed_face` | fixed (removed). `of_face_region` still has no production caller | `rg` |
| NOTE 6 `of_span`'s cost | PR body: 4.52 s against 4.53 s on the closure job's row, four alternating runs each; **read only** | |
| NOTE 7 no All claim on a curved reach | fixed: `an_all_claim_holds_over_a_curved_reach` | read, runs green |
| Style S1 one formula thrice | fixed: `geom_core::nearest_to_zero`, read by `decide_across_reported`, the cone arm and the door; the claim holds `near.abs()`, the decided number | read; `git show fa7ec0bee3` |
| S7, S8, S9, S21 | fixed (the search counts outcomes and drops the `AllZero` arm; the Some floor is compared both ways; a high-end part; `known()` matches as the door does) | read |
| S10, S15 | row filed; table deleted | |

**My mutants, re-planted** (the three on the tilt paths have nothing left to
plant in): `dR2` floor as ceiling — RED (`an_all_nonzero_holds_its_floors_margin`,
the search); `dR3` containment always passing — RED; `dO1` cone's lower bound
from above — RED (search); `dO2` Zero on the datum alone — RED (five rows);
`dO4` `within` low end only — **RED now** (survived before); `dO6` sphere's
upper bound as its lower — RED. Six of six.

**My probe file against the head.** `rp1`, `rp2` (tilt), `rp3`, `rp7`
(`Against::Line`) no longer compile: each asserted against a behaviour D1 or
item 3 removed, and there is nothing left for them to assert. `rp4`
(containment) and `rp6` (margin) assert the contract and are now green
(`dp1`, and the lane's own rows). `rp5` (a caller's own point) still does
what it did (`dp5`: `Ok((KnownPoint(7, 7, 7), 7.0))`) from a test; in
production the same call is a clippy error without an `#[expect]`.

## 2. The fix pass itself

**D1.** The tilt is gone from every path. "No caller hands it a length" is
true of the head in the row's sense: the door's arguments are a reach, a
carrier, two row names and the band. The filed row
(`work/oneround/a-tilt-over-an-extent-is-a-value-a-door-mints-from-two-carriers.md`)
states both of my demonstrations with their numbers (the `(0, 0)` `AllZero`
at k = 50, the floor 1000 off disjoint bounds, the cone ruling and the stick
0.9 off) and says what the door must be. Sure.

**D2.** Each claim holds and exposes its carrier and band. I found no way to
forge or re-label one from outside: no setter, no `Default`, no `From`; the
only re-labelling is `over`, which re-proves. Sure for the reading; the
compile-fail rows that say so still pin only "does not compile".

**D3.** `at_least` reads `x − y` with `Band::least()` under a `NO-DECISION`
marker; there is no band of the caller's and no row name; `PART_WITHIN`,
`FARTHEST`, `farthest` are gone and the roster is green. At `f64` it is
exact except at the last two subnormals (`dp4`: a part below the claim's low
end by one subnormal is accepted), which the doc says. At an enclosure it
answers only where certain by reading (an `Err` is `false`), and `dp6` runs
it at `Interval` on point enclosures; the uncertain arm has no row (`dN5`).

**D4.** The fence is the census rule's first form: `clippy.toml`
`disallowed-methods` lists `geom_brep::extent::Reach::of_span` and
`…::of_face_region`; the one production caller (`step-import/src/build.rs`)
carries `#[expect(clippy::disallowed_methods, reason = "known-point: …")]`;
the counts file and the shell gate are deleted. **Planted and run** (`cargo
clippy -p geom-brep -p step-import --lib -- -D warnings`): an unreasoned call
in `geom-brep/src/claim.rs` and one in `step-import/src/build.rs` are each
`error: use of a disallowed method …`. A call under `#[expect(…, reason =
"because")]` is accepted: nothing reads the `known-point:` prefix. Tests
place points freely (the deny is `cfg_attr(not(test), …)`), which the docs now
say ("each production caller"). So: a production caller cannot place a point
without an `#[expect]` at its site; what the reason says is held by review.

**Item 15.** As claimed: one `nearest_to_zero` in `geom-core/src/param.rs`,
three readers, same arithmetic in `decide_across_reported` (`lo.max(0) +
hi.min(0)`, the expression it replaced). **Item 16.** Read only.

**The merges.** `git diff e345b88038 4ff1d036e7` and `git diff e31ee4e302
7a06d9b81e` each show only the unit's own files (27 and 30 files; the second
adds the README and four fork-log lines, which are the base's). Nothing either
parent deleted is back. The README's consumed-extent bullet on the head is
the base's text line for line with one three-line sentence appended ("A lever
read from one point is known from another only to within the distance between
the two, …"); `diff` of the two bullets shows exactly that. `origin/main`'s
bullet today is 32 lines against the head's 61, so the base's PR will meet
main's re-ordering (8972) in this bullet; I did not read 8972.

A note on the dispatch: `git diff e345b88038 7a06d9b81` is **not** the unit
against its base. The head merged main directly, so that diff is 1,957 files.
The unit alone is `git diff e31ee4e302 7a06d9b81e` (the main parent of the
last merge), and that is the base I took tallies against.

### MINOR

1. **Three behaviours the fix pass added have no row** (mutants planted,
   each log shows `Compiling geom-brep`, 8 of 8 rows green): `dN2`
   `AllNonzero::over` returning the claim with its **old** reach — SURVIVES
   (no row reads `reach()` of what `over` returns, or asks `at` of it);
   `dN3` `AllNonzero` holding a wrong band — SURVIVES (`band()` and
   `against()` are asserted on `AllZero` and on the Some door's claim only);
   `dN5` an uncertain comparison passing — SURVIVES (no row off `f64`).
   `dp2` and `dp6` are the rows for the first two and the certain half of
   the third. `crates/geom-brep/src/claim.rs`, `AllNonzero::over`, `all_as`,
   `at_least`. DEMONSTRATED; sure.
2. **A known point that is no number becomes a claim.**
   `extent.rs`, `Region::holding`; `claim.rs`, `AllNonzero::at`.
   `Cover::points` refuses a `NaN` point, `holding` then keeps the cover
   un-hulled and the point listed, and `same_point` matches it. `dp3`: `at(NaN
   point) = Some(SomeNonzero { point: KnownPoint(NaN, 0, 0), …, side:
   Some(Positive), floor: 1.0 })`. The fix pass's own row uses this
   construction to reach `SomeRefused::NoDistance`, so the tree now pins that
   a `NaN` vertex is a known point. `Region`'s doc ("the cover holds … every
   point known on it") is false there. Production reaches it only through a
   caller's `NaN` vertex. DEMONSTRATED; sure of the fact, likely that it
   should be refused where the point is placed.
3. **`all_as` is already a name in topo.** `crates/topo/src/splitting/
   spline_arc.rs:192` is a private `fn all_as` of another meaning (every
   element decided as a sign), and `crates/topo/tests/recourse_roster.rs:329`
   declares `NameCarrier::Call("all_as")` for it. The roster's convention is a
   forwarder "spelled so that no other call shares its token". The first topo
   site that calls `geom_brep::claim::all_as` is read by topo's census under
   the other funnel's entry. Read; likely.

### NOTE

1. `AllNonzero::margin` is produced by a second read (`near.sign_within(band)`
   under `NO-DECISION`), not by the door that decided: two reads of one
   number, with an `Err` arm that cannot be reached. It is right today
   (in-tree row). Sure.
2. The held `range` is `(lo, hi)`; the door decided `[datum − swing, datum +
   swing]` with `datum = mid(lo, hi)`, which can differ from `(lo, hi)` by an
   ulp. `over` compares against the held range. Unsure it can matter.
3. `scripts/gates/system-libm-scopes.counts` rises (`step-import/src/build.rs
   1 → 2`): the known-point `#[expect]` is counted as a system-libm scope, and
   a libm call inside that statement would now pass the lint. The tree has a
   row on that hole (`the-system-libm-gates-do-not-hold-a-scope-by-what-it-
   covers`). Sure of the count; likely harmless at a one-statement scope.
4. The README's bullet still names three kinds of known point ("…or a point
   of the whole carrier of a face with no boundary"); the head builds two.
   Noted on the unsigned-carrier row. Sure.
5. The tilt row cites `briefs/claim-types-review/probes-one.rs` on
   `oneround/briefs`, a branch that is never merged: a tracker row whose
   evidence is outside the tree. The numbers are in the row itself. Sure.

## 3. The hosted run on the head

Run 49476449457, `pull_request`. `gate ok` red through three jobs; `lint`,
`closure tests`, both `demos`, `interval backend`, python, tools: green.

| Red | Where | Whose |
| --- | --- | --- |
| `test (app)` step 13: `mesh::all m5_pr11_trimmed::a_wide_tilted_cylinder_meshes_at_every_delta` over the 0.25 s bar (0.276 s); all 5,482 tests passed | default ε | **main's**: a mesh test main's merge brought, "added or edited in this diff" only because the base lags main. The unit touches no mesh file and has one production change a mesh path could run (none: `of_span`'s only production caller is step-import) |
| `test (kernel)` step 13: `sweep::all band_mixed_corner::…` 0.258 s and `conic_edge_curved_face::…` 0.253 s over the 0.25 s bar; all 14,987 passed | default ε | **main's**, same reason |
| `test (kernel)` step 15: `sweep::all the_football_revolves::a_thin_lemons_lune_and_half_take_no_row` | ε 1e-12 | **red on main**: in main's nightly on the same tree (below) |
| slow set: 20 FAIL / TIMEOUT rows of 1,591 | default ε | **red on main**: each is in main's nightly 49471364971, which ran on `659e1a5`, the tree of the head's main parent `e31ee4e302` (its `[skip ci]` STATUS render). I took the failing names from that nightly's nine suite shards (301 distinct) and compared: 20 of the head's 23 are among them. The six source walks among them name only files the unit does not touch (`spline_face.rs`, `offset_axial.rs`, `slit.rs`, `census.rs`, `ops_gate_finding_set_rows.rs`, `sweep/src/test_support/keyed.rs`) |
| slow set: 3 SIGABRT, `editor-core::all dual_slots_counts::{a_prior_under_another_seeding_order…, five_parameters_refuse_at_four_slots…, slot_i_of_an_eight_slot_build…}`, "has overflowed its stack" | default ε | **main's, by main's own row, not by a nightly**: they pass in main's nightlies (opt 2) and overflow only in the PR job's opt-0 integration build; `origin/main:work/pickup/main-red-the-dual-interval-corpus-row-overflows-the-stack-again.md` names these rows and that cause. I did not re-run them at opt 0 on the main parent |

Nothing red names `claim`, `extent.rs`, `readings.rs`, a known point or
`nearest_to_zero`. The orchestrator's list of main's reds (three
`dual_slots_counts` rows and `WALL_FRAME`) is short by twenty slow-set rows
and three time bars, all main's; `WALL_FRAME` is no longer red (declared
here, and the roster passes). No red is on the base alone, and none is the
unit's.

## 4. The tallies

Re-taken with the lane's committed meter (`analysis/oneround/claim-types/`:
`apply_meter.py` on two scratch worktrees, `run.sh`, `tally.py`), each side in
its own target dir, `cargo nextest run --profile ci`, `CAD_FUZZ_SEED` pinned
by `run.sh`. **Base: `e31ee4e302`** (the head's main parent, so the two trees
differ by the unit and the base's README text alone); **head: `7a06d9b81`**,
the final head.

| Crate | ε = 1e-9 | ε = 1e-12 |
| --- | --- | --- |
| geom-brep | 18,032,147 decisions at base and at head, 735 predicate sites, **0** (site, outcome) cells moved; head-only `claim_rows_*`: 2,807 | 19,502,372 and 19,502,372, 735 sites, **0** moved; head-only 2,807 |
| step-import | 4,312,367 and 4,312,367, 690 sites, **0** moved | 4,259,113 and 4,259,113, 689 sites, **0** moved |

`tally.py` prints `IDENTICAL`. All suites passed on both sides (geom-brep
3,001 tests at base, 3,009 at head: the eight claim rows; step-import 449 and
449). **No decision moves in what I ran.** step-import is the one crate with a
production caller whose behaviour the unit changes (`Reach::of_span`). I did
**not** re-take topo or sweep: the unit's only change under them is
`Reach::of_cover(cover)` for `Reach::Region(cover)` in `replace_face.rs`, which
places no point; their tallies stay the lane's claim, and the lane's own were
taken before the two merges (Style S9).

What the meter cannot see: it counts named decisions through
`classify_quoting` per (predicate, outcome), so two decisions swapping values
inside one outcome, and the raw `sign_within` reads under `NO-DECISION`
(`at_least`, the margin re-read), are not counted. The head-only 2,807 show
it does count on the head.

## Style (on what the fix pass added)

Questions exercised: Q1 (the prose sweep and a token grep for the new door
names), Q2, Q3 (mutants), Q4 (who cited the removed names), Q5, Q6, Q7. Q8:
`claim.rs` (449 lines) and `claim/rows.rs` (748) end to end again; `extent.rs`
by its fix-pass diff only.

- **S1 (Q1)** `all_as` in two crates with two meanings (MINOR 3). Likely.
- **S2 (Q2)** `NO-DECISION` is the gate's marker for "a read that decides
  nothing" (`raw-sign-within.sh`: "a listing choice, certified by nothing").
  `at_least` decides whether a claim stands over a part. It is an exact order,
  which is what `Band::least` is for, and D3 asked for no name; but the
  marker's word is wrong for it. Likely.
- **S3 (Q2)** "its sign is that door's" on the margin re-read: a comment
  holding two reads of one number together (NOTE 1). Sure.
- **S4 (Q3)** MINOR 1's three. The class the lane swept was "an enum arm no
  row reaches"; the class left is "a field a claim holds that no row reads
  back": `reach` after `over`, `band`/`against` on `AllNonzero`. Sure.
- **S5 (Q3)** `an_all_claim_holds_over_a_curved_reach` uses circles centred
  on the sphere's centre and on the cylinder's axis, where the range is a
  point; a curved reach whose range has width (an arc off-axis) is decided
  only inside the search. Likely.
- **S6 (Q4)** No leftover citation of `Tilt`, `Against`, `farthest`,
  `of_closed_face`, `range_of` or `claim::stand_off` in `crates/`, `docs/` or
  the unit's rows. Sure.
- **S7 (Q5)** The module header's "What makes a claim, all of it" lists four
  things and is now true. `Region`'s "the cover holds the region and every
  point known on it" is false for a `NaN` point (MINOR 2). Sure.
- **S8 (Q6)** Deviations are now each scheduled: the tilt (P1 row), the
  cover-only doors (row), the unsigned carrier (row), compile-fail codes (CIW
  row), the line form (a line on the dihedral row). The interval row is a
  sentence naming "the first unit that converts a site on the interval lane",
  which is a plan's unit, not a filed row. Likely.
- **S9 (Q6)** The PR body's tallies are "merge base `779531e25` against head
  `43992f9f8`", the code before either merge; the final head was not
  re-tallied by the lane. Mine is on the final head. Sure.
- **S10 (Q7)** `all_as` clones the carrier into every claim and `at` clones
  it again; a spline is an `Arc`, the analytic kinds are small. Fine; unsure
  it will stay fine when a face-pair door makes one claim per face pair.
- **S11 (Q7)** `analysis/oneround/claim-types/apply_meter.py` turns
  `unsafe_code = "forbid"` to `allow` in the checkout it patches. It says it
  is a tool; I would have it refuse a checkout that is not a scratch
  worktree. Taste; unsure.
- **S12 (fresh instance?)** The fix deleted a per-file count table and its
  one production site moved another (`system-libm-scopes.counts`). Not a new
  table, but the same shape still holds the site. Likely.

## What I executed, and what I only read

Executed: the 8 `claim::rows` on the head (green); 6 re-planted mutants (6
red); 5 new mutants compiled and run (2 red, 3 surviving; a sixth did not
compile and is not counted); 6 delta probes (5 green, 1 red against the
contract); clippy with planted production callers (2 crates); the hosted
run's three red jobs from their logs, and main's nightly 49471364971 from its
nine suite shards; the two merges by `git diff` against each parent; the
README bullet by `diff`; the committed meter on two worktrees, geom-brep and step-import at ε 1e-9 and 1e-12 (8 suite runs).

Only read: item 16's timing; the filed rows; `dual_slots_counts`' cause (from
main's row); the compile-fail rows' reasons; the full suites of topo and sweep
(hosted run only: all passed at default ε apart from the time bars).
