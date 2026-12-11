# Review of PR 9004 — the three claims as types in `geom_brep::claim`

Frozen head `ff9177a0771e486770c92d56b6239f53c1cfe772` (my checkout was that
sha on arrival), merge base `779531e25649df1adcf0a4749a4ca0099e87d2b1`
(`oneround/ev-definite-sign`). I saw no other review of this PR.

## VERDICT: NOT-MERGEABLE-AS-IS

The two claim types whose proof is the cover's own range are sound in every
body I threw at them, and the Some door is sound. The **tilt half of the All
door is not a door**: its datum and tilt are numbers the caller's closure
returns, a false claim is one closure away, and a claim proved by it is moved
by `over` onto reaches that are no part of the extent. No test reaches that
half through the public door. Later units take these types as input, so the
shape of that half and of what a claim says it is *against* should be settled
here.

My probes are in `review/PR-9004/review_probes.rs` (appended to
`crates/geom-brep/src/claim/rows.rs` they run as written; each **asserts the
contract and is red on this head**, so the fix pass can lift them as rows).
Run: `cargo nextest run -p geom-brep claim::rows::review_probes --no-capture`.

## MAJOR

**M1. The tilt bound is the caller's numbers, and a false claim follows from
them.** `crates/geom-brep/src/claim.rs`, `Tilt::read` (l.184), `bounded`
(l.352–362). The row's item 3 says the door "works out its bound itself" and
"no caller hands it a length". `Tilt::read` is a caller closure returning
`(datum, tilt)`: the datum is a length the caller vouches for and the tilt a
number it vouches for; the door only multiplies by the cover's far distance.
Nothing ties either to the reach or to `against`. **DEMONSTRATED**, sure:
`rp2_a_callers_tilt_numbers_make_a_false_claim`

```
(a) AllZero bound Tilt                                   <- slab hinged 50ε (far side 50ε off), read = |_| (0, 0)
(b) AllNonzero side Positive floor 1000 bound Both       <- slab 1 above a plane, read = |_| (1000, 0)
```

In (b) the door held its own range `[1, 1]` beside the caller's `[1000, 1000]`:
the two bounds are **disjoint**, `interval = (r.0.max(t.0), r.1.min(t.1))` is
`(1000, 1)`, `decide_across_reported` takes `swing.abs()` and so reads it as
`[1, 1000]`, and `floor: least_magnitude((1000, 1))` is 1000. An empty
intersection means one bound is wrong; here it mints a claim with a floor a
thousand times the true stand-off. With the range `[0, 0]` instead, the same
contradiction comes back as `AllRefused::InBand` under the floor's row name:
a contradiction reported as "in band". Neither is loud.

**M2. `over` moves a tilt-proved claim onto a reach that is no part of the
extent.** `claim.rs`, `Proved::holds` (l.207–218), `AllZero::over`,
`AllNonzero::over`. For the tilt bound the check is "the part's far distance
from the tilt's site is within the claim's": a ball about the site. The tilt's
promise (`Tilt`'s own doc) is over the points *of the cover*, not over that
ball. **DEMONSTRATED**, sure, with an honest closure:
`rp1_tilt_claim_moves_onto_a_reach_off_the_carrier` — a segment on a cone's
ruling (range over its cover `±0.84`, the cone's range not being tight; honest
tilt `(0, 0)`; the door answers `AllZero`, `Bound::Tilt`), then `over` a stick
from the ruling's middle 0.9 straight out of the cone:

```
range over the ruling's cover: Some((-0.8414709848078966, 0.8414709848078966))
bound = Tilt
over(part) = true, part's worst true stand-off = 0.9000000000000002
```

`Bound::Both` has the same hole (it keeps the tilt half). The range half of
`holds` is sound for any reach, part or not (the part's own range inside the
decided interval re-proves the claim); it is not a containment check either,
but nothing false follows from it. Two mutants in this function survive (C9).

**M3. A claim does not say what it is against, or at what band.**
`claim.rs`, `AllZero`, `AllNonzero`, `SomeNonzero`. The approved sentence
makes a claim "about a function on [the extent], a point's stand-off: its
distance from the other carrier". `AllZero`/`AllNonzero` hold `against`
privately inside `Proved` with no reader; `SomeNonzero` (`Copy`: point, side,
floor) holds neither `against` nor a reach; none holds the band. A later site
handed an `AllZero<T>` cannot check it was proved against *its* carrier at
*its* band, so a true claim about another carrier (or at a caller's
`Band`) is a false one where it is consumed, and the types cannot refuse it.
**BY-INSPECTION** (read; every public reader listed under C7), likely. This is
the "wrong shape rebuilt under all of them" case: the first converting unit
has to add it, and every signature that takes a claim changes.

## MINOR

1. **`Against::Line` is a plane under another name, and `AllZero` against it
   is not "on the line".** `claim.rs`, `Against::Line` / `range_over` (l.124).
   The stand-off is `x · (normal × dir)`, the signed distance from the plane
   through `line` holding `normal`. `rp3`: the segment `(3,0,1)–(3,0,5)`, one
   to five from the x-axis along the normal, reads `AllZero … range: Some((0.0,
   0.0))` against that line. Nothing checks the reach lies square to `normal`.
   The doc's "within the plane that holds `line` and `normal`, measured along
   `normal × dir`" contradicts itself (that component is zero within that
   plane). Demonstrated; sure of the reading, likely as a defect (the README
   does name "a plane through a line edge" for this case, which is
   `Against::Surface(plane)` already).
