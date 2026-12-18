# Scoping: the definite-sign line, re-cut on 2026-12-18

Trees: `oneround/ev-definite-sign` @ `95afc48fca` (merge base with main
`e20392d1f4`, 2026-12-18 10:52) and `origin/main` @ `dfa7766e55`. Read and
grepped only: nothing built or run. READ = I read the function;
GREPPED = hit lists. Open PRs: 51 (`gh api …/pulls?state=open`), file lists per
PR from the REST files API; `oneround/*` branches: 215 refs, 130 not in
main, of which the live work (not review/probe copies) is listed in §1.3.

## 1. Facts that bear on every unit

1. **The base trails main by 14 merges** (first-parent `e20392d1f4..origin/main`),
   and they land on this line's files: PR 8333 (`topo::link` takes the
   departure record; `link/*`, `bound_side.rs`, `star/{departure,walk}.rs`,
   `boolean/{fate,sectors}.rs`), PR 9413 (no-carrier edge; `splitting/join.rs`,
   `merge_faces.rs`, `census.rs`, `validate.rs` and ~80 more), PR 9015
   (line foot), PR 9012 (spline drift), `geom-brep/src/extent.rs`. Main's
   `crates/geom-core/README.md` has not moved since the merge base. **Done
   since:** the orchestrator merged main into `oneround/ev-definite-sign` at
   `c7a0fd77a3` (holds `origin/main`); this branch merges it, and the sites
   §3 cites (`face_alignment`, `line_pairs`, `verdict::read`'s
   `Apart(Decided)`) read the same there. Cut units from that head or later.
