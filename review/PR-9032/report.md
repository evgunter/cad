# Review of PR 9032 (`oneround/sphere-cusp`), full tier

Frozen head `130d7e84d1e0c7b72806c5d7cca2bcd77a7b2b0d`; base for every
comparison is its merge base with `origin/main`, `71ff35a37c`. The checkout
was at the frozen head on arrival. PR 9018 has merged, so the diff against
the merge base is this unit's own (14 files, +754 −252).

## VERDICT: NOT-MERGEABLE-AS-IS

No side changed at any door, nothing refused newly builds, and I found no
newly refusing class outside the two the body states. The lower-bound
reader holds. Two things stop it as it stands, both bounded to one fix
pass:

1. The headline claim, "no side is read where the band holds it", is
   false for a loop smaller than twice the band's escalation, where the
   reach gate hands the junction to the turn alone (MAJOR 1).
2. The decisions the unit adds are mostly unpinned: 5 of my 9 mutants of
   the new cusp reading survive every row, the turn premise deleted
   outright among them (MAJOR 2).

## Findings

### MAJOR

**M1. A lens the band holds is read where both arcs lie within the
escalation of each other's ends.** `crates/geom-brep/src/props/curved.rs`,
`require_cusps_free`, the `props_sphere_loop_cusp_reach` gate.
DEMONSTRATED. Confidence: sure of the readings; likely on the rank, since
every such loop is under 2·Kε across and base read them too.

Where the gate is not past the band the census number is not read, and the
turn at the arcs' reach decides alone. The body itself says that lever
over-reads a lens by up to 4×, and it does: on head, 27 of 78 lenses
narrower than Kε whose chord is 1.2 to 1.95·Kε are read by props and by
`locate`. The reading is not monotone in the width:

```
cargo run -p geom-brep --example rvprobe -- tiny     (band 1e-9, 1e-8; unit sphere)
chord 1.95·Kε, width 0.720·Kε   props Escalated(props_sphere_loop_cusp)   locate Banded, Banded
chord 1.95·Kε, width 0.326·Kε   props Encoded(Positive)                   locate Outside, Outside
chord 1.8·Kε,  width 0.276·Kε   props Encoded(Positive)                   locate Outside, Outside
```

The width is the dense largest distance of either arc from the other. A
narrower lens is read where a wider one on the same chord is refused. This
is no regression (base read all 84 of these), but it is the case the unit
exists to close, and `props_sphere_loop_cusp_reach` is new in this diff.
The gate's own row (`a_meridian_landing_beside_a_rim_vertex`) needs only
the case of one short arc beside a long one.

**M2. The premises the unit adds can be changed or deleted with no row
going red.** `require_cusps_free` and `span_gap_from_below`. DEMONSTRATED
(mutants surviving). Confidence: sure.

Fifteen mutants, each run over the same 744 rows of `geom-brep`, `topo` and
`step-import` (the filter is under "What I executed"). The rows are green
with no mutant active. Eight survive:

| mutant | red rows |
|---|---|
| the turn premise deleted (`props_sphere_loop_turn` never read) | **0** |
| the lesser of the two arcs' readings replaced by the first | **0** |
| the lesser replaced by the greater | **0** |
| the turn levered at the arriving arc's reach, not the lesser | **0** |
| the shared neighbourhood left in (`beside` not applied) | **0** |
| `AgainstArc::On` read as unread, not `Straddle` | **0** |
| a pole in band of an arc read as unread, not `Banded` | **0** |
| a pole in band of an arc handed to the walk | **0** |

The first four are decisions of this diff, and the turn premise is the
whole of newly refusing class 2. Two bodies tell them apart (run under each
mutant, `rvhead pin`; code in `probes/rvhead.rs`, `pin`):

- *A spur beside a long arc*: a 0.1 rad arc lying within 0.8·Kε of a 0.2 rad
  great arc from their shared vertex. Head refuses
  (`props_sphere_loop_cusp`, margin 7.8e-9). With the lesser replaced by the
  first, or by the greater, props answers `Encoded(Positive)` and `locate`
  `Outside, Outside`.
