# Review of PR 8333 — `the-links-cone-takes-the-departure-record`

Frozen head `09db691351eb791279cf3220686aff56dbcd37eb` (`git rev-parse HEAD`
said so before anything was run). PR merge base with main: `2417cd6b9a`.
Every base-against-head comparison below is against **`2417cd6b9a`**, not
the lane's `5f13b8434` (finding 3 says why).

## VERDICT: NOT-MERGEABLE-AS-IS

The reader set, the direction picture and the point picture's
equivalence all hold up under what I ran (70,938 gathered-cone readings
identical base to head; no site of the direction picture forms a point).
What stops it is Ev's own condition: **two classes of bodies that read
on the base refuse on the head**, the PR body says there is none, and
the condition says such a class goes to Ev on the PR before it lands.
A slow-set source walk the hosted run did not select is **red on the
frozen head and green on the base**, because of the door this unit adds.
Beside those, the rows that are meant to tell the two lever designs
apart pin a small part of the contract: 15 of 18 mutants of the "lesser
arm, both bounds" rule pass the whole topo `ci` suite.

---

## Findings

### MAJOR

**M1. A corner with one short edge newly refuses: every direction drawn in a sector is levered at that sector's shortest edge.**
`crates/topo/src/link.rs` `Dir::drawn`, `crates/topo/src/link/picture.rs`
`Dir::cut` / `between` / `mid` (the readers that call them:
`Link::pieces`, `rest::sectors_material`). **DEMONSTRATED. sure** on the
refusals, **likely** on the mechanism.
A cut of a wedge is `Dir::drawn(self, Dir::drawn(self, a, b), self)`, so
it takes `min(ray, a, b)`; every piece end and every probe of a sector
whose corner has one short bound is then read at that short bound's
reach, against every other plane. That is the "least arm" the ruling of
11:52Z rejected for the whole cone ("it reads every Zero at the shortest
edge at the vertex"), come back sector by sector. The base read those
cuts as real points on the wedge's far side, at the long ray's length.
The body: `tier3_tests::half_disc(0.8, h, …)` with a parallelepiped's
corner tied to the post's corner vertex, one box edge of length 0.3
along the bottom arc's tangent and lifted off the wall by a tilt `d`
(lift `0.3·d` at its tip), the other two pointing away from the post. A
valid rest: the wall bends away under the edge. Default witness band
(zero 1e-9, escalate 1e-8), f64:

| post height `h` | base decides `Rest` from lift | head decides `Rest` from lift |
|---|---|---|
| 1 | 1.7e-8 | 1.7e-8 |
| 1e-1 | 1.7e-8 | 3.0e-8 |
| 1e-2 | 1.7e-8 | 3.0e-7 |
| 1e-3 | 1.7e-8 | 3.0e-6 |
| 1e-4 | 1.7e-8 | 3.0e-5 |

At `h = 1e-4` a box edge standing 17 µm off the wall at its tip (1,700
escalation widths) is `Unread(InBand)`; the base rests it. The window is
`escalate / h`. 60 of the 450 bodies of this sweep rested on the base
and refuse on the head (42 `InBand`, 18 `Curved(Unreadable)`); in the
wider tilt sweep (15,552 bodies, three seats, four post sizes, three box
sizes, two origins) 59 do (47 `InBand`, 12 `Curved(Unreadable)`), every
one where the box's edges are longer than the shortest post edge at the
seat. Command and row: "What I executed" and "Rows the fix pass can
lift", row R1. The PR body's "No class of valid bodies newly refuses" is
false, and its "both lever functions agree on every suite decision" is
the reason the suite did not show it: the suite holds no such corner.

**M2. A touch strictly inside a face with no edge on its boundary newly refuses.**
`crates/topo/src/census.rs` `tangent_sectors` (`reach`),
`crates/topo/src/cover.rs` `face_reach_below` / `reach_below`.
**DEMONSTRATED. sure** on the refusal; **unsure** whether any operator
builds such a face today.
`face_reach_below` passes a lone vertex over, and where every loop of
the face is a lone vertex the fold is empty: `BoundaryReachUnread::NoEdge`,
which `tangent_sectors` turns into `Curved(Unreadable)`. The base sized
the whole tangent plane from `face_ball_about` and read it. Probe: a
unit sphere whose one loop is a lone vertex at its pole (`mvfs`, then
the sphere set on the seed face), `tangent_sectors(.., p = (1,0,0),
&[Held::Inside], band)`: base `Ok(1 pieces)`, head
`Err(Curved(Unreadable))`; `face_reach_from` reads 2.0 on both. The PR
body names the lone-vertex face as the one class that "would have"
refused and says it is fixed; the fix covers a face that also has an
edge, not one that has none. A full revolve keeps a wrap edge
(`sweep/src/revolve/full.rs`'s module doc), so I could not show an
operator-built body of this shape; I did not build sweep to try. Row R2.

**M3. `geom-brep::all recourse_roster::every_decided_name_is_read` is red on the frozen head and green on `2417cd6b9a`.**
`crates/geom-brep/src/extent.rs` `settle_at_bounds`;
`crates/geom-brep/tests/recourse_roster.rs` `CARRIERS`. **DEMONSTRATED
(a red slow-set row). sure.**
```
cargo nextest run --profile ci --ignore-default-filter -p geom-brep \
  -E 'test(=recourse_roster::every_decided_name_is_read)'
head: FAIL  a forwarder no carrier declares: `settle_at_bounds` hands its
            parameter `straddle_name` to a decide site, so its callers'
            names are read nowhere — declare it a `NameCarrier::Call`:
            extent.rs: settle_at_bounds: straddle_name
base: PASS
```
The new public door takes its straddle row's name as a parameter and
geom-brep's roster does not know it as a carrier, so by that census the
names its callers pass (the link's six new straddle rows among them:
`link_plane_straddle`, `link_wedge_straddle`, `link_ahead_straddle`,
`link_arc_straddle`, `link_second_order_straddle`,
`link_nappe_straddle`) are read nowhere. Topo's own roster row
(`topo::all recourse_roster::every_decided_name_has_its_door_and_every_site_is_read`)
passes on the head. The test is in
the slow set; the hosted run selected 23 of 2,970 slow tests and this
was not one (the diff edits neither its file nor its name), so the
nightly would have found it on main.

### MINOR

**3. The lane's differential base holds 458 lines of the lane's own change.**
PR body, "Verdicts that moved"; commit `5f13b8434`. **sure.**
`5f13b8434` is the lane's merge of main, and its first parent
(`07d3d5b713`) already carries `geom_brep::settle_at_bounds` with
`decide_at_lever_off` re-routed through it and `Sector` / `Cone` generic
over the picture (`git diff --stat 2417cd6b9a 5f13b8434 -- crates`: 5
files, +458 −99). So "base against head, zero moves" never measured
those two steps; the PR body calls `5f13b8434` "main at or past
`2417cd6b9a`", which it is not. My own differential from `2417cd6b9a`
found nothing on the point picture (L5), so the claim survives; the
measurement as described does not support it.

**4. The rows that "tell the designs apart" pin a small part of the rule: 15 of 18 mutants survive topo's whole `ci` set.**
`crates/topo/src/link.rs` `arm_rows`, `dir_rows`;
`crates/topo/src/census.rs` `departure_feed_rows`. **DEMONSTRATED
(mutants). sure.** Each mutant is an env-switched one-site change; the
run is `cargo nextest run -p topo --profile ci` (4,737 tests with the
switch compiled in, all green with no mutant selected).

| | mutant | result |
|---|---|---|
| A | `Dir::drawn` takes its second parent's arm | survives |
| B | `Dir::ahead` at `self.arm`, not the lesser | survives |
| C | `Dir::side_along` at `x.arm` | survives |
| D | `Dir::clears` at `self.arm` | survives |
| E | `second_order::cusp` at `d0.arm()` | survives |
| F | `second_order::one_circle` at `qa.arm()` | survives |
| G | `Dir::turn` read at the bound from below alone | survives |
| H | `Dir::side` read at the bound from above alone | **red**: `dir_rows::a_directions_side_is_agreed_at_both_bounds_of_its_arm` |
| I | `second_order::thorns`' cycle arm: its first horn's, no fold | survives |
| J | `second_order::parts`: the arm not lowered to the bound's | survives |
| K | `second_order::kind`: `ends[0]`'s arm, no fold | survives |
| L | `second_order::second`: the charge read at the bound from below at both bounds | survives |
| M | `turned`: a half or whole plane's reach from above alone | survives |
| N | `rest::whole_nappes`: the first lobe's arm, no fold | **red**: four `apex_rows` (`a_nappe_is_read_at_its_shortest_ruling…`, `two_nappes_in_band_of_each_other…`, f64 and Interval) |
| O | `Dir::of_departure`: the reach from below alone (a bound dropped at the feed) | survives |
| Q | `Dir::turn` at `self.arm` | **red**: `dir_rows::a_turn_is_levered_at_the_lesser_of_its_two_arms` |
| S | `Dir::zero_over`: the arm from above, the stretch a thousandth as wide | survives |
| T | `Dir::off_reach`: the slack dropped, the offset a thousandth | survives |

Two causes. Every re-fed row states its arms exact (`Dir::row`,
`ex(..)`, `fixture_lever`), so nothing but `dir_rows`' one side row
reads an arm known between two bounds: "at both bounds" is pinned for
`Dir::side` and for no other reader. And
`each_decision_is_levered_at_the_lesser_of_its_two_arms` reads two turns
and one `corner_fan` in the order `(long, short)`, so "whichever bound
is long" in its doc is not exercised (A survives).

**5. `departure_feed_rows::a_curved_bound_enters_the_cone_at_its_reach_from_the_vertex` cannot go red when a bound is dropped, and its far distance is not `√101`.**
`crates/topo/src/census.rs`, `departure_feed_rows`. **sure** (mutant O;
arithmetic).
From the minor axis's end `(0, 1)` of `x²/100 + y² = 1` the squared
distance is `101 − 2y − 99y²`, greatest at `y = −1/99`: the far
distance is `√(101 + 1/99) ≈ 10.0504`, not `√101 ≈ 10.0499`. `√101` is
the distance to the major axis's end, a sample, so it is the bound from
below; the assertion `below ≤ far ≤ above` with `far = √101` holds with
the bound from above replaced by the bound from below, which is mutant
O. The row does go red under the implementer's mutant (the diameter),
which is the one thing its second assertion (`above < 19`) pins.

**6. `Dir::mid` (and `references`, which is two copies of it) is ill-conditioned for a wedge near half a turn, and at f64 hands back a probe decidedly off its own plane.**
`crates/topo/src/link/picture.rs` `Dir::mid`, `Dir::between`,
`Dir::references`. **Measured value. likely** that it can move a
verdict; **sure** on the numbers.
The unit sum of two units `π − δ` apart has length `δ`, so its direction
carries the units' rounding over `δ`. Two units in the plane of normal
`(1,2,3)/√14`, arm 1e3, band (1e-9, 1.5e-9): at `δ = 1e-6` the turn is
decided Positive (a millimetre) and the mid reads `Negative` against the
plane both units lie in (2.8e-9 m off it, 3.2e-8 m off the true
bisector); at `δ = 1e-8`, 1.2e-6 m off its plane and 7.5e-6 m off the
bisector, read `Positive`. At arm 1 the same error leaves the band's zero at
`δ = 1e-8` (1.2e-9 m, read in band). The point picture's `mid` of two real points has no such
amplification, so this is new with the picture: a wedge's one probe and
both of a parity arc's references come from it. `[simple.conditioned]`
asks for the well-conditioned form. Exactly opposite units give a NaN
direction, which every reading refuses (checked). Row R3.

**7. "Excluded by type" is not: a link of points takes horns and lobes, and the point entry reads a horn-only link as a rest.**
`crates/topo/src/link.rs` `Link::of_tangent` (in the generic
`impl<T, R: Picture<T>> Link<T, R>`), `rest::one_material`,
`rest::judge`, `rest::by_round`. **DEMONSTRATED. sure.**
`TangentPiece<T, R = Point3<T>>`'s `Horn` and `Apex` arms do not depend
on `R`, and `of_tangent` is generic, so `Link::<f64>::of_tangent(p,
vec![TangentPiece::Horn(h)])` compiles and returns a link of points
holding a horn. `rest::one_material` on it: `Rest`. The same horn in a
tangent link through `one_material_tangent`: `Unread(Curved(Unreadable))`.
`judge` and `by_round` still refuse it, by their runtime `a.tangent()`
guards, and the row that pinned those guards
(`tangent_rows`' "No reading but the one-material one takes a tangent
link") was deleted as redundant. No production caller builds such a
link; the type does not stop one. Row R4.

**8. Three things the PR body or the rulings defer have no file.**
PR body "Deviations"; `work/oneround/the-booleans-cones-take-the-direction-picture.md`.
**sure** (`git diff --name-status 2417cd6b9a HEAD -- work`: two rows
added, two modified).
(a) `Sector::outward` and the sheet's fields as `UnitVec3`: the ruling of
13:51Z says "a row the lane files"; none is filed. (b) The ruling's
two-cubes body is called "the second unit's row", and the second unit's
row does not mention it (`grep -i cube` on it: nothing). (c) The same
ruling asked for the nappe centre's depth to come to review "with the
apex rows' verdicts measured both ways and one row where the two
differ"; the PR body has one sentence ("No verdict of the suite moves")
and no row.

**9. The door admits unit directions by type only at its four new constructors; the workhorse still takes free vectors.**
`crates/topo/src/link.rs` `metric::Distance::departure`, and its callers
`Dir::side` / `turn` / `ahead`, `picture.rs` `side_along` / `turn_zero` /
`ahead_zero`, `rest::rise_sign`, `second_order::toward` / `second`.
**sure.**
Every plane side, turn and lead of the direction picture is
`Distance::departure(Departure::Rise(v: Vec3), n: Vec3, arm)`, the
`(free vector, free vector, arm)` shape the ruling of 13:47Z rejected
as a new constructor "because it admits a lever-scaled vector".
`rest::off_planes` passes it `axis * cos + w * (sin * k)`, a weighted sum
(unit by its construction, as the ruling says). I found no caller
passing a non-unit where a unit is meant, but that is held at about
fifteen call sites by convention, and the doors row counts constructor
names. `second_order::unit` is `UnitVec3::squared`, which normalises: at
`cusp`, `beside` and `misses` every argument is a normalised vector or a
sector's outward normal, so each is a unit already; the squaring would
silently rescale one that was not, and turns a zero vector into poison.

**10. The nappe centre's arm `l` is longer than anything of the nappe reaches along its axis.**
`crates/topo/src/link.rs` `rest::WholeNappe::centre`, `rest::at_apex`.
**BY-INSPECTION. likely.**
For plane sides the deviation changes nothing: `off_planes` has already
required `cos α·(axis·n)·l` definite past the spread and the slack,
which is the base's reading at depth `l·cos α`. For the turn, lead and
clearance readings inside `material_round` it scales every distance by
`1/cos α`, unbounded as the cone flattens, while the reading's slack
stays in metres; so the tie's protection is weakened by that factor and
a Zero at depth `l·cos α` can become a definite sign at `l` (the PR body
says "in-band to definite" only). In the README's terms a definite sign
reads its extent from below, and nothing of the nappe stands `l` along
its axis: the cone's cap is at `l·cos α`, and on a plain solid cone the
point `l` along the axis is outside the solid. I could not build a body
where the sign is wrong (it needs a tied apex and a wedge ray within
`escalate/l` of the arc), so this stays a strain, not a defect; see
finding 8(c).

**11. The slack rule calls Zero what the approved sentence does not.**
`crates/topo/src/link.rs` `metric::settle_reported` under
`settle_at_arm`. **Worked and executed. likely.** Pre-existing rule; this
unit is what puts it behind "one agreement".
One reading `m = 0.9e-9` at an exact arm, band (1e-9, 1.5e-9), 2e-9 of
slack (a tie of 1e-9) or of gap. Slack rule: `Zero`. Gap rule
(`decide_at_lever_off`): refused. The datum is anywhere in
`[−1.1e-9, 2.9e-9]`; its bound from above, 2.9e-9, is decided Positive.
Under the sentence ("`AllZero`: … proved by a bound from above over the
cover, decided Zero") this is at most `SomeZero`, which "proves neither
All claim … and is no type of its own". It is harmless where a link's
Zero only refuses or goes one order down. It is acted on in
`on_ray` / `Cone::closes`, `rest::kept_bound`, `Sector::place`'s `Bound`,
and `second_order::kind`'s `(Ok(Zero), Some(g)) if flat => g`. For a tie
the lane's defence holds (the tie is itself a decided coincidence). It
does not carry over to `Reading::charged`, where the slack is a
first-order residue and no coincidence was decided: `kind` acts on a
Zero read under a charge that may be many band widths. Row R5.

### NOTE

**12. `rest::on_carrier` now reads a line edge's far vertex only; drawn rays and curved bounds no longer read on a cylinder's ruling. SILENT.**
`crates/topo/src/link.rs` `rest::on_carrier`. **likely.** The base read
any ray's point at its length against the carrier, so a fan direction
along the axis was "on the ruling"; the head returns `false` for every
`Dir` with no `far`. The move is toward refusal. No body of my battery
moved for it. `Dir::far` has no other reader (grep), so L1's "kept for
`on_carrier` only" holds.

**13. `settle_at_bounds`' doc says more than is so.** `crates/geom-brep/src/extent.rs`.
**sure.** "The one implementation of 'both and agree': every both-bounds
reading comes through it". `decide_at_levers` and `read_off` call the
private `agreed` directly, as before. Nothing gates its callers: it is
`pub`, takes any closure as the rule at one length (one that ignores the
lever included), and no script or row counts who calls it.

**14. A second, uncounted spelling of a row's stated arm.** `crates/topo/src/link.rs`
`Dir::row`, `crates/topo/src/link/apex_rows.rs` `ex`. **likely.**
`lever-fixtures.counts` counts `fixture_lever(`; `Dir::row` and
`apex_rows::ex` mint the same thing through
`ExtentBall::point(o + v).lever_from(o)` inside `#[cfg(test)]`, which
`lever-doors` strips. About a hundred rows state an arm through
`Dir::row`; the pin moved by 8.

**15. Moves between refusals, and newly decided bodies.** My sweeps, base
to head: 43 + 3 + 2 bodies `InBand → Rest` (each one I read is right: a
lift just past the band at the box edge's own length, or an edge up the
wall's ruling that the wall keeps), 38 + 4 `Curved(Unreadable) → InBand`,
16 + 4 `InBand → Curved(Unreadable)`, 6 `InBand → Unanalysed`. No
`Rest ↔ Crossing` flip in 22,842 bodies. **sure** on the counts.

**16. The re-baselined apex row is right.** `apex_rows::a_nappe_off_every_plane_…`.
**sure.** The two rulings are one direction, so their distance apart is
exactly zero: `NoTangentPlane`, as f64 and the near-origin apex already
read.

---

## Per claim

- **L1. Stands (read, grep, and one executed probe).** No `p + u·l`, no
  ball, no reach on `Dir`; `Dir::far` read by `on_carrier` alone; the
  generic readers reach the point primitives only through `Point3`'s
  impl. `judge` / `by_round` take a link of points by signature; finding
  7 is the hole beside it.
- **L2. Stands as built, with M1 as its cost; the rule is mostly
  unpinned (finding 4).** Every decision site I read goes through
  `settle_at_arm` or `settle_charged_at_arm` at the lesser arm. A Zero is
  served from the bound from above by `agreed`. `off_reach` and
  `zero_over` read one bound and are sound: both convert metres to the
  unit measure by dividing by the smallest length, which gives the
  widest stretch (read; mutants S and T show no row depends on it). The
  ruling's counterexample, executed: the mid direction has
  `n·mid = +0.0729`, read `Positive` at arms 1 and 3; `meet` reads Zero;
  the probe at `t = 0.61` reads Negative. That is right for what the
  picture claims (the bisector direction's side at every length) and it
  makes no claim about the chord's midpoint at mixed lengths.
- **L3. Falsified in part** (finding 9): by type at four constructors,
  by convention at `Distance::departure`.
- **L4. Stands on the code (read), strained on the meaning** (findings
  11, 13). No third agreement written by hand in the diff.
- **L5. Stands (executed).** 70,938 gathered-cone readings (700 cones ×
  three ε × far, short and thousandfold probes; `Material` and the
  published `SideCode`) byte-identical between `2417cd6b9a` and the
  head; the 17 cone and link fuzzers (line cones, given sides, the
  consumers' paths, a curved bound tied with a sheet, the Interval
  oracle rows) under three pinned seeds print identical counts on both.
  `Point3`'s impl read against the base line by line: same
  operations in the same order; `one_material`'s point entry drops only
  arms that returned nothing for a link with no tangent face.
- **L6. Falsified in part.** No suite verdict claim was re-measured by
  me. The three rows: `dir_rows` goes red for its reasons (H, Q);
  `arm_rows` does not for a drawn direction (A); the feed row does not
  for a dropped bound (O, finding 5). The re-baselined value is right
  (16).
- **L7. Falsified** (M1, M2).
- **L8.** (a) a strain, the asked row missing (10, 8c): a shortcut that
  owes a follow-up. (b) sound as a bound from below (a fold over fewer
  points of the face only lowers it), and the cause of M2 where the fold
  is empty: an improvement on the letter with a hole. (c) deferred with
  no file (8b). (d) not excluded by type (7). SILENT: finding 12; the
  differential base (3).
- **L9.** Sentence 2 held on every reading I executed. Two things the
  build shows that no sentence says: a direction drawn in a sector takes
  the least arm of the sector's bounds (M1), where the sentence gives a
  drawn direction "the extent it is used over: that same part, or the
  face the direction lies in" and the face reaches much farther; and a
  curved bound's tangent levered at its edge's far distance is, under
  the approved definite-sign sentence, neither a bound from below over a
  cover nor a known point's stand-off (the edge's far point is not on
  its tangent ray; from the ellipse's minor end it stands 1 off it at
  reach 10). That second one has a home already
  (`a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray`),
  and this unit neither adds to it nor removes it.
- **L10. Mostly stands; see Style.** One reader set, verified by reading.
  Written twice: `fan` / `turned`. Methods only one impl can mean:
  `ball_of`, `point_ball`, `near`, `carried`, `zero_over`, and
  `references`' `q` and `arc`.
- **L11. Stands (executed).** `scripts/run-gates.sh` with
  `GATE_BASE=2417cd6b9a`: exit 0, "none above the base's" on
  `lever-doors` and `cover-kind-match`, `lever-sources` OK. The diff touches
  nothing in `geom-core`. `settle_at_bounds` is not a `running` door; it
  is an ungated public agreement (13). `face_reach_below` is a
  crate-private fold over an existing door.
- **L12. Falsified in part** (8). The second unit's acceptance does name
  `Cone::gathered`, `Fan::rays`, `BoundSupport::Conic`'s bound and the
  tie's two acts. It should also inherit `Reading.own`, which only the
  Boolean's cone sets and which `Dir`'s readings ignore.
- **L13. Falsified**: the hosted run is green and the frozen head is not
  (M3). See "The run".

---

## The run (L13)

`test (kernel)`, job 145751873335, step by step from the record:
built `geom-brep step-export step-import stl sweep topo test-utils` under
the `ci` profile; default ε: 10,833 run, 10,833 passed, 2,809 skipped
(the slow set), then 13 re-run alone for the 0.25 s bar; ε 1e-6 and
1e-12: `package(geom-brep) | package(topo)` only, 7,191 each, all passed
(sweep did not run at either); the all-tier slow step skipped; "the
slow-set tests this diff adds or edits": **23 of 2,970** (22 topo, 1
geom-brep; the list is in the log); doc-tests of the seven packages, all
passed (topo 17 + 32). Skipped by the change filter: demos, the python
suite, tools, the step fixtures, the sym instrument, the viewer wasm
build, and the **`interval`** job.

Run here on the clean frozen head:

`cargo nextest run --profile ci --ignore-default-filter -p topo -p geom-brep`
over the slow-set tests of the four binaries (`topo`, `topo::all`,
`geom-brep`, `geom-brep::all`) that read source, 105 chosen by reading
each test's body for a source read (`include_str!`, a directory walk, a
census, a `.rs` path, `production_`; over-selecting on purpose):
**101 passed, 4 failed.**

| test | head | `2417cd6b9a` |
|---|---|---|
| `geom-brep::all recourse_roster::every_decided_name_is_read` | **FAIL** | PASS (M3) |
| `topo face_normal::tests::no_source_file_folds_the_bit_by_hand` (names `sweep/src/blend/battery.rs`, `topo/src/injective.rs`) | FAIL | FAIL |
| `topo pcurves::lift_agreement_rows::no_file_outside_the_mint_pins_a_chart_branch` (`boolean/ops_gate_finding_set_rows.rs` 2, listed 1) | FAIL | FAIL |
| `topo live::tests::production_reads_an_edges_curve_only_through_the_view` (`census.rs:6811` `curved_edge_at`, `tied_vertex.rs:66` `leaving`) | FAIL | FAIL |

The last three are red on main's own merge base and touch nothing this
diff edits: for the orchestrator, not for this lane. Before narrowing to
the source readers I let the whole slow set of the four binaries run to
256 of 860 (it was then inside multi-minute quadrature rows in a debug
build, and I stopped it): 254 passed and two `geom-brep` rows failed,
`curve_pair::pose::window::oracle::a_window_reading_the_dense_distance_contradicts_is_pinned_red`
(red on the base too: its pinned text prints `radius: 457.4…` where the
run prints `radius: Size(457.4…)`) and
`…::each_window_reading_holds_on_a_dense_distance` (a per-run seed,
`CAD_FUZZ_SEED=0x319b30bf02149dca`; green on the base under another
seed; nothing under `curve_pair/` calls the door this diff changed, by
grep). Slow tests of these crates that are in neither run were not
run.

`(cd demos/tour && cargo clippy --all-targets -- -D warnings)` and the
same in `demos/wild`, on the clean head with a target dir of their own:
both exit 0, no warning.

---

## Rows the fix pass can lift

`seat_r` is `census::self_touch_curved::seat` with the post's radius and
height as parameters (`R` → `rr`, `H` → `hh`, `UP` → `0.4 * hh`).
R1 to R5 restate probes I ran, with an assertion in place of the
probe's print; the rows as printed here were not compiled verbatim.

```rust
// R1 (M1). Green on 2417cd6b9a, red on the head.
#[test]
fn a_box_edge_off_a_wall_rests_whatever_the_posts_shortest_edge() {
    let c = Point3::new(0.3, 0.2, 0.0);
    for h in [1.0, 1e-2, 1e-4] {
        // 3e-7 m off the wall at the edge's tip: thirty escalation widths.
        let d = 1e-6;
        let edges = [[d * 0.3, 0.3, 0.0], [0.3, -0.1, 0.1], [0.3, 0.05, -0.1]];
        let (body, corner, ties) = seat_r(0.8, h, c, Seat::Corner, edges);
        let (_, verdict) = read(&body, corner, &ties);
        assert!(matches!(verdict, TouchVerdict::Rest(_)), "h = {h}: {verdict:?}");
    }
}

// R2 (M2). `Ok` on 2417cd6b9a, `Err(Curved(Unreadable))` on the head.
#[test]
fn a_touch_inside_a_face_with_no_edge_reads_its_tangent_plane() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(Point3::new(0.0, 0.0, 1.0), true).unwrap();
    let carrier = body.add_surface(geom::Surface::Sphere {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, tol),
    });
    body.set_face_surface(
        seed.face,
        crate::euler::FaceSurface::Shared { key: carrier, sense: true },
    )
    .unwrap();
    let geo = snapshot(&body);
    let p = Point3::new(1.0, 0.0, 0.0);
    assert!(tangent_sectors(&body, &geo, seed.face, p, &[Held::Inside], band).is_ok());
}

// R3 (finding 6). Red on the head: the mid reads Negative at delta 1e-6.
#[test]
fn a_wedges_mid_lies_on_the_wedges_plane() {
    let band = Band::new(1e-9, 1.5e-9).unwrap();
    let m = Vec3::new(1.0, 2.0, 3.0).normalize();
    let u0 = Vec3::new(2.0, -1.0, 0.0).normalize();
    let v = m.cross(u0);
    let arm = LeverBounds::Exact(fixture_lever(1e3));
    for delta in [1e-3f64, 1e-6, 1e-8] {
        let ang = core::f64::consts::PI - delta;
        let u1 = u0 * ang.cos() + v * ang.sin();
        let (a, b) = (Dir::at(UnitVec3::squared(u0), arm), Dir::at(UnitVec3::squared(u1), arm));
        let side = Picture::side(Picture::mid(a, b), Point3::origin(), m, Reading::plain(band));
        assert!(!matches!(side, Ok(Sign::Positive | Sign::Negative)), "delta {delta:e}: {side:?}");
    }
}

// R4 (finding 7). Compiles and prints `Rest` on the head.
#[test]
fn a_link_of_points_takes_no_horn() {
    let band = Band::new(1e-9, 1.5e-9).unwrap();
    let p = Point3::origin();
    let bound = Bound {
        edge: crate::entity::EdgeKey::default(),
        line: false,
        circle: false,
        bend: Vec3::new(0.0, 1.0, 0.0),
    };
    let d = Dir::row(Vec3::new(1.0, 0.0, 0.0));
    let horn = Horn { outward: Vec3::new(0.0, 0.0, 1.0), apex: p, ends: [(d, bound), (d, bound)] };
    let link: Link<f64> = Link::of_tangent(p, vec![TangentPiece::Horn(horn)]).unwrap();
    assert!(!rest::one_material(&link, band).is_rest());
}

// R5 (finding 11). Prints what each rule reads; no assertion is owed
// until one rule is chosen.
#[test]
fn the_slack_rule_and_the_gap_rule_on_one_reading() {
    let band = Band::new(1e-9, 1.5e-9).unwrap();
    let arm = LeverBounds::Exact(fixture_lever(1.0));
    let d = Dir::at(UnitVec3::squared(Vec3::new(1.0, 0.0, 0.9e-9)), arm);
    let slack = Picture::side(d, Point3::origin(), Vec3::new(0.0, 0.0, 1.0), Reading::tied(band, 1e-9));
    let gap = geom_brep::decide_at_lever_off(
        ("link_plane", "link_plane_straddle"), arm, Some(2e-9),
        |l| geom_core::Margin::of(0.9e-9 * l.length()), band,
    );
    assert_eq!(slack.ok(), Some(Sign::Zero));
    assert!(gap.is_err());
}

// R6, R7 (finding 4; written after the sweep, NOT run against the mutants).
#[test]
fn a_drawn_direction_takes_the_lesser_arm_whichever_parent_is_long() {
    let (long, short) = (at(1.0, 0.0, 1e3), at(-1.0, 0.0, 1.0));
    for (a, b) in [(long, short), (short, long)] {
        let d = Dir::drawn(UnitVec3::squared(Vec3::new(0.0, 1.0, 0.0)), a, b);
        assert!(matches!(d.arm(), LeverBounds::Exact(l) if l.length() == 1.0));
    }
}
#[test]
fn a_lead_is_levered_at_the_lesser_of_its_two_arms() {
    let rd = Reading::plain(band());
    let (long, short) = (at(1.0, 0.0, 1e3), at(5e-10, 1.0, 1.0));
    assert_eq!(Picture::ahead(long, Point3::origin(), short, rd).ok(), Some(Sign::Zero));
}
```

---

## Style

Questions exercised: **Q1** (prose sweep and a constants sweep over
`link.rs`, `picture.rs`, `second_order.rs`), **Q2**, **Q3** (by mutants,
finding 4), **Q4**, **Q5** (`link.rs`'s and `second_order.rs`'s headers
against their contents), **Q6** (finding 8), **Q7**, **Q8** (`picture.rs`
and `second_order.rs` end to end; `link.rs`'s outline, header, `metric`,
the `Dir` and tangent builders and `rest`, not every line of its 8,074).
The stance's last bullet (a fix minting the defect it closes) is S1.

- **S1. `fan` and `turned` are one builder written twice.**
  `crates/topo/src/link.rs` `fan`, `turned`. The eight-turn ladder (`a`,
  `(a+b)·s`, `b`, …), the `take(len/2 + 1)` for a half and the closing
  wedge are the same lines, once over rim points and once over
  directions; no sentence says so. In the unit whose rule is "the shared
  readers are written once". The prose sweep (`verbatim|re-derived|…`)
  finds nothing in these files; the data does. **sure.**
- **S2. Seven spellings of "a unit's rise off a plane at an arm, at both
  bounds".** `Dir::side`, `Dir::turn`, `Dir::ahead` (`link.rs`),
  `Dir::side_along` (`picture.rs`), `rest::rise_sign` (`link.rs`),
  `second_order::toward`, and `second_order::gap`'s charge: each is
  `settle_at_arm(names, arm, |l| Distance::departure(Rise(u), n, l), rd)`
  with its own name pair. **sure.**
- **S3. Straddle row names are scattered string literals.**
  `LINK_PLANE_STRADDLE` is declared in `picture.rs` and again in
  `second_order.rs`; `"link_nappe_straddle"` is written five times in
  `rest` with no constant; `dir_rows` writes `"link_plane_straddle"` by
  hand. Elsewhere in `link.rs` a K row is a constant. Look also at
  `LINK_ARC_STRADDLE`, `LINK_SECOND_ORDER_STRADDLE`. **sure.**
- **S4. `Picture` carries methods one impl cannot mean.** `ball_of`,
  `point_ball`, `near` (for `Dir`: nothing, nothing, `None`);
  `carried` (identity); `references` (ignores `q` and `arc`, returns one
  direction twice); `zero_over` (identity for points); `turn_zero` /
  `ahead_zero` (ignore `rd`). Every one of `Dir`'s seventeen methods
  ignores `p`, and `cut` ignores `m`. I would have split the ball
  (already its own trait, `Pictured`) and the parity arc's reach out of
  the trait. **likely.**
- **S5. `Picture::offset` returns metres in one impl and a pure number
  in the other.** "In the picture's own measure" is carried by a
  comment; `Against::Off(Option<T>)` and `crossing`'s `zero` hold the
  same untyped `T`. The two generic readers that use it today
  (`crossing`, `crosses`) are consistent; a third that compares it with
  a band width would compile and be wrong for one picture. **likely.**
- **S6. For `Dir`, `ArcReach` has no meaning and is still walked.**
  `Cone::winds` tries `[Near, Out]`; `carried` and `references` return
  the same thing for both and `clears` differs only in the K row it
  records under (`LINK_ARC` or `LINK_ARC_REACH`), so a failed first read
  is repeated identically under a second name. The unit row's table says
  "one reach (no `Out`)". **sure.**
- **S7. `second_order::second` takes `rd` and opens with `let _ = rd;`**,
  then reads `rd.band`. `second_order::parting` is a one-line forward to
  `Distance::parting_at`. **sure.**
- **S8. `link.rs`'s header describes the file before this unit.** "Every
  sign decided here is a point's signed distance from a plane or from a
  … carrier … `metric::Distance` is built only from a point and a plane,
  or from a segment and a round carrier, … or from a bound's departure":
  it is now also built from unit directions at an arm, four ways. "A
  cone of directions at a point is a `Cone`" uses the phrase for every
  cone, where the unit makes it one of two pictures; the header never
  says "picture" or `Dir`. "which `rest::one_material` reads only where
  its first order decides; no other reading takes such a link
  (`rest::judge` and `rest::by_round` refuse it)": the tangent entry is
  `one_material_tangent`, and the PR says the refusal is now the type's.
  `second_order.rs`'s header still points at `rest::one_material`. The
  doc rotted; the code is what was meant. **sure.**
- **S9. `link.rs` has accumulated.** 8,074 lines: an inline `mod metric`
  (480 lines), an inline `mod rest` (1,520 lines, 41 functions), eight
  inline test modules (2,040 lines) after twelve file modules. This unit
  added to the file itself: `Dir` and its three readings, `turned`,
  `rise_sign`, the apex reader's rewrite, `dir_rows`, `arm_rows`. `Dir`
  is now in two files (the struct and `side` / `turn` / `ahead` in
  `link.rs`, its `Picture` impl in `picture.rs`), while the point
  picture's primitives (`wedge_settle`, `ahead_settle`, `within`,
  `on_plane`, `ray_meets`, `to_segment`, `ArcReach`) stay in `link.rs`
  under an impl that lives in `picture.rs`. The apex reader (`at_apex`,
  `off_planes`, `nesting`, `rulings_against`, `whole_nappes`, about 400
  lines, `Dir` only) sits inside `rest` where `second_order`, also `Dir`
  only, is a file. **sure** on the facts, **likely** that it wants a cut.
- **S10. `LinkFace::tangent`, `Link::tangent()` and the `a.tangent()`
  guards are dead on a link of points** unless finding 7's hole is used:
  only `FaceSector<T, Dir<T>>::tangent` sets the field. `rest::planar`
  reads it generically. Either the field belongs to the direction
  picture's face, or the guards are live and want their row back.
  **likely.**
- **S11. The unit row carries status that is no longer true.**
  `work/oneround/the-links-cone-takes-the-departure-record.md`'s
  "Progress (2026-12-05, `dce24e45e`)" paragraph says "nothing builds a
  `Sector<T, Dir<T>>` yet" and lists step (2) as left; "Built so far
  (`83d448ca1`)" likewise. CLAUDE.md: no status scaffolding in the diff.
  **sure.**
- **S12. `departure_feed_rows`' doc states a measurement as a fact**
  ("its far distance from the vertex is `√101`", "reads half what it
  read at the diameter"); the first is off (finding 5). The lone-vertex
  row re-fed beside it (`an_edge_fan_reaches_the_faces_far_side`) has
  the same shape, `below ≤ reach ≤ above`, and mutant M passes it.
  Class: every "the arm holds X" row; I would look at each for whether
  it can tell `Between` from `Exact`. **likely.**
- **S13. `cover-kind-match.readers`' two new rows give one reason
  twice** ("a looser bound widens the arm, so more of its readings
  straddle … and refuse"). For `face_reach_below` a looser bound is a
  smaller one, and M1 shows what a small arm does: it does not straddle,
  it reads in band. The direction `refuses` is right; the sentence is
  not the mechanism. **likely.**
- **S14. `Dir::row` and `Dir::row_line` are test constructors in the
  production type**, `#[cfg(test)]` inside `impl Dir`, where the other
  rows keep theirs in the row files. Taste. **unsure.**
- **S15. `one_material` and `one_material_tangent` share a prefix**
  (`reading(link, link, band)`, `held_closed`) and a suffix
  (`sectors_material`), with the tangent arms between. Not a reader
  written twice, but the two entries are told apart by name only; the
  type would allow one entry over `R` with the tangent arms behind a
  picture method. Taste. **unsure.**
- **S16. `settle_at_bounds`' genericity over `E`** exists for one caller
  (`metric::Refusal`); `decide_at_lever_off` uses `Indeterminate`. An
  abstraction with one user of its freedom, in a public function.
  **unsure.**

---

## Rubric

- **Idiom and structure: 3.** The trait split is real and the readers
  are single, verified by an identical point-picture differential; but
  the trait is wide for what one impl can mean (S4–S6), a builder is
  duplicated (S1), and the type hole of finding 7 sits beside a row
  deleted for being unnecessary.
- **Test quality: 2.** 15 of 18 mutants of the unit's own rule survive
  the suite; the rows named as telling the designs apart cannot go red
  for a dropped bound or a wrongly drawn arm; no row holds an arm
  between two bounds outside one test.
- **Doc and comment honesty: 3.** The one-bound sites are disclosed and
  correctly argued; the deviations are mostly disclosed. Against that:
  "no class newly refuses" (M1, M2), the base that was not the base (3),
  "by type" (7), "every both-bounds reading comes through it" (13),
  `√101` (5), and a module header one unit behind (S8).

---

## What I executed, and what I only read

Executed (target dirs outside the worktree: `/home/user/review-target`
for the head, `/home/user/base-target` for a second worktree at
`2417cd6b9a`; a `Compiling topo` line seen in each build log):

- **Body battery**, base and head, f64, witness band:
  `census::self_touch_curved` bodies (`half_disc` post, a grafted
  parallelepiped's corner at the post's corner, inside its arc, inside
  its wall; the thorn fixture): 6,840 bodies (5 post sizes × 2 origins ×
  56 edge triples × 4 edge scalings × 3 seats, and 120 thorns). 11
  moved, none `Rest → refused`. 359 fixture constructions panicked on
  both sides (a 1e3-scaled parallelepiped fails `mapped_cube`'s
  planarity), counted as no reading.
- **Tilt sweep**, base and head: 15,552 bodies. 162 moved (finding 15,
  M1).
- **Short-edge sweep**, base and head: 450 bodies. 62 moved (M1).
- **Edgeless face**, base and head: 1 (M2).
- **Gathered-cone dump**, base and head: 70,938 readings, identical.
- **Mutants**: 18 planted, 3 red, 15 surviving, each over
  `cargo nextest run -p topo --profile ci` (finding 4), plus the
  unmutated control.
- **Unit probes on the head**: the ruling's counterexample; `Dir::mid`
  near and at half a turn; a horn in a link of points; the two Zero
  rules.
- **Gates**: `GATE_BASE=2417cd6b9a scripts/run-gates.sh`, exit 0.
- **The run record** of 47544982429, `test (kernel)`.
- **Slow source walks** on the clean head: 105 run, 4 red; the 4 and the
  two window-oracle rows re-run on the base (6 tests). The first 256 of
  the 860 slow tests of topo and geom-brep before I narrowed.
- **Demo clippy**, `demos/tour` and `demos/wild`: clean.
- **Pinned-seed fuzzers**, base and head: `link::cone_fuzz`,
  `link::cone_oracle` and `census::link_fuzz` (17 tests) under
  `CAD_FUZZ_SEED` 0x1, 0x2, 0x3: all green on both, and their 39 count
  lines per seed (decided, in band, by class and by ε) identical.

Not executed: any body at `Interval` (the body fixtures are f64; the
link-level rows run both scalars in the suite); my bodies at ε 1e-6 and
1e-12; cone apices, nested nappes, tangent cylinders and tori at body
level (no topo fixture builds them and I did not build sweep); a
per-reading dump of the Boolean's line cones and consumers' paths (their
fuzzers' counts only); the lane's instrument and its suite-wide counts; the python suite, tools
and step fixtures.

Read only: `crates/topo/src/link/picture.rs` and `second_order.rs` end
to end; the whole diff of `link.rs` from `2417cd6b9a`; `census.rs`'s and
`cover.rs`'s hunks with their surroundings; `apex_rows`' and
`tangent_rows`' diffs (not `lens_rows`' or `second_order_rows`'); the unit's
row, the second unit's row, the censusread row, the note; the README's
"Float rounding"; the approved sentence on
`origin/oneround/ev-definite-sign`; the log entries named in the
dispatch (11:33Z, 11:52Z, 12:01Z, 12:44Z, 13:47Z, 13:51Z) and nothing
later of this lane's.

Isolation: I fetched `origin/main` and `origin/oneround/ev-definite-sign`
only, read no review branch, report or PR comment, and saw nothing of
another review. The log's lines 1608–1628 on main were printed as
one-line headings while I located the entries; they are check-ins and
name no review of this PR.
