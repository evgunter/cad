# PR 9031 — delta read 6 (fix pass 5, then the merge of main)

Range `d8d40f9a7d..1eb62173c2` (`23ac579ef3`, fix pass 5 `c5435b0854`,
the merge of main `b47ee115a3`), frozen head `1eb62173c2c44caba537fee6fb52461b6e243320`.
PR thread: 0 comments. Hosted checks still queued; nothing rests on them.

## Verdict: NOT-MERGEABLE-AS-IS

Delta 5's MAJOR is closed as a class: I found no way to a stored frame
that skips the keep. But the keep itself now panics on an input the
kernel hands itself (M1), turning five of topo's slow rows red. Two more
slow rows are the PR's own and unlisted (M2, M3). Claims 2, 4 and 5
stand; claim 1 except for M1; claim 3 on what I read.

## Findings

**M1 — MAJOR, DEMONSTRATED, sure. A mint that keeps the caller's axis
panics in the keep when that axis is more than 9u off unit length.**
`squared_about`, `aimed` and `from_aim_and_reference` store through
`kept(…, Repair::SquareAboutHeldW)` (`rigid_motion.rs:1738`, `:2250`,
`:2481`). That repair squares `u` and `v` and leaves `w` as held
(`:585`), so a `w` with `|w·w − 1| > 9u` can never pass, and fix pass
5's assertion fires: "a repaired frame falls past the keep" (`:598`).
It is live in release too (that profile keeps debug assertions).
- In the tree: `topo::ring_path::parallel` (`ring_path.rs:605`, shipped
  code under `ChordJoiner::rehome_rings`) calls `squared_about_stated`
  with `UnitVec3::held(axis·±1)`. In `chord_join::torus_ring_rows` the
  axis is `(−0.24380333316658553, −0.8608680642511124,
  −0.4466162902194755)`, whose `w·w − 1` is `11.47u` exactly. All five
  slow rows of that module panic there. On main two of them pass
  (`a_ring_on_the_runs_planes_off_its_arcs_stays`,
  `a_ring_on_a_torus_face_is_re_homed_by_a_path`); three are main's own
  K-record reds, which the head no longer reaches.
- Through public doors alone (`zz_d6c.rs.txt`): with `w = m.turn(d)`,
  a held frame's image of a unit direction, 14 of 200,000 axes make
  each of the three mints panic. `renormalized` never does.

The doc's "measured, not argued" (`:203`) was measured on axes the
probes normalized themselves, as mine under claim 1 were. Without the
assertion the same input stores a frame past the invariant (read only).

**M2 — MINOR, DEMONSTRATED, sure. geom-core's recourse roster is red on
the head, green on main, unlisted.**
`recourse_roster::every_decided_name_is_read_and_every_site_is_listed`
finds `turned_onto: self.w()` unlisted: `tests/recourse_roster.rs:153`
names main's field, and the mint now reads the accessor (`:2761`).

**M3 — MINOR, DEMONSTRATED, sure. A geom-brep census row is red on the
head, green on main, unlisted.**
`within_band::rows::the_closed_forms_answer_where_the_enclosure_alone_refuses`
(`rows.rs:437`): at 3 km, radius 450, at `Interval`, `plane × circle`
leaves "kept by a closed form". The enclosure alone stalls on main
(`[0, 1.33e-12]`) and answers on the head (`[0, 7.67e-13]`); the reader
is `Within` on both. A move toward answering; the census is stale.

**NITs, demonstrated, sure.** N1: `relabelled`'s determinant assertion
(`:651`) has no row; deleted, all 69 `rigid_motion` rows pass. N2: the
test door repairs a mirror silently (`identity().fixture_at(|x| -x)` is
the half turn about `y`; disclosed), and at `Interval` stores the
negated box as given.

## The claims

1. **Every door stores through the keep — holds, but see M1.** The
   axes are `held::Axes`, private to `:502–721`; every arithmetic mint
   calls `kept`. No serde derive; no shipped crate enables
   `test-support` (`cargo tree`); the gates pass. Executed, release:
   delta 5's tables read within bound (22 paths at 4M draws each, not
   40M: worst Gram 9.000u, none past, none moved; `point_at` by width
   1 to 1e-8: Gram 9.0u, polar 4.5u). `check_rigid` admits 0 of 20,000
   reflections; `reflected_by` on a proper map poisons every time, at
   `Interval` too. 600k `Dual<f64>` frames hold the `f64` bits.
   Planted, `from_aim` or `renormalized` storing as given turns its new
   row red. `Sym` and the bindings: read only.
2. **The keep moves nothing within it — holds** at 4M per path.
3. **The merge — holds on what I read.** `walk_by` between scalars of
   one kind reads only the value channel in `kept`, so a derivative is
   carried whatever it is; at `Interval` it stores as given, right for
   an enclosure. No public door builds a mirror. Main's readers of the
   deleted twin chart each take the stored chart (read, not run).
4. **No re-pin hides a regression — holds.** `swept_elbow`: the head
   computes the pinned `1.5913196686293915E-5`, main `1.5543…E-5`
   against its stale pin; the four other bodies read the same on both.
   `CONTACT_TOUCH` is main's name (`contact.rs:70`; not run at 1e-12).
   `SITES` 55 is main's 56 less `frame`. `run-gates.sh` against
   `b47ee115a3` exits 0.
5. **No `f64` bound held, combined or decided; `running` gains no door
   — holds** (added lines grepped; `running` equals main's).

## Slow set (geom-core, geom-brep, topo) on the head

1,126 rows, `--profile ci --ignore-default-filter`, default ε: 1,103
pass, 20 fail, 3 unfinished (the fin crown's poked sweep, past the
nightly's cap on main too, and two `tongue_rows::…::a_far_corner…`, cut
off past 39 min). Each red was then run on `b47ee115a3`:
- **The PR's (7):** the five `torus_ring_rows` (M1), M2, M3.
- **Main's, same message on both (13; the body lists three):**
  geom-core's endpoint census; geom-brep's `recourse_roster`; topo's
  `cone_fuzz::the_consumers_paths…` (same seed), `offer_rows::every_withdrawn_tolerance…`,
  `square_search` (seeded, not re-run), two `a_keel_on_the_floor…`,
  `a_thin_faces_middle…`, `coincident_line_wedges::asymmetric_keels…`,
  two `review_cleave_nurbs_lane`, a `shell_role_reader`, `recourse_roster`.

## Style

Exercised: Q1, Q3 (five mutants), Q4 (stale citations of `map_scalar`,
the twin chart, `EnvelopeTerm::Frame`: none in `crates/`), Q5–Q7; not Q8.
- **The roster question.** The private type does the job the sentence
  did not: the compiler is the roster. `sure`. What it cannot hold is
  what a door is handed, which is M1.
- **Q6, `:203–207`.** A claim resting on a measurement, guarded by an
  assertion that turned out reachable. `sure`.
- **Q3.** The walk row (`:6512`) cannot go red for a walk that skips
  the keep (sources all held; the planted mutant passes). `sure`.
- **Q7.** `kept` repairs silently and panics where it cannot. I would
  have chosen neither end. `unsure`.

Executed: the probes (`zz_d6_probe.rs.txt`, `zz_d6b.rs.txt`,
`zz_d6c.rs.txt` beside this file), five mutants, the gates, the sidecar
row and every red above on head and main, each tree in its own build
directory. Not run: the `ci` fast set, any row at 1e-12 or 1e-6, clippy.
