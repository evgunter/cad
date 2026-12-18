# Second delta read of PR 8333 — the second fix pass

Frozen head `63c0e8dffd9b4b653ac259bdff9868faaaaa74bf`, fetched by sha
and read detached, as it is and not merged with main (one worktree with
my probes and mutants, one clean). Earlier reports beside this file:
`report.md` (`09db691351`), `delta-report.md` (`4f8e88c5a0`). Base for
every base-against-head comparison: `2417cd6b9a`. The unit against main:
`git diff 991ad00ba9 63c0e8dffd`.

## VERDICT: APPROVE-WITH-FIXES

No MAJOR. Both MAJORs of the delta reads are fixed on the head, by code
I read and bodies I ran. The class the head refuses where the base
decided is, on my sets, exactly the fifteen bodies of my last report and
nothing else; the ball that had no bound is closed. What is left is
small: one stale row text, two things the pass left as they were and
says so, and a few style items. None needs another read.

---

## 1. The second fix list, item by item

| item | on `63c0e8dffd` | how checked |
|---|---|---|
| **MAJOR A** a direction's second parity reach (the other reviewer's) | **Fixed.** `REACHES = [Near, Out]` for `Dir`; `Out` reads the reference or far end at `q.arm().max(ray)`, the point picture's `(q − p).norm().max(ray)` term for term. Both readers walk the reaches in order and take the first that answers (`Cone::winds`' `find_map`, the references' `climb(Answering::First, …)`), so `Out` is tried only where `Near` read nothing: it adds readings and takes none away. With `Out` made to read as `Near`, the thorn row and the extents row go red. | read; mutant RO |
| **MAJOR B** the refused class (mine) | **Fixed where it had no bound; stated where it has one.** B.1: a face with no boundary edge reads its carrier's farthest point; my ball sweep moves 0 of 150 (36 on the last head), at every gap. B.2: the class left is the body's "rim gone" class; section 3. | executed |
| the reflex-corner class | **Counted, not closed, and filed.** The turned rays are still at the lesser bound (`Dir::corner_turned`); the lane's dart fixture reaches no body the base rests, so it shows nothing either way. Its own row now (`a-reflex-corners-turned-rays-read-at-the-lesser-bound`). I did not build a fixture of my own. | read |
| **MINOR 1** a negative weight in `far_side` (mine) | **Fixed.** `Spread::weighted` swaps the bounds for a negative weight (`most = least·w`, `least = most·w`, the right way round since `w < 0`), refuses a weight of no single sign, and `Spread::far_side` returns `None` unless the least sum, the greatest sum and `|v|` are each positive; the only `Lever` it builds divides a positive by a positive. Every caller takes the `None` as a refusal or a kept note. I found no path left that builds a non-positive `Lever` from a drawn direction. | read; the lane's D-R3 row is in the suite |
| **MINOR 2** "both bounds" pinned for a side only (mine) | **Fixed.** Section 2: every mutant of mine in this family is red or soundly argued equivalent. | executed |
| **MINOR 3** `parts`, the arm not lowered (mine) | **Not a row that can go red; filed with an argument that is partial and says so.** The argument (the parting at the ray's arm is the side `first_order` already read Zero there) covers the pair it names. It does not cover a sheet read against the ray's own sector's normal, and the row admits two short bounds on a long ray. The mutant still passes the suite. I accept it as filed (`parts-with-the-arm-not-lowered-has-no-body-that-tells-it-apart`): the two fixtures tried are stated, and `apart` joins its two orders with `or3`, which is a likely reason nothing shows. | read; mutant J |
| **MINOR 4** the panic in `Dir::drawn` (mine) | **Fixed.** `Dir` is its sum and its spread; no array, no cap, no `assert!`. `drawn`, `cut`, `between`, `mid`, `meet_to_clear` and `references` return `Option`, and each caller refuses or keeps its note. No panic on a geometric path in `dir.rs`, `picture.rs` or the readers' new arms. | read |
| **MINOR 5** `exact` passed beside the closure | **Fixed in part.** `settle_at_sides` takes the spreads and derives exactness from them. The list is still written by the caller apart from the closure that reads the sides (finding E2). | read; mutant G3 |
| **MINOR 6** open points as rows (mine) | Fixed: three rows. | read |
| **MINOR 8** one-reader doors counted (mine) | Fixed: the doors row holds `.meet_to_clear(` to `(1, 1)` and `.metres_of()` to `(0, 1)`. | read |
| style: mints named, `spread`/`sum_norm` folded, `cut`'s clamp | Fixed. `Picture::side` still takes the sector, `ball_of` / `near` are filed: both disclosed. | read |

---

## 2. Mutants re-planted on `63c0e8dffd`

Each an env-switched one-site change over
`cargo nextest run -p topo --profile ci` (5,037 tests, green with none
selected).

| | mutant | result |
|---|---|---|
| G3 | a turn or lead read from below alone (`against` hands no spread) | **red**: `dir_fuzz::a_decision_at_both_bounds_holds_at_every_length_between` |
| N1 | a probe's weights from the reaches from above | **red**: the same |
| N8 | a direction's offset from above | **red**: `probe_rows::a_directions_readers_take_the_extents_the_base_drew_at` |
| N5 | `carried` the identity | **red**: the same |
| N6 | the bisector reference a second centroid | **red**: the same |
| C3 | a cut at the lesser reach of its wedge's rays and the cutting ray (the withdrawn rule) | **red**: the same |
| RO | the second parity reach reads as the first | **red**: the same, and `a_corner_in_a_thorn_with_edges_3e5_apart_rests_as_the_base_read_it` |
| N10 | a nappe's centre its axis at `l` | **red**: `rest::apex::a_nappes_centre_is_its_rulings_circle_centre` |
| B1 | an edgeless face reads its lone vertices | **red**: `a_box_edge_off_a_whole_ball_rests_wherever_its_lone_vertex_stands`, `a_whole_balls_tangent_plane_is_read_at_both_bounds_of_its_reach` |
| CT | a reflex corner's turned rays at its first bound alone | **red**: `arm_rows::a_turn_is_read_at_the_lesser_arm_and_a_corners_turned_rays_at_its_lesser_bound` |
| CL | a clearance read from below alone | survives; **equivalent, accepted** |
| D3 | a chord's first end from below at both sides | survives; **equivalent, accepted** |
| J | `parts`: the arm not lowered | survives; filed (MINOR 3) |
| K | `kind` at its first end's arm | survives; filed (last pass) |

14 planted: 10 red, 4 surviving (2 equivalent, 2 filed). Of the ten
survivors of my last report, seven are red here, one is equivalent as
argued then (the charge), and `parts` and `kind` are filed.

On CL and D3 I checked the lane's argument and it holds: the distance
from the cone's point to the segment joining two far points does not
fall as either far point moves out along its ray (it rises until the
foot leaves the segment and is constant after), `clears` passes only a
decided Positive, and a Positive from below is then a Positive from
above; a Zero or an in-band reading from below fails under either.

---

## 3. The batteries, `2417cd6b9a` against `63c0e8dffd`, both directions

f64, witness band, the same bodies and seeds as the last two reports.

| sweep | bodies | toward a refusal | between refusals | toward a decision | decided ↔ decided |
|---|---|---|---|---|---|
| battery | 6,840 | 0 | 4 `Unreadable → InBand`, 4 `InBand → Unreadable` | 3 `InBand → Rest` | 0 |
| tilts | 15,552 | 15 `Rest → InBand` | 16 `InBand → Unreadable`, 6 `InBand → Unanalysed` | 37 `InBand → Rest` | 0 |
| short edge | 450 | 0 | 0 | 2 `InBand → Rest` | 0 |
| a ball near its lone vertex (D-R1's family, gaps 1, 1e-2, 1e-4) | 150 | **0** (36 on `4f8e88c5a0`) | 0 | 0 | 0 |
| gathered cones (the point picture) | 70,938 readings | identical | | | |

The fifteen are the same fifteen bodies as on `4f8e88c5a0`, line for
line: fourteen arc or wall seats of a post, each the one tilt step at
the base's threshold, and the band-edge tie a kilometre off. Nothing
else the base decided refuses on any of my sets, and no decided answer
changes to another.

**Do the body's counts hold?** As far as mine can speak to them, yes.
The body does not re-take my tilt sweep and says so; my re-run gives the
same 14 + 1 it quotes. Its ball figure (0 of 600) agrees with my 0 of
150. I did not run its batteries (a), (b) or (d). Its mechanism for the
fourteen (the base's rim, 9% past the face, and not the reach from
below) rests on an experiment of the lane's that I did not repeat; what
I can say is that each of the fourteen sits one step of √2 in tilt from
the base's threshold, which a 9% move of the band's edge explains and a
looser bound from below would overshoot.

**Is a refused class geometry someone writes naturally?** No, for the
class that is left: it needs a tangent touch whose deciding reading
falls within 9% of the band's escalation edge, at lifts near 1e-8 m; a
body one step either side decides on both. The two classes that would
have been natural are gone (a short edge at a corner, last pass; a face
with no boundary edge, this pass). Two filed remainders could refuse
ordinary geometry if their shapes are ever built: a reflex corner with
one short edge, and a whole spindle sheet touched near an apex. I could
not show an operator building either today (a full revolve keeps a wrap
edge to the apex), and neither is measured.

---

## 4. Findings on this pass

### MINOR

**E1. The spindle row names a function that does not exist.**
`work/oneround/an-edgeless-spindle-sheets-reach-from-below-stops-at-its-lone-vertex.md`.
**sure.** It says `face_reach_below` reads "through
`geom_brep::carrier_reach_below` (`crates/geom-brep/src/extent.rs`)" and
asks for the fix "in `carrier_reach_below`". The code is
`cover::carrier_far_point` in `crates/topo/src/cover.rs`; nothing named
`carrier_reach_below` is in the tree (grep). The formulas it quotes are
what the code computes. The last commit moved the read and left the row.

**E2. `settle_at_sides`' list of spreads is still the caller's to get right.**
`crates/topo/src/link.rs` `metric::settle_at_sides`; its callers in
`link/dir.rs` and `link/picture.rs`. **likely.** The flag is now derived,
but from a slice written beside the closure, so a caller that reads a
second direction and lists one spread reads at one bound for the other.
The fuzzer now catches that for `against` (G3). For a new reader nothing
would but the fuzzer reaching it. A smaller hole than the one it
replaces.

### NOTE

**E3. B.1 is sound for the two kinds it claims.** A sphere's
`c + (c − p)·r/|c − p|` is on the sphere; a torus's point is on the tube
circle across the axis, which lies in the pivot's own meridian plane, at
the tube radius from that circle's centre along the line from the pivot:
on the torus. Each is a point of a face that is its whole carrier, so a
bound from below. A pivot at the centre or on the axis returns `None`
and falls to the lone vertices. Every other kind stays at the lone
vertex: the spindle sheet is filed (E1's row); an edgeless closed spline
is not named anywhere, and I do not know that one can exist. Rowed: the
sphere, by two rows that go red under B1. **No row holds the torus arm.**
**sure** on the geometry, **sure** that the torus has no row (grep).

**E4. The `closure` red on this head is main's.** Run 48916752906, job
"closure tests (outside the gate)": 8,701 run, one failed,
`pncad::all the_north_star_audit_has_a_row_for_every_tour_stop` ("the
tour builds 1 stop(s) the north-star audit has no row for: clevis").
`git diff 991ad00ba9 63c0e8dffd` touches `crates/topo`, `crates/geom-brep`,
one gate's reader list and `work/` only: no tour, no pncad, no audit
page. **sure** that it is not the unit's; I did not run it on main.

**E5. The merge of main.** Seven files deleted on main between
`bdc488b88d` and `991ad00ba9`; none is in the head's tree. The gates
pass on the clean head against `991ad00ba9` (exit 0; `lever-doors` 34
sites, none above the base's). Both rosters and the
doors row pass on the clean head (`geom-brep::all recourse_roster::every_decided_name_is_read`,
`topo::all recourse_roster::every_decided_name_has_its_door_and_every_site_is_read`,
`link::tests::the_link_decides_only_through_its_doors`). **sure.**

**E6. `Dir` holds its extent twice**, as `extent` and as `spread` with
`v`. They agree by construction at the two places a `Dir` is made
(`one`, `drawn`); the side and turn readings use the spread, `arm()` and
the `min` / `max` of extents use `extent`. Nothing checks them against
each other. **likely** harmless; noted because the pass's own claim is
"held as its sum and spread".

---

## 5. Style, on what this pass added

Questions exercised: **Q1** (the mints, the two extents), **Q2**,
**Q3** (by mutants), **Q4** (the row that cites a moved function),
**Q5** (`dir.rs`'s header and `Spread`'s doc against the code), **Q6**
(the filed rows), **Q7**, **Q8** (`link/dir.rs` end to end; `picture.rs`
by its diff; `Spread` end to end).

- **ES1.** E1 is Q4's shape exactly: a move in the last commit, a
  sentence elsewhere still citing the old place. Class: any row filed in
  this pass that names a symbol; I checked this one only. **sure.**
- **ES2. `Dir::on_face`, `ruling`, `carried_to` and the test-only `at`
  are one body, `Self::one(u, reach)`, under four names.** The names now
  say what each mint is, which was the ask; the type still lets any
  caller mint any unit at any extent through `carried_to`. **likely.**
- **ES3. `probe_rows::a_directions_readers_take_the_extents_the_base_drew_at`
  is one row holding five contracts** (offset, carry, cut, the second
  reference, the second reach): five of my mutants go red on it and
  nowhere else. A red there says one of five things. Taste. **unsure.**
- **ES4. `a_nappes_centre_is_its_rulings_circle_centre` is a `#[test]`
  at module level in `rest/apex.rs`**, production file, where every
  other row of the unit is in a row file. Taste. **unsure.**
- **ES5. E6**: one fact in two fields. **likely.**
- **ES6. The torus arm of `carrier_far_point` has no row** while its
  doc states its geometry at length. A justification standing where a
  test would. (Q2.) **sure.**
- **ES7. The PR body's class statement now says what it was counted on
  and what was not re-run.** That was the first round's lesson; it is
  done properly here. No finding. **sure.**

Rubric, on this pass: structure 4 (`Spread` makes the sign rule a type's
and removes the panic; one fact held twice); tests 4 (every both-bounds
mutant of mine is red or soundly equivalent; two filed survivors; the
torus arm unrowed); doc honesty 4 (the body says what it did not re-run;
one row cites a function that is not there).

---

## What I executed, and what I only read

Executed: the battery, tilt sweep, short-edge sweep, ball sweep and
gathered-cone dump on `63c0e8dffd`, against the base outputs kept from
the first review (same seeds, same bodies; 22,992 bodies and 70,938
cone readings); 14 mutants and the control, each over topo's
`ci` set; the gates on the clean head against `991ad00ba9`;
the two
rosters and the doors row on the clean head (3 of 3); the `closure` run's job log.

Not executed: any body at `Interval` or at ε 1e-6 and 1e-12; the lane's
batteries (a), (b), (d) and its rim experiment; a reflex corner or a
spindle sheet of my own; the full slow set; `closure` on main.

Read: `link/dir.rs` end to end; `geom_brep::Spread`, `LeverBounds::max`;
the pass's diffs of `picture.rs`, `link.rs`, `rest/apex.rs`, `cover.rs`;
`ArcReach::reference`; the second fix list; the PR body; the rows filed
in this pass.

Isolation: I fetched the head by sha, `origin/main`, and
`oneround/briefs` for the one file the dispatch named
(`briefs/link-departure-fix-2.md`); I opened nothing else on that
branch. The fix list quotes the other review's MAJOR A and its
`battery2.rs`, and the PR body cites "the reviewers'" rows; those are
the only traces of another review I saw. No other review branch,
scratchpad, CI artifact or PR comment was read. No row files are added
to this branch: it is cut from `09db691351`, and the rows I would write
(the ball, the extrapolated meet) are already in the suite on the head.