2. **Containment is not exact, and is not monotone.** `claim.rs`, `not_below`
   / `within` (l.226–233), `PART_WITHIN`. A length difference in metres is
   decided at `Band::rounding()` (zero 1.8e-15, escalate 3.6e-15), a band whose
   doc says it is for "a dimensionless quantity … of unit inputs" (its four
   other uses in the tree are dot products and ratios). `rp4`: `floor 1; outside
   by 1e-15: true; inside by 2.5e-15: false; inside by 1e-14: true`. A part
   reaching below the claim's floor passes, and a part strictly inside is
   refused where the difference lands between the band's two edges. The doc
   ("exactly") and the PR body ("read exactly") are wrong. At coordinates of
   100 one ulp of a range is 1.4e-14, so a true part whose cover was hulled in
   another order can be refused. Demonstrated; sure.
3. **The compile-fail rows' error codes are not checked on this toolchain.**
   `claim.rs` l.40–83. rustdoc enforces `compile_fail,EXXXX` codes only on
   nightly; the tree and CI are on stable. I replaced the body of the row at
   l.40 with `c.clone().no_such_method()` (E0599) and it still passed as
   `compile_fail,E0451`: `test crates/geom-brep/src/claim.rs - claim (line 40)
   - compile fail ... ok`. Today each snippet does fail for its named reason
   (read); the rows cannot hold that tomorrow (a renamed import turns all five
   green for the wrong reason). Demonstrated; sure.
4. **A slow-set roster is red three more ways on this head.**
   `crates/geom-brep/tests/recourse_roster.rs::every_decided_name_is_read`
   (slow set; the gate did not run it, the nightly does). Head:

   ```
   a site names the const `FARTHEST`, not declared a carrier: claim.rs: FARTHEST
   a site names the const `PART_WITHIN`, not declared a carrier: claim.rs: PART_WITHIN
   a site names the const `WALL_FRAME`, not declared a carrier: curve_face/carrier_distance.rs: WALL_FRAME
   a forwarder no carrier declares: `some` hands its parameter `name` to a decide site, so its callers' names are read nowhere — declare it a `NameCarrier::Call`: claim.rs: some: name
   ```

   Merge base (second worktree, own target dir): the `WALL_FRAME` line only. So
   the row was already red and this diff adds three lines. The roster's
   convention for a forwarder is a `*_as` name; `some`, `all` (`names`) and
   `farthest` all hand a caller's name on. Demonstrated; sure.
   `test-utils::all predicate_name_coverage::every_deciding_crate_runs_a_roster_and_every_referenced_name_is_decided`
   passes on the head (81 s).