- *A near-tangent horn with the long arc arriving*: arcs of 0.3 rad and
  0.03 rad on circles of different curvature, turned 0.5·Kε/0.03 apart at
  their vertex. Head refuses (`props_sphere_loop_turn`, margin 5.0e-9).
  With the turn at the arriving arc's reach, or with no turn premise, props
  answers `Encoded(Negative)` and `locate` `Interior, Interior`.

The fifth is C2's and Style 4's (it changes no decision); the last three
are N-2's. The seven killed mutants: no
census number (6 rows, the implementer's A reproduced); the per-sample
distance read from above as the distance to the nearer end (6); the reach
gate removed (1, `a_meridian_landing_beside_a_rim_vertex`); a Zero cusp
ending as `Banded` (7); an in-band cusp handed to the walk (3); a Zero cusp
handed to the walk (3); the pole fold broken on a span past a turn (5, see
m4).

### MINOR

**m1. An in-band premise of `sphere_loop_uncusped` still reaches the walk,
which reads a side past a held cusp.** `curved.rs`, `sphere_pole_left`, its
`let Ok(lp) = sphere_loop_uncusped(..) else { return NoClosedForm }`.
DEMONSTRATED. Confidence: sure. The body says the walk is reached only by
"a loop that is not one of circle arcs on the sphere"; an escalation of any
other premise takes the same arm. 29 of my horns whose closing edge is 0.3
or 0.9·Kε long (`props_sphere_arc_span_forward` in band) read
`Outside, Outside` on head with a tangent vertex and a census number of
0.3·Kε. A loop that closes only within the band reaches the walk too but
reads `Straddle` (192 bodies, family `c4`). The bodies are census-invalid,
and base does the same.

**m2. The Zero cusp's ending names levers that do not read the body.**
`chart_singularity.rs`, `Undecided::end` for `SideUnread::Cusp`, and
`LOOP_SIDE`. DEMONSTRATED (`rvhead c8`). Confidence: sure. For two arcs
tangent at a vertex 0.3 rad long (a horn) and for two tangent whole
circles, `locate` ends with "move the face's boundary clear of that point,
or widen the face where its boundary passes it; no tolerance a run admits
decides this distance". The point is the pole, which is nowhere near the
junction, and the face is already millions of Kε wide. Nothing named reads it.
`SideUnread::Cusp`'s doc says "a tolerance below the margin reads it",
which is false here (the margin is 1.5e-16, the tangents' rounding), and
`Unread::refusal` ranks it `Refusal::InBand`, "a tighter tolerance may
decide it". For a lens the words are true: at width 0.5·Kε the ending
names 4.999e-10 m, and at 0.03·Kε, 3e-11 m.

**m3. A Zero turn is reported under the gap's name.** `curved.rs`,
`sphere_loop`, `CuspRefused::Zero(_) => SphereLoop { what:
"props_sphere_loop_cusp" }`. DEMONSTRATED. Confidence: sure. Every tangent
horn and crescent in my run refuses in props as `props_sphere_loop_cusp`,
though its census number is thousands of Kε and the Zero is
`props_sphere_loop_turn`'s. The step-import and topo sentence ("two of the
loop's edges leave a vertex along one direction") is in turn used for a
Zero gap, a pair that is one curve.

**m4. `an_admitted_span_folds_every_pole` no longer reaches the fold.**
`crates/geom-brep/tests/mesh12_saturated_span.rs`. DEMONSTRATED.
Confidence: sure. With `span_membership` answering "outside" on every span
of a turn or more, five rows go red and this one stays green, as does
`the_span_decide_holds_at_the_interval_scalar`. The flux lane now refuses
at the junctions before any pole is folded, so the row asserts only that
refusal. `curved.rs`'s doc at `sphere_meridian_pole_margins` still cites
this row as the fold's.

**m5. Class 2 is wider than the body's count says.** PR body, "What newly
refuses". Confidence: sure of the count, likely on what it means. The body
gives 1 body in 1,500, "needle tips only". Every exactly tangent junction
of any size is in the class at `locate`: 644 of 1,740 pole readings over my
horns and crescents were read on base and refuse on head. Props refused
all of them on base already, and import is unchanged, so no body that
imported before fails now. Tangent trims are drawn on purpose, not by
accident. The filed row's "Owed" covers them; its count does not.

**m6. Rows re-stated so that they pin less.** Confidence: likely.
`small_arc_stars_read_their_poles_in_closed_form` drops `banded` from its
allowance with no ceiling in its place, so a cusp premise that refuses half
the stars the band does not hold still passes. `thin_lens_far_from_poles`
accepts either outcome between 0.9 and 1.1·Kε. Both still go red when an
in-band cusp is walked.

### NOTE

**N-1. Three slow-set rows are red on the merge base and on head alike.**
`topo::all` `a_keel_on_the_floor_subtracts_as_a_slit::{every_door_s_slit_reads_crossing_its_floor,
the_slit_reads_crossing_its_floor_at_interval}` and
`coincident_line_wedges::asymmetric_keels_subtract_as_a_valid_slit`, each
`Refused(Budget { stop: Pairs { max_cell_pairs: 65536 } })`. Main's, not
this PR's; I found no `work/green/` row naming them. Confidence: sure they
are not the PR's; unsure whether a row holds them under another name.

**N-2. The pole arms of `sphere_pole_left` look unreachable from its one
caller.** `On → Straddle` and the escalation `→ Banded` need a pole within
the band of an arc's circle with its foot in the span, which `locate` has
already answered as a boundary reading. No `Banded(props_sphere_pole_circle)`
appears in 34,902 `locate` readings, and the three mutants of these arms
survive. The body's table row "in-band pole over an arc → `Banded`"
describes a return I could not produce. Confidence: likely.

**N-3. Import's refusal changes kind on 188 of 306 wedges.** Every wedge
narrower than the band now ends as `SingularitySideUndecided`, before the
reading that refused it on base (`step_planes_cross` for two planes that
are one). No wedge changed between imported and refused. Confidence: sure.

**N-4. The reading under-states a whole circle by up to 23%.** Seventeen
samples of a whole turn miss its farthest point. Every such case in the
fuzz stood millions of Kε clear, and none past the band was read in it.
Confidence: sure.

**N-5. The PR body describes a tree that is not this head.** It keeps
`props_sphere_pole_arc_leads` in its sweep, though the symbol is gone (and
the body says so further down); it lists edits to `bare-rounding-sites.tsv`,
`atan2-sites.tsv` and `cover-kind-match.readers`, none of which is a file
at this head or in the diff; it opens "stacked on #9018". Confidence: sure.

## Per claim

- **C1, a lower bound: stands (executed).** 104,000 directed readings
  against a 4,001-sample truth of the same definition: 0 above it, on
  spheres 0.25 mm to 1 km at up to 1 km out, three bands, arcs through the
  other circle's axis included. The per-sample distance is exact to an arc
  in every case I could pose; near the axis a foot of noise moves the
  distance by less than the offset.
- **C2, the shared neighbourhood: half falsified.** Leaving the samples out
  hides nothing past the band (stands, by the argument and by the surviving
  mutant: it changes no decision, only Zero against in band). The turn
  alone is not enough where the gate is not past the band: M1.
- **C3, the turn's lever: falsified as "from below".** It over-states the
  side's margin by up to 4× (a lens 0.276·Kε wide reads a turn of
  1.08·Kε). Where the two disagree the census number is right both ways: a
  lens with the turn decided and the number in band is its mirror image's
  twin, and a horn with the number decided and the turn in band has a
  definite side (base read it, and case 58 reads one band tighter).
- **C4, no side where the band holds it: falsified** on two paths, M1 and
  m1. On the paths the body tests it stands: 0 of the 902 lenses and
  wedges narrower than Kε read a side at any door. `Clear → unread` is right for the caller
  (the image's sweep stays clear of a whole turn while the pole is past
  the band from the arc); `On` and the escalation are N-2.
- **C5, the classes: stands (executed), with m5.** 8,449 bodies at props
  and `locate`, 306 at import. Every decided → refused has a dense census
  number at or under Kε (one at 1.001), or a turn at or under it.
  Neither class is likely by accident; class 2 is drawn on purpose. The
  recourse followed on case 58 reads it at (1e-10, 1e-9); for a lens it is
  true; for an exactly tangent junction there is none (m2).
- **C6, no side changed: stands (executed).** 0 over all of the above.
- **C7, the plane test's removal: stands (read only).** No reader of a
  pole's height over an arc's plane is left in `geom-brep`.
- **C8, the endings: falsified in part.** m2, m3.
- **C9, rows and mutants: falsified.** M2, m4, m6.
- **C10, the rows filed: stands (executed for NEARPOINT, read for TOPO).**
  Case 58 rebuilt from the row's table gives the row's 3.18·Kε, reads on
  base, refuses on `props_sphere_loop_turn` on head and reads one decade
  tighter. The importgate row repeats the claim m1 falsifies.
- **S1: stands.** The diff adds no rounding bound and touches no
  `geom_core::running` door. Two test-side `4·EPSILON` slacks stay in
  `curved.rs`, as the body says.
- **S2: stands (executed).** No unstated class; 0 refused → decided.
- **S3: falsified.** M2.
- **S4:** the body's pattern 2 misses `props_sphere_pole_off_axis`
  (`curved.rs:5203`, `enclosure_sign` on a norm, PR 9018's). It is an exact
  sign, not a charge. My second sweep (every `enclosure_sign`, `EPSILON`,
  `rounding_charge`, `running::` in the three files) found nothing else.
- **S5:** runs 50352495919 (CI), 50352495561 (closure) and 50352489344
  (merge ref) are green at every step that ran. Skipped by the change
  filter: demos, python suite, `interval`, tools, step export fixtures. The
  two "closure is red" comments on the PR are from 12 December heads.

## Spec deviations

- The lever is the census number beside a turn, not the brief's "shorter
  arc's reach" alone: reported in the body ("Why this lever").
- Class 2 refuses where the row asked for no new class: reported and filed.
- A pole in band of an arc's circle and clear of the arc is unread, where
  the unit's row says "in band refuses": reported (as `Clear`).
- An in-band premise of the uncusped loop goes to the walk: the code's doc
  says "refused or in band"; the body's sentence denies it. SILENT in the
  body.

## Style

Questions exercised: Q1 (prose and constants sweeps over the three source
files, and a search for other point-to-span readers), Q2, Q3 (by mutant),
Q4 (grep for each deleted name), Q5, Q6, Q7, Q8 in part (I read
`curved.rs` 4140 to 5530, the new part of `extent.rs` and every changed
region of `chart_singularity.rs` end to end, not the 8,309 lines of
`curved.rs`).

1. `extent.rs:1738` `span_gap_from_below` works a point's distance to an
   arc from `nearest`, `at_or_above` and a parameter comparison.
   `geom/src/curves/on_carrier.rs:1001` `Curve3::distance_within` is that
   distance already, posed with no azimuth and no turn named, and its doc
   says why. Two spellings of one reading. sure.
2. `curved.rs:4655` the `passes` closure maps a `Decided` to pass, Zero or
   refused by hand; `recourse.rs:511` `Refused::of` is that mapping. likely.
3. Props and the census now each read the number for two arcs sharing a
   vertex, by different instruments. Disclosed and filed (TOPO row), so
   scheduled; it is still a second reading minted by a unit that closes
   one. sure.
4. `extent.rs:1769` the `beside` exclusion changes no decision while the
   gate stands (its mutant survives 744 rows). The doc spends a paragraph
   on why leaving samples out is safe and none on what it is for. sure.
5. `curved.rs:4684` `decide(..) == Ok(Sign::Positive)` drops an escalation
   of `props_sphere_loop_cusp_reach` on the floor: a band decision in band
   read as "no". likely.
6. `curved.rs:5462` and `:5470` two `Err(_) => PoleLeft::NoClosedForm`
   arms send any refusal not yet thought of to the walk. likely.
7. `chart_singularity.rs:115` `LOOP_SIDE`'s doc lists `Straddle` and
   `Banded` as its refusals; `Cusp` ends through it too. sure.
8. `chart_singularity.rs:330` `SideUnread::Straddle` still says "an arc's
   circulation within its rounding"; the rounding reading went with
   `plane_side`. likely.
9. `docs/predicate-dimension-audit.md:517` still describes
   `require_cusp_free`'s chord at the sphere's radius, and has no row for
   `props_sphere_loop_turn` or `props_sphere_loop_cusp_reach`.
   `work/oneround/rounded-readings-read-by-hand-off-their-fields.md:31`
   cites the deleted `chart_singularity_pole_plane`. sure. Other docs that
   list predicates by name are where I would look next.
10. `curved.rs:4427` `SphereArc` gains a clone of the carrier and its span
    beside the centre, axis, radius and extent already taken from them.
    unsure.
11. `extent.rs:1706` `GAP_PIECES = 16` has no word on why 16, and a whole
    turn read in 16 pieces is 23% short (N-4). unsure.
12. `lib.rs` exports `SpanGap` and `span_gap_from_below` for one caller in
    the same crate; the TOPO row is the reason, and it is not at the
    export. unsure.
13. The body's "1 in 1,500" and "532 in the census's band" are
    measurements with no guard and no reason at the claim site. likely.
14. `curved.rs:4564` the `cover-reader:` comment is one 300-character line
    arguing a gate's classification. unsure.
15. `mesh12_parse_vs_certification.rs:125` and
    `mesh12_saturated_span.rs:119` each spell "this refusal counts as an
    admit" by matching the predicate's name as a string, in two crates.
    likely.

## Rubric

- **Idiom and structure: 3.** The split of `sphere_loop` is clean and
  `Cusp` leaving is a real simplification; the reader re-derives a
  distance the carrier already has, and the gate is an untyped `==`.
- **Test quality: 2.** The symmetric-lens row is sharp and kills the two
  levers it was written against, but the turn premise, both "lesser of"
  choices and the exclusion have no row, and two moved rows lost their
  subject.
- **Doc and comment honesty: 3.** The code docs mostly say what the code
  does; the body's headline is false in a regime it does not mention, its
  class-2 count is narrow, and it describes files and a symbol that are
  not at this head.

## What I executed, and what I only read

Executed, base against head (own worktrees and target dirs, a `Compiling
geom-brep` line seen in each):

- `probes/rvprobe.rs` (an example of `geom-brep`), through
  `boundary_material_sign` and `locate` at both poles and both senses:
  1,612 lenses, 402 wedges, 435 horns and crescents, 6,000 star polygons
  (short edges and spikes among them), on 15 spheres and 3 bands, each
  with a dense oracle of its junctions; then 192 loops closing in band, 84
  tiny lenses, and case 58 at three bands. Compared by `probes/cmp.py`.
- `probes/rvimport.rs` (an example of `step-import`): 306 wedges of a ball
  between two planes through one chord, widths 1e-13 mm to 1 mm, through
  `import_step` and `validate_geometric`.
- `probes/rvhead.rs` (head only): C1's fuzz (80,000 + 24,000 directed
  readings), the endings' words (`c8`), the two bodies of M2 (`pin`).
- 15 mutants (`probes/mutants.diff`, switched by `RVMUT`), each over
  `cargo nextest run -p geom-brep -p topo -p step-import -E
  '(package(geom-brep) & test(/sphere|pole|lens|cusp|wedge|hairline|mesh12|_rim|rim_|star|chart_singularity/))
  | (package(topo) & test(/mesh12|sphere|pole|chart_singularity|singularity/))
  | (package(step-import) & test(/pole|sphere|singularity|lens|cusp/))'`,
  744 rows; and a wider baseline of 1,607 rows with no mutant, 1,604 green
  and the three of N-1 red, which I re-ran red on the merge base.
- The hosted runs, read job by job and step by step.

The rows I hand over ran as probe families, not as `#[test]`s: `tiny` (M1),
`pin` (M2), `horn` and `c8` (m1, m2, m3).

Read only: the `Interval` scalar through `span_gap_from_below` (no probe);
`scan` and `holds` (through `Sides`, by reading); `pole_against_arc`'s
arms; the TOPO row's account of the census's pass; C7.