2. **What PR 9004 left on the line** (READ: `geom_brep::claim`, PR 9004's body):
   the All door reads only the cover's own range (`Cover::stand_off_range`);
   the second bound (datum plus tilt times far distance) is the open row
   `a-tilt-over-an-extent-is-a-value-a-door-mints-from-two-carriers`, filed
   "with the face-pair door". The doors refuse every reach that is not a
   `Reach::Region` (`the-claim-doors-serve-only-a-reach-that-holds-a-cover`),
   and no production caller builds one with known points yet:
   `Reach::of_face_region` has no production caller, `of_span` one
   (step-import's `build::choose`). Each converting unit builds its own
   extent as a `Reach::Region`, with a `known-point:` reason at each call
   (`scripts/gates/known-point-fence.sh`).
3. **Live work on this line's ground** (three-dot against main):
   - PR 9565 `heldrecords/tangent-lump-shared-run` (Ev answered Q1 today):
     `boolean/carrier_pair.rs` (`PairExtent` gains `across`; `seated_extent`,
     `glue_extent`), `boolean/sectors.rs` (+535: `tangent_lump`,
     `at_departure`, `junction_bound_side`, `bound_code`, `departure_*`,
     `pair_search`), `vtxfac::read_vertex_on_face`, `contact_verify`.
   - PR 9514 `embedsmooth/contact-reader` (its question PR 9374, Q2 open):
     `geom_brep::edge_wedge` (+550: `read_stations`, the whole
     `impl WedgeWalk` incl. `after_positive`, `implicit_turn`),
     `dihedral::{must_carry_over_edge, MixedStations, SecondOrder}`, the
     `Intersection` certificates in `certify.rs`.
   - PR 9446 `oneround/loop-stops`: `certify.rs` (`NurbsLane`),
     `edge_nurbs.rs` (`chart_foot`, `crossings`), `dihedral_side.rs`,
     step-import `build.rs` (projector stops).
   - PR 9031 `oneround/frame-rotation`: `splitting/join::ruling_pairs`,
     `section_cert`, `pair_section/{cones,ruling}`, `intersect.rs`, step-import
     `build::{generators_through, singular_point}`.
   - `oneround/apex-gap` (row dispatched, no PR open; 2026-12-15):
     `intersect.rs`, `pair_section/plane_torus.rs`, `section_cert.rs`,
     `boolean/sectors.rs`, `chord_join.rs`, `replace_face.rs`.
   - PRs 9536–9538 `ciw/decided-*`: `k_stats::{decide_across,
     decide_across_reported}` and `ladder::{read_identity, decided, …}` take
     `N: Names`. `decide_across_ends` (on this base only) is not in them:
     whichever lands second spells it the same way.
   - PR 9245 `scalar/an-admitted-fit…`: `dihedral::classify_seam`.
   - Open but quiet since 12-13/14, each over 250 files: PRs 8457, 8537,
     9104 (`boxfinish/*`, `embed/*`); they touch `offset_axial`,
     `offset_derive`, `reduce`, `vtxfac`, `dihedral_side`. Whether they are
     live is the orchestrator's to check before U5's offset half.
   - Touched by nothing in flight: `splitting/{parallel_face,rules}.rs`,
     `splitting/join::line_pairs`, `boolean/carrier_pair/verdict.rs`,
     `geom_brep::{carrier_eq, plane_eq, claim}`, `topo::face_reach`.

## 2. The old units, on today's trees

| old | today | waits on now | verdict |
|---|---|---|---|
| **U1a** point stand-off per kind; ladder's "differs" with an upper bound | **Landed in substance** with PR 9004: `Cover::stand_off_range` (plane, sphere, cylinder, ring torus, cone; a one-point cover gives the point's), `Surface::distance_floor` (unsigned), `some_point_as`. Not landed: the ladder reporting its upper bound for every kind (today only `RingApart`), and the torus's four spellings (`a-points-distance-from-a-ring-torus-is-spelled-four-times`, P3, C). | nothing | **Dropped as a unit.** The ladder half folds into U1b, its only consumer; the torus chore rides with U1b (it touches `torus_pair_witnessed`). |
| **U1b** face-pair door | Exists as cut. Verdict-use (PR 8242) landed: `SameCarrier` holds sides and region; `PairVerdict::{One, Apart(Decided), TwoKinds}` (`verdict.rs`); planes' One already reads the gap's sup over the faces (`carrier_eq::pair_door_reading_over`). `Apart` is still the tilt rung at the ball's lever. | nothing unmerged. PR 9565 edits `PairExtent` (a field) and the two extent builders: coupled by text, not by logic. | **Dispatch now**, with the tilt door row and the carrier ladder's `Holds`/`Differs` (old U8's ladder half). §3.1. |
| **U2** the split | Exists as cut; nothing landed. `face_alignment` (Parallel at the cover's far distance, Oblique at the boundary reach from below), rule (a)'s osculation `Margin::sagitta`, `RulingGraze`, `WallReading::Clear`, and `join::line_pairs` (`Margin::levered(d.norm(), spread)`) all READ as on 12-04. All three units it waited on merged. | the plane-face and every-face-oblique half: nothing. The curved wall's contact: a question (§5 Q3). | **Split.** U2a (a face against the split plane: in-plane `AllZero`, `Clear` as `SomeNonzero`, `line_pairs`): dispatch now, §3.2. U2b (a curved wall's contact at a vertex, the osculation, the apex's `RulingGraze`): after U2a and designers. |
| **U3** wedge on a line hinge | Exists. Turn-lever step 1 landed (`geom_brep::reach::decide_at_reach`, `ReachBounds`). The line-hinge row says a line form of the claim "comes with" it; it does not need one (two plane faces: a vertex of one against the other's plane, the Some door as built). | **PR 9514** rewrites `edge_wedge`'s walk (incl. `after_positive`) and `must_carry_over_edge`, and decides an edge's contact class over the whole edge: the same consumers (check 4, `Intersection` certificates). PR 9374's Q2 is open. Also PR 7619's README text lands with it. | **Not now.** Stack on PR 9514. |
| **U4** corners | Exists, wider: PR 7942 and today's PR 8333 put the departure record in `star`, `fate`, `link`. Design not settled (the corners row: which reading a pinch, a cone corner and an overlap corner owe, over which extent; the divider's lever from below; the second order read apart from the first). Needs the line form the claim types left out. | designers (§5 Q4, Q5); PR 9565 in `boolean/sectors.rs`. | **Not now.** Designers first; U6 rides with it. |
| **U5** step-import `faces_run` + offset doors | Exists. `faces_run` feeds `read_section` → `topo::section_near`, a section's class (README Open item 2). The offset sites (`offset_axial::{cap_pair_corner, …meeting_line}`, `offset_derive` `offset_corner_graze`, `offset_together::solve_planar_corner`) decide a sine before dividing by it. | Open item 2 (step-import half); §5 Q2 (offset half); quiet PRs 8457/8537/9104 on the offset files. | **Split, neither now.** Step-import half joins the section unit (below); offset half after Q2. |
| **U6** spline lanes | Exists (`spline-lanes-lever-their-per-sample-reads-at-the-spans-diameter`, parked on the parent). Its row says it is specified with U4 and first says which claim a transversality is acted on as. | §5 Q2, U4's designers; PRs 9446 and 9514 in `certify.rs`, `edge_nurbs.rs`. | **Not now.** |
| **U8** `Holds`/`Differs` | Exists (`the-datum-level-verdicts-say-holds-and-differs`, P2). | carrier-ladder half: none, folds into U1b. Identity-ladder half (~60 `read_identity`/`climb` calls): PRs 9536–9538 rework `ladder::read_identity`'s signature. | **Split.** Ladder half in U1b; identity half after U1b and the ciw PRs. |

Not on the brief's list but on the line: **`decide_across` returning the All
types** (the parent row's item; old U0's call-site half, never done). Its 18
callers are section classifiers (`intersect`, `pair_section`, `locus`,
`geom::curves`) plus `boolean::join`'s arc clear, which has its own row.
They stand on README Open item 2, with the step-import half of U5 and the
apex-gap branch's `intersect.rs`. One unit once Open item 2 is answered.

## 3. Specs for the units dispatchable now

### 3.1 U1b — the face-pair door answers `One(AllZero)`, `Two(SomeNonzero)` or in band

**What is built.**
- **The tilt door** (`geom_brep::claim`), per the open row
  `a-tilt-over-an-extent-is-a-value-a-door-mints-from-two-carriers`: a
  `Tilt` minted only by a door that reads two carriers; the datum read by
  the door at the site the extent derives (a carrier's apex or centre, else
  `ExtentBall::foot_on` the middle of the window along the axis); the
  bound `|datum| + tilt · far` over the cover, with two bounds that do not
  meet refused loudly; a claim proved by it stands over a part only on the
  cover. The ladder's data (`plane_eq::plane_ladder`, `cylinder_datum`,
  `cone_data`, `sphere_data`) are what it reads; the ladder keeps
  `coincident_over_extent`'s sum bound as one more bound from above.
- **The extent** of both faces is a `Reach::Region` (each face's cover with
  its vertices and edge points, `Reach::of_face_region`, one
  `known-point:` reason per call). Build the one helper both live units
  need in `crates/topo/src/face_reach.rs`: `face_region(body, face, band)`.
  U2a builds the same; the second to land deletes its copy.
- **The door** (`boolean::carrier_pair::verdict::read`): `PairVerdict` becomes
  `One(SameCarrier)` with an `AllZero` of each face against the other's
  carrier in `SameCarrier`; `Two(SomeNonzero)` from the Some door at a
  known point of either face (the torus witness,
  `carrier_pair::torus_pair_witnessed`, folds in and keeps the point and
  its side, dropping `.abs()`); `TwoKinds`; and in band otherwise, refused.
  `PairVerdict::Apart` goes.
- **The carrier ladder's words**: `CarrierVerdict::{One, Apart, TwoKinds}`
  → `Holds`/`Differs(Decided)`/`TwoKinds`, every kind's `Differs` holding
  its upper bound (today `RingApart` only).
- **The readers**, each re-read for what it acts on: `glue.rs` (the two
  `carrier_pair_decided` arms), `contact_verify.rs` (`RestRow::TwoCarriers`),
  `census.rs` (the planar-pair loop, `one_carrier`, confirm, the
  `carrier_pair_relation` calls), `census/in_plane.rs`, `reduce.rs`
  (`parents_distinct_from`), `holdings.rs` (`on_carrier`),
  `merge_faces.rs`, `boolean/mod.rs` (the three rim doors),
  `one_record.rs`, `editor-core/src/coincide/replay.rs`.
- Measure the carrier clone the parent row asks about (claims at scale);
  share it (`Arc`) if it shows.

**What it must show.**
- Claim to falsify: **no `Two` without a known point past the band.** Per-pair
  tallies by outcome, merge base against head, at ε 1e-9, 1e-12 and 1e-6 on
  `topo`, `sweep`, `editor-core`, `step-import`, with the committed meter
  (`analysis/oneround/claim-types/`: `apply_meter.py`, `run.sh`,
  `tally.py`, `pertest.py`). Every pair that moves, counted and classed.
- Turns: `topo/tests/a_definite_sign_over_a_face_is_levered_past_its_displacement_arm.rs`
  `a_tool_within_the_band_of_a_strip_over_both_faces_reads_apart_at_the_door`
  (strip 100×1 and tool 80×0.6 turned 0.5ε per unit: `One`, and union and
  subtract answer, both orders).
- **May newly refuse** (report to Ev before landing, PR 7140): two plane
  faces whose tilt reads past the band at the ball's lever while no vertex
  or edge point stands past it. Smallest by reading: two unit cubes
  stacked, the upper turned by θ about the line through the shared face's
  centre, with θ·0.5 inside the band and θ·(ball lever) past it; the same
  for two coaxial-but-tilted cylinder faces of length 1. Outcome at each ε
  owed, base and head.
- Mutants, each red: the datum read at the ball's centre rather than the
  derived site; one face's points only; the tilt rung's definite sign
  restored as `Two`; `.abs()` kept on the torus witness (side lost); the
  tilt bound decided with its two ends swapped; a `Two` holding a point of
  neither face (fence).

**Not this unit.** Corners, sectors, the link; the identity ladder's
`Holds`/`Differs` (old U8's other half); section classes; `PairExtent`'s
`across` field from PR 9565 (merge it, don't reshape it).

**Cost H; dual review.** It adds the second claim door and the first
claims made in bulk, and moves the glue decision every boolean reads.

### 3.2 U2a — a face against the split plane: in-plane `AllZero`, a clear face a `SomeNonzero`

**What is built.**
- `topo::splitting::parallel_face`: `FaceReach` drops `below` (no lever from
  below). For a **plane face**, `face_alignment` reads the All door over the
  face's region against the split plane: `AllZero` is in-plane
  (`ParallelFace` holds it; its doc stops saying "over the whole face" of
  anything else). For **any face**, the oblique arm is the Some door at a
  known point of the face's region: `SomeNonzero`. Neither → in band,
  refused under `COPLANAR`. The face's region comes from
  `topo::face_reach::face_region` (§3.1).
- `splitting::rules::apply_rule_a`: `WallReading::Clear` holds the
  `SomeNonzero`. `apply_rule_b`'s use of `Clear` reads the side it holds,
  at its point; where rule (b) needs a side the claim does not give,
  it refuses rather than guessing (the parallel-face row's "rule (b)
  needs the every-point claim, or a some-point claim at the point whose
  side it uses").
- `splitting::join::line_pairs`: the face's line is read from the same
  claims (`AllZero` keeps the book's rule; `SomeNonzero` pairs along the
  line; neither escalates `split_join_face_line`). `crossing_reach` goes if
  nothing else reads it.
- The curved wall's `Parallel` arm (tangent plane at the vertex, the
  osculation, `bends_into_material`, `Graze::Wall`) and `apex_reading` are
  left as they are; a curved wall's value cannot reach
  `goes_with_its_material` by type (the parallel-face row's two types,
  the curved one a placeholder named for what it reads).

**What it must show.**
- Claim to falsify: **in-plane only where every point of the face is
  within the band of the plane, clear only where a known point is past
  it.** Per-decision tallies, base against head, at ε 1e-9, 1e-12 and 1e-6
  on `topo`, `sweep`, `step-import`, `editor-core`, with the committed meter.
- Turns: `a_strip_within_the_band_of_the_plane_over_its_whole_top_refuses_the_split`
  (slab 100×1 hinged on its long side, k = ±0.05 and ±0.5: answers, in
  plane).
- **May newly refuse** (report to Ev): a plane face within Kε of the split
  plane everywhere but not within ε, long along the hinge: the same slab at
  k = 5 reads Oblique at its reach today and is in band after. Also a small
  curved face whose tangent plane is oblique but none of whose vertices or
  edge points stands past the band. Outcomes at each ε owed.
- Mutants, each red: Oblique from the boundary reach restored; `AllZero`
  from the vertices alone on a plane face with an arc edge bulging off the
  plane (the range must hold the edge's cover); `line_pairs` Positive from
  the spread restored; rule (b) taking a side from a claim that holds none.
  Compile-fail: a curved wall's value handed to `goes_with_its_material`.

**Not this unit.** U2b (the curved wall's contact at a vertex: the
osculation's `Margin::sagitta`, which bounds the sagitta from below, rule
(a)'s `Graze::Wall`, `apex_reading`'s `RulingGraze` holding its reach, and
`sweep/tests/a_long_cylinder_grazed_about_its_seam_ends_on_the_joins_invariant.rs`'s
eight poses); `join::ruling_pairs` (PR 9031 edits it).

**Cost M; single review.** One consumer family, on settled types and the
built doors; no new door.

## 4. Order and parallelism

- **Now, at once:** U1b and U2a. Disjoint functions. Shared by text only:
  the topo face-region helper (one home named in both specs), the
  `topo/tests/a_definite_sign_…` file (each turns its own row), and
  `geom_brep::claim` (U1b adds the tilt door; U2a only calls the built
  doors). Cut both from `c7a0fd77a3` or later (§1.1).
- **Stacks:**
  - U2b on U2a, after designers (§5 Q3).
  - U3 on PR 9514 (and PR 9374's Q2), carrying PR 7619's README text.
  - U4 after designers (§5 Q4, Q5) and PR 9565; U6 with or after U4, after
    §5 Q2.
  - U5's offset half after §5 Q2, and after the orchestrator checks PRs
    8457/8537/9104 for life.
  - The section unit (`decide_across`'s callers, step-import's
    `faces_run`) after README Open item 2, and after `oneround/apex-gap`
    lands or is dropped.
  - U8's identity half after U1b and PRs 9536–9538.

## 5. Ratified text I cannot turn into an instruction, and questions

- **Q1 (README Open, item 1).** "What a dihedral along a curved edge holds
  each face against (the other face's tangent plane at a station, or its
  carrier), and the site and region of the joint turn at a pole." Gates
  U3's curved half, part of U4, U6.
- **Q2 (a pose before a division, against the claims).** "A quantity a
  formula would divide by that can vanish … is a pose decided first …, and
  the formula divides only on the pose's definite arm", beside "Where none
  of the claims a verdict acts on is proved, the reading is in band and is
  refused as one." Is a sine decided before a division (offset caps'
  meeting line, a spline sample's transversality, `line_pairs`' `d`) a
  number's band verdict, or a claim owed a known point? U2a takes the
  claim reading for `line_pairs` (a face against a plane is a stand-off);
  the offset doors and spline lanes cannot be specified without the answer.
- **Q3 (the split on a curved wall).** No page says which extent rule (a)
  reads a curved face over, or what a curved wall's tangency at a vertex
  claims (the parallel-face row: "which extent rule (a) uses on a curved
  face is the split's own page's to say"; the split has no such page).
  Gates U2b.
- **Q4 (two directions, curved).** "*Two directions.* A verdict on the turn
  between two directions out of one point … is levered at the lesser of the
  two extents' far distances from that point, each read from below and from
  above", beside "A point's own stand-off is what the datum reads at the
  line plus the tilt times a length only where the point is known to stand
  at that length from the line … (straight out of a corner …)". On a curved
  edge the far distance from below is no point's stand-off, and the
  sub-bullet does not say which claim its lever proves. Gates U4.
- **Q5 (README Open, item 2).** "What a section's class holds its reach
  against … and which points of it are known." Gates the section unit and
  U5's step-import half.
- **Not blocking:** PR 8315's sentence ("A lever read from one point is
  known from another only to within the distance between the two …") sits
  appended to PR 7948's rewritten lever paragraph; PR 9004 left "their final
  arrangement" to PR 7948.

## 6. Defects met off the question (not fixed)

- `work/oneround/a-directions-side-of-a-faces-plane-is-levered-no-further-than-the-face-runs.md:10`
  `blocked_on: [8333]`: PR 8333 merged today (`ed3388a7af`), so it waits on
  a fired trigger lint cannot see.
- `work/oneround/a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray.md:9`
  `blocked_on: [7942, …]`: PR 7942 merged 2026-12-05.
- `work/oneround/a-dihedral-along-a-line-edge-is-levered-from-the-edges-line.md:28`:
  "a stand-off that is a distance from a line … comes with the unit that
  needs one: this one". A line hinge between plane faces needs none (a
  vertex against the other face's plane); the corners unit does.
- Rows on `origin/main` whose branches are merged but still read
  `dispatched`/`review`: `a-line-against-a-quadric-is-read-from-its-foot-and-charges-no-shift`,
  `a-vanishing-sine-is-posed-at-the-band-before-any-division`,
  `rounding-pads-on-well-conditioned-formulas-are-deleted`,
  `spline-control-drift-is-not-charged-and-tracked-is-retired`,
  `the-links-cone-takes-the-departure-record`,
  `chart-turns-are-read-off-stored-ends-and-the-injective-slack-goes`,
  `the-hull-bound-stops-on-its-own-stall-and-its-story-names-the-stop`,
  `the-mesh-certificate-reads-about-the-triangles-corner-and-charges-nothing`,
  `the-squaring-mints-form-the-seam-as-a-cross-product`,
  `a-body-past-the-session-box-refuses-at-certifications-residual-first-by-its-spelling`,
  `an-edge-with-no-locus-of-its-own-has-no-carrier` (each: branch an
  ancestor of `origin/main`).
- `topo::splitting::rules::apply_rule_a` (the `Margin::sagitta` arm, about
  :295): `κL²/2` bounds a circle's sagitta from below, so its Zero arm is no
  `AllZero` (on the parent row; U2b's).