5. **A caller places a point of its own.** `crates/geom-brep/src/extent.rs`,
   `Reach::of_face_region(cover, vertices, edges)`. `vertices` is any
   `&[Point3]`; the cover is hulled to hold them. `rp5`: the slab's cover with
   `(7,7,7)` handed as a vertex gives `Ok(SomeNonzero { point: KnownPoint(…7.0,
   7.0, 7.0), side: Some(Positive), floor: 7.0 })`. `of_span` takes any carrier
   and span, `of_closed_face` any cover with any carrier. C6's "placed only …
   from the geometry they consume" is held by the count gate and review alone;
   the README's "never where a caller computes it" is not a property of the
   types. Demonstrated; sure of the fact, likely that it is acceptable for
   this unit (the row asks for exactly a gate) — but then the claim docs
   should not say "a reader cannot make one".
6. **`AllNonzero::margin()` is not the floor's margin.** `claim.rs` l.463
   ("The margin the floor stood past the band at"). `rp6`: a segment 1 to 2
   above a plane gives `floor 1 margin MarginDiag(Value(2.0, …))`: it is the
   far row's reading (`decide_across_reported` returns the far row's margin on
   the definite arm, whatever its own doc says). Demonstrated; sure.
7. **`over` on the tilt half, `Bound::Tilt` and `Bound::Both` at the public
   door have no row.** `claim/rows.rs`. Every probe and the fuzz call
   `all(.., None, ..)` or get `Bound::Range`; the tilt is exercised only
   through the private `bounded` + `decided` (`tilt_alone`). Mutants O3, O4,
   O5 survive (C9). Sure.
8. **No row at any scalar but `f64`.** `claim.rs` is generic over `T: Decide`
   and CI's `interval` job was skipped on this run; the module has never run
   at the interval scalar. Unsure whether it must in this unit.

## NOTE

1. `SomeRefused::Zero(MarginDiag)` means two things by its own doc: on a
   signed read the point's stand-off is Zero (the README's `SomeZero`), on an
   unsigned one "only that the bound shows nothing". A consumer cannot tell
   which without knowing the carrier's kind. Sure.
2. `Against::Line` with `dir` along `normal` (`rp7`) gives `InBand` with
   `MarginDiag(Invalid)` from both doors: an ill-posed input reported as in
   band. "any direction not along `normal`" is held by nobody. Sure.
3. `DatumAt::Fixed(p)` and `DatumAt::Along(axis)` take the caller's point and
   axis: "where a verdict reads its datum is derived from the extent, never
   chosen" is not held by the type. `DatumAt::Middle` (the cover's ball's
   centre) is a site the approved text does not name. Likely.
4. `of_face_region` lists each corner three times (as a vertex and as the end
   of two edges, equal or an ulp apart); `farthest` is quadratic in the known
   points (`some` re-checks `listed` for each). Sure, harmless today.
5. `Reach::of_face_region` and `Reach::of_closed_face` have no caller outside
   tests on this head; `of_closed_face` evaluates `eval(0, 0)` on any carrier
   kind, a plane, cylinder or cone included, none of which is a face with no
   boundary. Likely.
6. `Reach::of_span` now evaluates its carrier three times and allocates a
   `Vec` per call, and `Reach: Clone` now deep-copies it, for every existing
   caller (`intersect.rs`, step-import `build.rs`, topo `offset_derive.rs`,
   `replace_face.rs`) though none reads the points. No decision moves by it;
   the cost is unmeasured. Sure of the fact.
7. The "curved pair" probe makes its two All claims on a *line* (the seam
   ruling, against the plane and against the cylinder, both exact). No curved
   reach (the wall as a face, an arc) is given an All claim in any probe; the
   rim circle only refuses. Sure.

## Per claim

- **C1 no decision moves — stands (read only for the tallies).** The meter is
  an uncommitted local patch, so the tallies cannot be re-taken from the PR;
  it counts (predicate, outcome), so it would not see two decisions swapping
  values inside one outcome. Executed: `rg` on the head finds no reader of
  `.known()`, `KnownPoint` or `Reach::region()` outside `claim` and `extent`;
  `Reach` derives only `Clone, Debug` (no equality reads the points); CI's test
  job is green on geom, geom-brep, topo at default ε, 1e-6 and 1e-12; the
  closure job passed 9383 tests of the rest at default ε. `Reach::Region`'s
  payload did change shape; no site outside `extent.rs` builds or matches the
  variant on the head (`rg 'Reach::Region\b'`), and both demos pass clippy.
- **C2 a claim cannot be made without its proof — falsified in substance.** No
  safe path to a literal claim or a `KnownPoint` outside the two modules
  (read: no `Default`, `From`, public constructor, test-support feature; the
  `Arc` cannot be mutated through `reach()`). But the proof of a tilt claim is
  the caller's numbers (M1), a known point is whatever a caller hands
  `of_face_region` (MINOR 5), and the compile-fail rows do not pin their
  reasons (MINOR 3). Executed.
- **C3 the All door works out its bound itself — falsified** (M1). Arguments:
  `reach` (the caller's, built by `Reach`'s constructors); `against` (the
  caller's carrier or line: legitimate, but not readable off the claim, M3);
  `tilt` (the caller's closure: a datum and a rate, plus the site's kind and,
  for `Fixed`/`Along`, the site itself); `names` (row names, forwarded);
  `band` (the caller's `Band`, not recorded). The range half is the door's
  own and stood: fuzz at `CAD_FUZZ_EFFORT` default, O1/O6 red, far distance
  read from above (R1 red), a reach with no known point is served by reading (no row hands the door
  an `of_cover` reach), the far row is the interval's greater magnitude (O2 red). Executed.
- **C4 the Some door — stands (executed)**: listed points only (their row,
  rp5 for what "listed" means), floor at most the true distance on every kind
  the fuzz draws, side asserted. "Exact on a point" is tested from one side
  only (a floor far too low would pass). The sideless `SomeNonzero` is the
  README's claim ("a known point's is past the band", stand-off being a
  distance) but not the row's ("its side"); disclosed, issue filed, nothing in
  this unit needs it.
- **C5 use — falsified for `over`** on tilt-proved claims (M2) and at the
  boundary (MINOR 2); a reach of another face with a range inside the claim's
  passes the range half, soundly. `AllNonzero::at`: stands (read, and their
  row; I did not re-plant that mutant).
- **C6 known points — falsified as worded** (MINOR 5). The gate, executed:
  green on the clean head, its selftest green, and it fired on my probes
  (`ROSE crates/geom-brep/src/claim/rows.rs: 5 -> 11`). What it guarantees
  beyond the types: that a new or moved *reference by name* to the three
  constructors moves a number a reviewer must edit; nothing about what is
  handed. It is a per-file table copied from the tree. The rule retiring such
  tables (PR 8965) is not on this head (searched `CLAUDE.md`, `docs/`,
  `docs/prompts/`, `memories/`, `work/README.md`, `scripts/gates/` for "copy
  the tree" / "site marker"), so I did not hold the gate to it; by its
  description this gate is the kind it retires.
- **C7 — see the table below; falsified in M3, MINOR 1, 6, NOTE 1, 3.**
- **C8 probes — stand (executed), with NOTE 7 and MINOR 7.** Expected answers
  checked by hand against the geometry (slab `(x,1)` at `−kε`; tool at `0.3ε`;
  rim point at `−2`); each can fail (O2 turns four red, R1 two). Every answer
  is `Bound::Range`; none is answered by the tilt at the public door.
- **C9 mutants.** Re-planted three of theirs, all red as claimed: far distance
  from below (fuzz, slab, strip), floor as ceiling (fuzz), containment always
  passing (`a_claim_is_used_only…`). Six of mine: **red** — O1 cone's lower
  bound read with the least `|h|` (fuzz), O2 Zero decided on the datum with no
  swing (four rows), O6 sphere's upper bound read as its lower (fuzz);
  **survive** — O3 `holds`' tilt half always true, O4 `within` checking the
  low end only, O5 `Bound::Both` keeping only its range half in `Proved`
  (each log shows `Compiling geom-brep`, 6 of 6 rows passed).
- **C10 standing rules — stands for `running` (executed: no file of
  `geom-core` in the diff); flagged otherwise.** `not_below` and `farthest`
  decide a length at `f64` against `Band::rounding()`, whose zero is
  `rounding_charge(1.0)`: a rounding bound deciding something (MINOR 2).
  `SomeNonzero::floor` is held and compared later (`claim_farthest_on_a_side`).
  `AllNonzero::floor` is recomputed by `least_magnitude` beside the `near`
  that `decide_across_reported` actually decided: the same formula twice, and
  the held number is not the decided one.
- **C11 the run.** Run 48882131341, `pull_request`, base
  `oneround/ev-definite-sign`, head the frozen sha: the gate ran (`gate ok`
  green). `test (kernel)`, step by step: scope `-p geom -p geom-brep -p topo
  -p test-utils -p gate-features`; build 9 min; default ε 8081 passed / 1698
  skipped (the six `claim::rows` among them); ε 1e-6 and 1e-12, 7469 passed
  each; slow-set step skipped; doc-tests ran (`geom_brep` 16 + 32 passed, the
  five compile-fail rows among them); slow-set name check green. `slow set`
  job: 41 tests of the files the diff edits. `lint`: gates, rustfmt, clippy
  `--all-features`, rustdoc green. **Not run in the gate**: sweep and
  step-import (only in `closure tests (outside the gate)`, default ε only,
  9383 passed; that job is **red** on a fast-set time bar,
  `sweep::all a_sweep_keeps_the_frame_it_is_handed::an_arc_verbs_loop_…` at
  1.094 s alone against 1.0 s, a test this diff does not touch); `interval`,
  both `demos` jobs, the python suite and tools: skipped. Locally: the roster
  (MINOR 4), the tree-wide name coverage (green), `curve_face::rows::
  every_door_name_carries_a_listed_prefix` (green), and clippy in both demos
  (below).

## C7: what each public item says

| Item | The sentence it means | Flag |
| --- | --- | --- |
| `AllZero<T>` | every point of `reach()` stands Zero from *something*, at *some band* | M3: neither is readable |
| `AllNonzero<T>` | every point of `reach()` stands at least `floor()` on `side()` of something | M3 |
| `AllNonzero::margin` | "the margin the floor stood past the band at" | false: the far reading (MINOR 6) |
| `AllZero::over` / `AllNonzero::over` | the claim stands over `part` | more than its proof on the tilt half (M2); "exactly" (MINOR 2) |
| `AllNonzero::at` | the claim's floor and side hold at a point its reach lists | holds |
| `SomeNonzero<T>` | this point stands at least `floor()` from something, on `side()` if any | M3; names no reach and no carrier |
| `SomeNonzero::over` | the reach lists a point with these coordinates | holds; a name shared with the All claims' `over`, which returns a claim where this returns a `bool` |
| `all` | the All door | M1 |
| `some`, `farthest` | the Some door; every known point through it | hold; `farthest` is a third public maker beside the "two doors" |
| `Against::Surface` | the carrier | holds |
| `Against::Line` | a line "held with a normal" | a plane (MINOR 1) |
| `Bound` | which bound decided | holds; the name is a bare common noun |
| `DatumAt`, `Tilt` | how the caller reads datum and tilt | M1, NOTE 3; not in the approved sentences as a caller's input |
| `All`, `AllRefused`, `SomeRefused` | the doors' answers | `SomeRefused::Zero` means two things (NOTE 1); `AllRefused::InBand` also answers a face that crosses definitely (README-conformant) and a contradiction (M1) |
| `Farthest` | the farthest on each side | holds |
| `KnownPoint`, `Region`, `Reach::{region, known}` | points the constructors placed | MINOR 5 |
| `Reach::of_face_region`, `of_closed_face`, `of_cover` | a face's region / a closed face / a bare cover | NOTE 5 |
| `Cover::stand_off_range` | an enclosure of the signed distance over the cover | holds (fuzz, O1, O6) |
| `Surface::distance_floor` | a bound from below, unsigned, spindle and spline | holds on the spindle row; the spline arm has no row |

## Spec deviations

Reported in the PR body: the claim holds an `Arc<Reach>` (README: "its
cover") — an improvement; the sideless `SomeNonzero` — a narrowing, **scheduled**
(issue file, owed by the spline lanes' unit); the torus distance's fourth
spelling — **scheduled** (issue file); a ball refused — a narrowing,
**unscheduled** (`Measured` and `Face` reaches are refused with it, and those
are what existing sites hold); containment read against where the bound holds
— a shortcut, **unscheduled**, and unsound on the tilt half (M2).

SILENT:
- the tilt's datum and rate are the caller's (described in the body as "says
  only how the datum and the tilt are read", not as a deviation from "no
  caller hands it a length");
- `DatumAt::Middle`, a site kind the approved text does not name, and
  `Fixed`/`Along` taking the caller's point and axis;
- the claims expose no `against` and hold no band;
- `Against::Line` is a plane;
- the roster's three new red lines ("every gate under `scripts/gates/`
  passes" is true and is not the whole of what the diff can move);
- `AllNonzero::margin` returns the far reading;
- the compile-fail codes are unenforced on stable ("each code checked by
  compiling the snippet" was a one-time hand check);
- the filed issue `an-unsigned-carrier-…` cites `claim::range_of` and
  `claim::stand_off`, which do not exist on the head (`Against::range_over`,
  `Against::at`).

## Style

Questions exercised: Q1 (prose sweep and constants grep over the touched
files), Q2 (enforced-by-nobody comments; not the `git blame` half), Q3, Q4
(who cited `Reach::Region(cover)`), Q5, Q6, Q7. Q8: I read `claim.rs`,
`claim/rows.rs` and the gate end to end; of `extent.rs` (4,488 lines, the
largest file touched) only the diff and an outline, **not** the whole file.

- **S1 (Q1)** `claim.rs:236` `least_magnitude`, `geom/src/cover/readings.rs:247`
  `h_least`, and `geom-core/src/k_stats.rs:1426` `near` are one formula (the
  least `|x|` on an interval) spelled three times, two of them new in this
  diff; `props/curved.rs:4317` and `pcurve_cache/projected.rs:460` are older
  cousins. The prose sweep found nothing; the constants grep found these.
  Sure. Class: look for `.max(T::zero()) +` tree-wide.
- **S2 (Q1)** `AllZero::over` and `AllNonzero::over` are the same body, and
  `reach`/`margin`/`bound` are written twice; `AllNonzero` is `AllZero` plus a
  side and a floor in every respect. Likely.
- **S3 (Q1)** `Sign` → `NonzeroSign` is matched by hand in `decided` and again
  in `some`, and a third and fourth time (as `±1.0`) in the rows. Likely.
- **S4 (Q1)** `Against::Line` beside `Against::Surface(Plane)`: two spellings
  of a plane (MINOR 1). Sure.
- **S5 (Q2)** Invariants a comment asserts and nothing enforces: "The line,
  any direction not along `normal`" (`claim.rs:112`); `Tilt`'s "a tilt `t ≥ 0`
  such that every point … stands within" (l.176); `of_face_region`'s "the
  face's cover as its reader reads it" and "each of the boundary's
  `vertices`"; `of_closed_face`'s "the face is all of the carrier". Sure.
- **S6 (Q2/Q5)** The module header says "made by two doors and nothing else"
  and "No caller hands it a length, a lever, a cover or a margin"; the first
  is true of the types, the second is not true of `Tilt` (M1). Sure.
- **S7 (Q3)** In `the_doors_bounds_hold_every_sampled_point` the `AllZero`
  arm (`d.abs() <= band.escalate()`) is on a measure-zero event for random
  regions against random carriers: I expect it never executes. `AllZero`'s
  soundness is held by the three probes alone. Likely (not instrumented).
- **S8 (Q3)** `claim.floor() <= d.abs() + slack`: monotone the easy way; a
  Some door whose floor collapsed toward zero would pass (it would refuse
  more, which no row counts). "Exact on a point" has no row. Likely.
- **S9 (Q3)** `a_claim_is_used_only_where_it_was_proved` refuses `wider` and
  `dipped` both at the *low* end of the range; nothing fails at the high end
  (O4 survives). Sure.
- **S10 (Q3)** The compile-fail rows cannot go red for a wrong reason
  (MINOR 3). Sure.
- **S11 (Q4)** `crates/topo/src/replace_face.rs:2622` and
  `geom-brep/src/intersect.rs:539` still describe `Reach::Region` as the
  variant "its callers hand it"; it is now built only through constructors.
  The sentences read true enough; unsure whether they should name
  `of_cover`/`of_span`.
- **S12 (Q5)** `Region`'s doc: "A reader reads both and adds neither" — a
  reader adds points through `of_face_region` (MINOR 5). `KnownPoint`'s:
  "never by its reader". Sure.
- **S13 (Q5)** `known-point-doors.sh` header: "what the type cannot hold is
  what a caller hands the three constructors" is honest; "a path, an alias of
  `Reach` or a `use … as` rename still spells it" is true; a function pointer
  (`let f = Reach::of_span;`) is counted once however often it is called.
  Unsure it matters.
- **S14 (Q6)** Disclosed and unscheduled: the ball/measured/face refusal; the
  containment shortcut (above). Sure.
- **S15 (Q6)** `known-point-doors.counts` is a measurement (27 references in
  9 files) with a mechanical guard, as Q6 asks; but it is the hand-kept table
  shape the structural track retires, minted by a unit whose point is to
  replace conventions with types. Likely.
- **S16 (Q7)** `Against::at` allocates a `Vec` and builds a `Cover` to read
  one point's distance, per known point. I would have a point reading and
  have the cover's range call it, not the reverse. Taste; likely.
- **S17 (Q7)** `Reach::known()` is a bare list with no word on what each
  point is (which vertex, which edge's end or middle); the rows find one by
  searching coordinates within `1e-12` (`known()` helper in `rows.rs`). The
  natural query of a converting site ("this vertex's known point") has no
  door. Likely.
- **S18 (Q7)** `Tilt` holds a `&dyn Fn`; with `Proved` keeping only `(site,
  far)`, a claim cannot say afterwards what tilt it was proved with. Taste;
  unsure.
- **S19 (Q7)** `AllRefused::InBand` for "the face crosses the carrier
  definitely" (slab at k = 50) reads oddly beside `SomeNonzero` at the same
  face; the README's sentence covers it. Unsure.
- **S20 (Q7)** `decided` computes `mid_param(lo, hi)` twice and turns an
  interval into datum-and-swing so that `decide_across_reported` can turn it
  back into an interval. Taste; likely.
- **S21 (Q8, `claim/rows.rs` whole)** `tilt_alone` reaches into the private
  `bounded` and `decided` to make the tilt answer, which is why the public
  door's tilt paths look covered and are not (MINOR 7). `slack(scale)` is
  `1e-12·(1 + scale)` with no reason at the site. Sure.
- **S22 (fresh instance of the defect being closed)** The unit closes "a
  number a caller vouches for stands as a verdict". `Tilt::read` is that
  defect at the new door, `DatumAt::Fixed` is a caller-chosen datum site, and
  `of_face_region`'s `vertices` are caller-placed points behind a count
  table. Sure.

## Rubric

- **Idiom and structure: 3.** Small, readable, private fields done right;
  but two near-identical claim types, a formula thrice, and a door whose
  second half is a callback.
- **Test quality: 3.** The range half is pinned well (a real counterexample
  search with an independent oracle; six of nine mutants I ran go red). The
  tilt half, `over`'s high end and `Both` are not pinned at all, and the
  compile-fail rows pin nothing but "does not compile".
- **Doc and comment honesty: 2.** "No caller hands it a length", "exactly",
  "a reader … adds neither", `margin`'s doc, and the line form's sentence are
  each untrue as written; the PR body's limits sections are otherwise candid.

## What I executed, and what I only read

Executed: the six `claim::rows` on the head (green); 7 probes of my own
(rp1–rp5 red against the contract, rp6–rp7 print); 9 mutants (3 re-planted,
all red; 6 mine, 3 red and 3 surviving); the compile-fail swap (1); the
known-point gate and its selftest; `recourse_roster` on head and on a
merge-base worktree; `predicate_name_coverage` and the test-utils rosters
(14 green); `every_door_name_carries_a_listed_prefix` (green);
`cargo clippy --all-targets -- -D warnings` in `demos/tour` and `demos/wild`
(both clean, exit 0, own target dir); the hosted run's four job records and three job logs.

Only read: the per-decision tallies (C1); `Cover::range_about`,
`distance_range`, `hull`, `points` (their contracts, not their bodies);
`Reach::foot_on`; `extent.rs` beyond the diff; the spline arm of
`Surface::distance_floor`; `AllNonzero::at`'s mutant; the other gates under
`scripts/gates/` (CI's lint job ran them green). I did not run the full
geom-brep, topo, sweep or step-import suites locally, nor anything at the
interval scalar.
