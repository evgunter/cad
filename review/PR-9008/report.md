# Review of PR 9008 (`oneround/apex-gap`): a plane's stand-off from a point is its one posed reading

Frozen head `06618cd5725d9b29aada4d2f4f69ebfca58131e7` (my checkout was that sha), merge base `4e91ffa08a10`.
Everything below marked *executed* was run by me on that head, and where a comparison is made, on a second
worktree of the merge base with its own target directory.

## VERDICT: APPROVE-WITH-FIXES

The change does what it says where it matters. On 545,000 bodies of my own design the head returned no
`SectionError::Size` and no panic. Judged by an oracle that is not the code (exact rationals for every stored
number, 90-digit `sin`, `cos` and square roots), the head's answer is the exact reading's on every one of 142,897
judged cone bodies whose lever is inside the session box, on 2,013 sphere bodies and on 9,941 torus bodies,
apart from nine bodies within 3.3% of a band edge of the `pn_apex_section` row (the sine's own rounding,
finding N2) and ten that sit on a band edge to eight digits. The merge base misses on 5.5% of the random cone
bodies (1,656 of 30,000), wrong decided answers included. No MAJOR.

The fixes are to rows and to claims of record: a headline row that cannot go red for the defect it is named
after, an in-band row whose stated reason is false, a deletion that rests on a measurement nothing guards, a
recourse that does not restore what the user meant and has no row, and a red gate whose cited green row does
not hold it.

## Findings

No MAJOR.

### MINOR

**M1. The red gate is held by no row, and the body cites one that does not hold it.**
`crates/sweep/tests/section_end_poses.rs`, `a_torus_section_read_square_refuses_as_the_inputs_and_its_lever_builds`
and `a_section_end_at_the_band_edge_refuses_as_the_inputs_at_the_split_and_its_lever_builds`.
The first is red at the default ε on the head and on the merge base with the same message
(`point_in_loop_plane`, margin `1.000000108688064e-9`), so it is not this diff's, and it is red the same way at 1e-6 and 1e-12 on both; the second is red at ε 1e-12 on both, again with one message (`carrier_on_surface_1`, margin `1.0000000000001e-12`).
The body says both are "named by `work/green/main-red-eleven-editor-core-and-sweep-rows-moved-on-main-after-c390e1f9.md`".
That row is `status: closed` (PR 7682), names `…_at_the_boolean_and_its_lever_builds` (an older name) and does not
name the torus row at all; no file under `work/green/` names either row as it is spelled today
(`grep -l` over `work/*/*.md` finds them in `orbit`, `sectcone`, `inside`, `conic`, `topo`, `embed` only).
A row under `work/green/` is owed for the default-ε red before this lands red through it. Confidence: sure.

**M2. The class-1 refusal's recourse does not restore what the user stated, one time in five names a tolerance
the kernel does not admit, and no row is filed.** `crates/geom-brep/src/intersect.rs`, `plane_cone_section`
(the `pn_apex_*_reach` escalations' ending). I took the 1,203 head refusals on `pn_apex_point_reach`,
`pn_apex_pair_reach` and `pn_apex_tangent_reach` from my through-the-apex grid and re-ran each at 0.99 and at 0.5
of the tolerance the message quotes. Of the 978 whose quoted tolerance is at or above the admission floor
(`2.0e-13 m` at K = 10), 945 build at 0.99 of it, every one as a conic of the stored plane (552 `OpenConic`,
393 `TiltedEllipse`), a section a few zero bands across; 33 refuse again on `pn_apex_on_plane`; none is served
the apex outcome the plane was stated for. The other 225 are quoted a tolerance below the floor. What restores
the intent is stating the plane through a point near the apex (or a looser tolerance, which decides the apex
outcome), and the message names neither: "move the geometry" is generic, and "if this size is intended" is the
wrong reading of a size that is the statement's rounding. The lane did not file. A row is owed, and on this
unit's slate: this PR is what makes the class a refusal a user reads. Confidence: sure on the measurement,
likely on the slate.

**M3. The headline row cannot go red for a plane read by the plain formula.**
`crates/geom-brep/tests/a_plane_is_read_wherever_it_is_stated.rs`,
`the_same_plane_through_the_apex_is_served_the_same_outcome_wherever_it_is_stated`. Its 90 statements are built
from the normal's own components at power-of-two distances, so the plain `(apex − q)·n` computes exactly zero
on every one of them. With the cone's door replaced by the plain formula (mutant `cone_plain`) the row stays
green, as do `a_far_stated_plane_off_the_apex_by_a_start_in_band_escalates`,
`pn_apex_tangent_generator::a_far_stated_grazing_plane_is_served_its_generator` and
`pn_apex_pair_over_a_span::a_plane_stated_through_the_apex_from_afar_reads_its_exact_gap`. What the row pins is
the charge's absence (mutant `gap_charge_restored` reds it), on the cone alone. The verdict under an inexact
statement is pinned only through the two nappe rows and the two sizing rows, yet that same mutant decides 198 of
my 30,000 random cone bodies wrongly (point for ellipse, pair or tangent for open conic). Row 3 below is a
1 km statement whose verdict the plain reading gets wrong; it is red under `cone_plain`. Confidence: sure.

**M4. The in-band row pins a fixed band for a reason that is not true, so nothing pins the refusal at the run's ε.**
Same file, `a_far_stated_plane_off_the_apex_by_a_start_in_band_escalates`: "a gap of a few zero bands times `M`
is a few `10⁻¹³ m`, which a point stated 1 km out resolves at that band and not at a narrower one". It is the
row's construction (`q + n·off`, which rounds away) that cannot state it. Stored numbers 1 km out do put
starts in `(1e-12, 1e-11)`: my grid has 45 grazing bodies at ε 1e-12 within 1 km that the head refuses on
`pn_apex_tangent_reach` (rows 1 and 2 below are two of the class, each passing on the head). The row runs
identically at every ε row because its band is a literal. Confidence: sure.

**M5. `c`'s charge is deleted on a measurement nothing guards, and no row notices it coming back.**
`crates/geom-brep/src/intersect.rs`, `pair_bound` (step 4 of its derivation). Restoring the "undecided" arm
(both nappes take the far start where `|c| ≤ 4·f64::EPSILON`) leaves all 2,863 geom-brep tests green
(mutant `c_charge_restored`). The deletion's reason lives in `analysis/oneround/apex-gap/c-sign-probe.txt` and
the PR body, not at the claim site, and nothing re-takes it. My own bodies support the deletion (P3 below:
20,000 bodies with `|c|` at its rounding, none misjudged), so this is the guard owed to a measured claim, not a
doubt about it. Confidence: sure.

**M6. Three sentences of record say more than the tree does.** (a) The body's first paragraph and the row
file's header (`a_plane_is_read_wherever_it_is_stated.rs:1-9`: "Each plane×carrier arm reads the stand-off of a
point of its carrier (… a cylinder's origin …) through the plane's one reading of it") cover the cylinder, whose
ruled lane still decides `pc_parallel_gap` on the plain `(o − q)·n` of `Reach::ruled_pivot_lever`. I measured
it: of 10,083 planes along a cylinder's axis near tangency, the head decides 81 otherwise than the exact gap
(for example `ParallelLines` for an exact `Empty`), all at ε 1e-12 and statement distances from 430 up (75 beyond 1e4,
six between 430 and 1e4, the nearest 2.4% from an edge), and verdict for verdict as the merge base does. The body discloses the reader lower down and the filed row describes it
correctly, so this is the header and the opening claim, not a hidden defect. (b) "each start is `|δ|/sine`, a
quotient of two values each right to its own digits" is not true of `D`, a cancelling difference read plain
(N2). (c) "`PlaneSite` … an arm cannot write a statement-dependent reading": `PlaneSite::origin` is
`pub(crate)` and every arm is in the crate; each of my plain-formula mutants compiled by calling it in the arm.
Confidence: sure.

### NOTE

**N1. The door is `Dot2`, not "the exact gap rounded once".** `crates/geom-core/src/real.rs`,
`<f64 as Real>::difference_dot`. Its own doc says the value is the exact one's rounding "up to a term of order
`u²·Σ|nᵢ(qᵢ − oᵢ)|`". At 1 km that is `1e-29 m`, against gaps the lane decides down to about `1e-26 m`
(`K²ε²/extent`), a relative `1e-3` at the very smallest gap a decision can rest on. I found no body it moves.
The brief and the body both say "rounded once". Confidence: sure.

**N2. The sine `D` is the lane's remaining ill-conditioned read, and inside the session box it costs a knife edge.**
`intersect.rs`, `plane_cone_section`, `discr = sin α·s − cos α·|c|`. It is read plain from `a·n` and `‖a×n‖`,
absolute error about `2u`, and read by `pn_apex_section`, both reach divisors, `pair_bound`'s `σ²`,
`pn_conic_type` and `ConeTilt::k`. Decided just past its band at ε 1e-12 with a 1 km lever it is `1e-14`, right
to 2%. On 12,161 bodies built with `D·extent` between 0.2ε and 50ε and levers 10 to 1,100 the head differs
from the exact reading on 7, all within 3.3% of an edge of `pn_apex_section`, none a wrong decided answer; two
more of the same kind (within 0.8%) turned up in 60,000 random bodies. With levers past the box (1e4 to 1e6, which no session
admits) the same construction gives 90 wrong decided answers of 3,853, on the head and the base alike. This is
the run's admission posture (`u·box < ε_min`), not this diff's, and the deleted charges never covered it.
Confidence: sure.

**N3. Past the session box the band-edge sub-classes stop being knife edges.** The body calls 1b and 1c "all
knife edges of the grid", which is right for its statements of 1,024 or less. On my random bodies no
`pn_apex_on_plane` or `ps_center_gap` body newly refuses at a statement distance inside the box; past it
(to 1e6) 242 cone and 13 sphere bodies do, 198 and 11 of them more than 10% from an edge, because the base's
plain reading was off by `u·|x − q|`, by then larger than the band. Each is a right refusal by the oracle.
Confidence: sure.

**N4. At `Interval` the door is tight on stated points and widens by about `4u·|x − q|` once the normal is not a point.**
Probe: a plane 1 km out, the gap enclosed to 2 ulps of itself with point inputs, and to a width of `5e-13 m`
with each normal component one ulp wide either way. The unit's row names this as the stored-frame units';
the body does not mention it. Confidence: sure.

**N5. The zero-size arms: I could not reach them, and nothing can pin them.** The argument in the two comments
holds against the code: a `Zero` at `pn_axis_normal` needs `s·arm ≤ ε` with `arm ≥ extent`, while the pair arm
decided `D·extent − |δ| > K·ε` with `D ≤ s`; the ellipse needs `pn_conic_type` Negative on the very `discr` the
pair arm decided positive, or the point arm's `|δ| > K·ε·|D|`, and `|D| > K·ε/extent`. The least size that can
reach a mint is about `K²ε²·sin α/extent` with `sin α > K·ε/extent`, some `1e-41` at the admission floor's ε,
far above underflow. With the circle's arm restored
to `ApexPoint` every test stays green (mutant `zero_size_circle_apex`), which is what unreachable means. A gap
of exactly zero on the pair lane whose bound is the azimuth term alone still falls to step 4 and is served a
hyperbola with `δ = 0`; the body says so and GERM's row holds it. Confidence: sure on the search, likely on
the argument at `Interval`.

**N6. `PlaneTorusMeridian::new` and `of_site` can disagree unseen in this crate.** `pair_section/plane_torus.rs`.
`new` without its `normalize()` leaves geom-brep green (it is `topo::section_cert`'s constructor and its rows
are topo's, which I did not run against the mutant). `new` with the normal reversed is also green, but that is
the same plane, so I count it an equivalent mutant. Confidence: sure.

**N7. The brief's premises, corrected.** (a) "`demos/tour` and `demos/wild` clippy, since the gate skipped
it": the hosted job `demos (tour + wild)` ran `cargo clippy --all-targets -- -D warnings` in both on the frozen
head and passed; neither demo names `PlaneSite` or `SectionPlane`. (b) "a `PlaneSite` whose only readers are
`normal()` and `offset(p)`": there is a third, `origin()`, `pub(crate)` (M6c). (c) "rounded once": N1.
(d) What the gate did skip: the slow set runs at the default ε only, so the 21 slow rows this diff adds or
edits were never run by the gate at 1e-6 or 1e-12. I ran them (below). Confidence: sure.

**N8. The second door for this reading is still there.** `crates/geom/src/frame.rs`,
`plane_offset_rounded`: the plain formula with a first-order bound on its rounding, read by
`topo::vertex_section` (twice) and `topo::splitting::classify`. Under the principle the unit is built on
("a rounding bound is not a value a site holds") it is the same question answered a second way. Not this
unit's files. Confidence: sure it exists, unsure whether a row holds it.

## Per claim

- **P1** the posed gap: **stands (executed)**, with N1 and N2. Normals not unit to the last bit, apexes to 1e4
  from the origin, statements to 1e6, half-angles 1e-7 to π/2 − 1e-4. Overflow, underflow, NaN and ∞ behave as
  the plain formula does (probe). `geom::plane_offset` is `Real::difference_dot`; `Frame::height` is the same
  door on a frame's plane; `plane_offset_rounded` is the plain formula with a charge (N8).
- **P2** statement independence: **stands (executed) for the cone, sphere, torus and plane pair; falsified for
  the cylinder's ruled lane** (M6a, disclosed and filed). An inexactly stated plane is read as the plane its
  numbers state, exactly; "the same outcome" is then not owed and is not served, which is the class. `−n` with
  the same origin: the same verdict on 48,001 bodies. Origin readers left: `ruled_pivot_lever` through
  `PlaneCylinder.q`, and `section_bounds`' enclosures (both filed).
- **P3** `c`'s sign: **stands (executed)**. 20,000 bodies with `|c|` from 0 to 1e-14, apertures at the band's
  edge and away from it, windows holding the apex, off it, and ending near it, statements to 1e6: no body
  misjudged. Analytically a flipped sign moves a start by a relative `2·cos α·|c|/M`, at most the `2u/D` the
  lane already reads uncharged. Unpinned: M5.
- **P4** the zero-size arms: **stands (executed)**. No `SectionError::Size` and no panic in 545,000 bodies at
  ε 1e-6, 1e-9, 1e-12; N5.
- **P5** what moved: **stands (executed)**, on my grid. Of 30,000 random cone bodies 1,656 change; the oracle
  sides with the head on every one. Sphere 30 of 2,013, torus 58 of 9,962, all with the head. No cylinder
  verdict (6,026 + 12,000) and no plane-pair verdict (1,999) moves. Wrong decided answers on the head: none
  inside the box except the cylinder's ruled lane.
- **P6** the class: **stands (executed)**, described below; 1b and 1c grow past the box (N3).
- **P7** the recourse: **falsified** (M2).
- **P8** rows: **partly falsified** (M3, M4). The 90 statements are exact by construction and asserted so.
- **P9** mutants: **stands (executed)** for every one the body claims; of mine, `c_charge_restored`,
  `zero_size_circle_apex`, `meridian_new_no_normalize` and the equivalent `meridian_new_disagrees` survive
  (M5, N5, N6).
- **P10** goldens: **stands (executed)**. Mesh, ball less a slab: 153 vertices and 302 triangles on both
  trees, volume 2.842881172781 on the base and 2.842887860189 on the head. 151 of the 153 vertices are the
  base's to `1.1e-16`; two stand `9.8e-4` from any base vertex and 31 triangles differ, so it is a placement
  choice flipped by a last-bit change, as claimed, inside a chord budget of `5e-2`. The exact volume (a unit
  ball less a cap of height 0.7) is 3.008604; both meshes are 0.166 under it and neither is meaningfully
  nearer. Pipe: every vertex within `6.8e-16` of the base's, volume equal to twelve digits. Each golden is
  green on the base with its old value and on the head with its new one at all three ε. Sweep pose
  `(0.95, 1, 3e-5, 0.3)`: the row passes on the head at 1e-12 with the pose in `MAP_RESIDUAL`, so its
  escalation's margin is in the range its sibling's is pinned to; that it is the more honest of two
  kernel-limitation refusals I only read.
- **P11** the sweep: **stands (executed)**, with the list below of what my differently shaped sweep found
  outside the unit's files. The coaxial `c = (center − apex)·a` is not the shape: on a pose decided coaxial the
  difference lies along `a`, so nothing cancels (read only).
- **P12** the gate: **stands (executed)**. `bare-rounding-allowlist.sh` passes; the three are
  `intersect.rs:2920`, `:2921` (the seam `tau`) and `:2927` (the azimuth term).
- **P13** the run: **stands (executed)**, with M1 and N7d.
- **P14** rows and shared ground: **stands (executed)**. `work.py lint` is clean; the two rows and the GERM
  edit are on the head; no `coneslope`, `germ`, `sect` or `tang` row is dispatched or in review (their only
  live rows are the four `program.md`).

## THE CLASS: what newly refuses

**In a user's words.** You meant a plane through a cone's apex, and you stated it through some other point of
it, with a normal or coordinates that had to be rounded. The numbers the kernel holds then describe a plane
that misses the apex by about `1e-16` times how far away you stated it. The kernel now reads that miss
exactly. It divides it by the sine the plane makes with the cone there (`sin 2α` for a grazing plane, `|D|`
for one that clears the cone or cuts it, which is tiny for a needle cone or a plane near grazing), and where
the result lands between ε and 10ε it refuses. Below ε you get the apex outcome you meant. Above 10ε you get
the sliver of a conic your numbers describe. Before this change the same plane was served one or the other by
the accident of how its dot product rounded.

- **A plane stated at the apex is never in it.** 0 of 2,592 such bodies moved; its gap is exactly zero.
- **A plane stated through the apex in decimal coordinates with an axis-aligned or otherwise exact normal is
  not in it** either: its stored numbers hold the apex.
- **Where it starts.** A grazing plane: at a statement distance of about `ε·sin 2α/1e-16` (the miss is a
  small random multiple of `1e-16` times the distance, so this is an order of magnitude). At ε 1e-9 that is
  2 km for α = 1e-4, past the box, and farther for wider cones. At ε 1e-12 it is 2 m for α = 1e-4, 20 m for
  1e-3, 200 m for 1e-2 and the box's edge for 0.1. A clearing or cutting plane: the same with `|D|` for the
  sine, so on a needle a plane one thousandth of the half-angle off grazing is in it at ε 1e-9 from a metre
  out, and at ε 1e-12 one metre is enough for a plane half the half-angle off (body 2 below).
- **Size on my bodies.** Through-the-apex grid, 3,456 bodies per ε stated within 1 km: 5 newly refuse at
  ε 1e-6, 97 at 1e-9, 271 at 1e-12. Random battery, 30,000 cone bodies: 732 newly refuse (343 tangent reach,
  242 on-plane, 74 pair reach, 71 point reach, 2 section), 165 of them stated inside the box and all 165 on a
  reach row. Against that, 705 that the base refused are now built, and 183 change from one decided answer to
  another. Sphere, 2,013 bodies: 13 newly refuse, 16 are newly built.
- **Is each refusal right?** Yes. Every head refusal in both sets is the exact reading's: the miss over the
  sine is in the band by the oracle. The head refuses no body whose exact reading is outside the band, apart
  from the knife edges of N2.

One body per sub-class, each with its apex at the origin, α = 1e-4 unless said, and the exact reading:

1. **1a, point reach, ε 1e-9, stated 1 km out.** `q = (−286.68438448851475, 563.3147969323475, −774.9119325752506)`,
   `n = (−0.12194359527850027, −0.8237412053334672, −0.5536968360089483)`, axis
   `(0.8746524459747763, 0.17465421381035476, −0.45219354744249485)`, lever 1. Exact `δ = 9.21e-14`,
   `D = −5.0e-5`, reach `1.84e-9`. Base `TiltedEllipse`, head `Escalated pn_apex_point_reach`. Right.
2. **1a, point reach, ε 1e-12, stated 1 m out.** `q = (−0.17305247937071547, 0.7958978723731172, −0.5801718849923645)`,
   `n = (0.15546636360680566, −0.5596007236627043, −0.8140499001062861)`, axis
   `(0.9096852651684706, −0.24002227494372314, 0.3389130063396934)`, lever 1. Exact `δ = −9.99e-17`,
   `D = −5.0e-5`, reach `2.00e-12`. Base `TiltedEllipse`, head `Escalated pn_apex_point_reach`. Right.
3. **1a, pair reach, ε 1e-9, stated 1 km out.** `q = (−349.1550596791309, 875.6313064863131, −333.70729599685865)`,
   `n = (0.4660233416893642, 0.471215951515427, 0.748850967842126)`, axis
   `(0.35099456551356023, −0.8754096753118127, 0.33235630782401854)`, lever 100. Exact `δ = −1.09e-13`,
   `D = 5.0e-5`, bound `2.18e-9`. Base `OpenConic`, head `Escalated pn_apex_pair_reach`. Right.
4. **1a, tangent reach, ε 1e-12, stated 1 km out.** Row 1 below. Exact `δ = −4.30e-16`, `M = 2.0e-4`, start
   `2.15e-12`. Base `OpenConic`, head `Escalated pn_apex_tangent_reach`. Right.
5. **1b, past the box.** α = 3.1393831381494174e-4, apex `(3.1696495383411922, 975.8038908420222, −0.9202956637672405)`,
   `q = (34793.024458483254, −592495.0521572141, 161855.54901346104)`,
   `n = (0.6303993364842065, 0.2384320148152801, 0.7387468110735899)`, ε 1e-12. Exact `δ = 7.98e-12`, in the band
   and 20% from its edge. Base `OpenConic`, head `Escalated pn_apex_on_plane`. Right.
6. **1c, past the box.** Sphere of radius `0.7056837907142695` about
   `(22.387078099168892, −100.26119624836798, −9.63467324168288)`,
   `q = (−79287.9419283323, −56357.442356858766, 103820.22192542795)`,
   `n = (−0.5104316863065164, 0.8567029556700143, 0.07429360242004326)`, ε 1e-12. Exact `r − |s|` in the band,
   17% from its edge. Base `Empty`, head `Escalated ps_center_gap`. Right.

Decided answers that change, with the oracle on the head's side every time: `ApexPoint → TiltedEllipse` (70 in
the random set; the base served the apex through the deleted zero-size arm on a plain gap that read zero),
`OpenConic → ApexTangentLine` (67), `OpenConic → ApexLinePair` (21), `TiltedEllipse → ApexPoint` (17),
`ApexPoint ↔ AxisNormalCircle` (8), and on the sphere one `Empty → TangentPoint`.

## Rows a fix pass can lift

`review/PR-9008/battery/review_rows.rs` on this branch holds three, each green on the head:

- `a_grazing_plane_stated_a_kilometre_out_refuses_in_band_at_1e_12` (M4; red under `cone_plain`);
- `a_clearing_plane_stated_a_metre_out_refuses_in_band_at_1e_12` (the class at one metre);
- `a_far_stated_plane_is_decided_on_its_exact_gap` (M3; a 1 km statement whose plain dot product reads zero
  while the exact reach is 188 zero bands, so the tilted ellipse; red under `cone_plain`).

## Spec deviations

All reported in the PR body, none silent: `PlaneTorusMeridian` swept beyond the listed sites (an improvement:
the same class, and its far-stated row reds the mutant); `topo::chord_join` and `topo::boolean::sectors`
edited (forced by the private fields; an improvement); the battery committed under `analysis/` (neither
better nor worse than the spec: a dated measurement with no register, style S7); `Reach::turn_lever` and
`ruled_pivot_lever` left (scheduled: a filed row that waits on PR 8333); `c`'s charge deleted on a
measurement instead of a pose decided first (unguarded: M5).

## Style

Questions exercised: Q1 (prose sweep and my own data sweep), Q2, Q3 (by mutant), Q4 (sentence grep for the
retired premises), Q5, Q6, Q7. Q8 only in part: I read `intersect.rs` at lines 1–115, 1025–1150, 1360–1640
and 2400–3350 of 4,553, not end to end.

- **S1 (Q1, fresh instance of the defect closed).** The unit closes hand-spelled stand-offs and mints three
  hand-spelled copies of the oracle: `exact_offset` in `a_plane_is_read_wherever_it_is_stated.rs:32`, the same
  three-array call inline at `pn_apex_tangent_generator.rs:156` and `pn_apex_pair_over_a_span.rs:902`, and a
  fourth in `analysis/oneround/apex-gap/battery.rs`. The crate has a shared helper tree
  (`tests/shared/`). Sure.
- **S2 (Q1).** One door, three spellings in one file: `site.offset(c)`, `geom::plane_offset(q, n, o)`
  (`intersect.rs:1154`, because `PlaneCylinder` still carries `q` and `n`) and `fa.height(at)`
  (`intersect.rs:1513`). Five of the arms want the other sign and write `T::zero() - site.offset(c)`; two of
  them then divide. A reading named for what the arms ask (the plane's height over the point) would say it
  once. Likely.
- **S3 (Q1, data sweep).** Hand-spelled stand-offs my sweep found outside the unit's three files, none on a
  row I could find: `geom-brep/src/plane_eq.rs:257` (`a.normal.dot(b.origin − a.origin)`, the plane pair's own
  coincidence reading, two origins each of which can be far), `topo/src/boolean/ops/interior_cuts.rs:359` and
  `topo/src/boolean/slit.rs:1716` (each decided), `topo/src/shell.rs:5005`, `topo/src/chord_join.rs:3951`,
  `topo/src/link.rs:193`, `:1761`, `topo/src/wedge_reach.rs:788`, `topo/src/injective.rs:7715`, `:9348`,
  `:15119`, `:17388`, `topo/src/rim_wedge.rs:1210`. The body's sweep states its area as `intersect.rs`,
  `intersect/` and one reader; this is what that area could not see. I did not judge which of them decide on a
  cancelling sum. Unsure.
- **S4 (Q2, an invariant nothing enforces).** `PlaneSite::new` says "with unit normal `normal`" and takes any
  vector; `offset` then reads a scaled stand-off. The three topo callers hand it a unit vector, and
  `PlaneTorusMeridian::new` normalizes for it. Likely.
- **S5 (Q2/Q5).** `PlaneSite::origin`'s doc says it is "for the plane×cylinder row's pivot lever", and its
  one caller is `plane_cylinder_data`, which copies it into `PlaneCylinder.q`, which `t_star` also reads. The
  fence is a sentence (M6c). Sure.
- **S6 (Q2, justification longer than the code).** The two "never zero here" comments (`intersect.rs:2724-2731`,
  `:2761-2768`) are eight lines each defending one `?`. They are right (N5), and they are the only record of
  the argument; they will not be re-read when a band changes. Likely.
- **S7 (Q6).** `analysis/oneround/apex-gap/battery.rs` opens "Scratch battery (not committed)" and is
  committed. `oracle.txt` records the lane's own oracle against the head on 156 judged bodies at ε 1e-9 and
  104 at 1e-12 (`('head', False)`), which the body does not mention; it reports the moved bodies only. Its
  oracle reads `D` and `M` at `f64` and models no aperture guard, so I take these for the oracle's
  approximations (mine finds none), but nothing in the directory says so. Likely.
- **S8 (Q3).** `the_same_plane_through_the_apex…` asserts `rows == 90`, a count of its own loops. It can only
  change when the fixture's arrays do. Sure.
- **S9 (Q4).** No sentence in `crates/` or `docs/` still cites `apex_start`, `e_δ`, the old row names or
  "a zero size is the apex"; the sweep was clean. `pn_apex_reach::a_plane_through_the_apex_from_afar_is_the_apex`
  used to be the only row that reached the zero-size arms ("Red with either zero told as a size"); its body
  is unchanged and it now pins the apex lane serving the point, so nothing pins a zero size being an abort
  (N5). Sure.
- **S10 (Q5).** The row file's header promises every arm and the file has no ruled-lane row (M6a). The filed
  row's "Settles when" asks for one. Sure.
- **S11 (Q7).** `OpenConicSection::new((n, delta), apex, …)` takes the normal and the gap as an unnamed pair
  of a vector and a scalar where it took a plane; `(n, T::zero() − apex_gap)` and `(n, apex_gap.abs())` both
  compile, and are caught only by `plane_cone_arc`'s residual rows. `PlaneTorusMeridian::new` and `of_site`
  are two constructors for one value, one of which normalizes (N6). Likely.
- **S12 (Q7).** `pair_bound` now takes `(gap, c): (T, T)` beside `(d, m, s): (T, T, T)` and a four-tuple: nine
  scalars and vectors by position. The `Rounded` pair it replaced at least named its two members. Unsure.

## Rubric

- **Idiom and structure: 4.** The reading has one home and the arm cannot be handed an origin from outside
  the crate; the fence inside the crate is a doc sentence, and the door is spelled three ways.
- **Test quality: 3.** Every arm's plain formula is red on a far-stated row, and the sizing rows are judged by
  an exact gap. But the headline row cannot see a plain-formula arm, the in-band row is pinned to one band,
  and two deletions are pinned by nothing.
- **Doc and comment honesty: 3.** The comments in the source are accurate and the body is unusually complete
  about what moved; three of its sentences overclaim, and a red gate is put on a closed row that does not name
  it.

## What I executed, and what I only read

Executed:

- **Battery** (`review/PR-9008/battery/`: `gen.py`, `gen2.py`, `gen3.py` write bodies as bit patterns,
  `review_battery.rs` is the harness dropped into `crates/geom-brep/tests/` on each tree, `oracle.py`,
  `oracle_torus.py`, `oracle_cyl.py` judge). Bodies: generic frames, apexes to 1e4 from the origin, statements
  0 and 1 to 1e6 (rounded, some to decimals), levers 1e-3 to 1e3, windows at and off the apex, half-angles
  1e-7 to π/2 − 1e-4, ε 1e-6, 1e-9, 1e-12 per body, no gap placed on ε or K·ε.
  - random: 30,000 cone and 20,000 other-carrier bodies on base and head; 60,000 more cone bodies judged on
    the head; 360,000 more run on the head for aborts;
  - targeted: 24,000 with the sine at its rounding, 20,000 with `|c|` at its rounding, 20,736 planes stated
    through the apex on a grid of distance, half-angle, lane and ε; 12,000 planes along a cylinder near
    tangency; 48,001 planes re-stated with the normal reversed; 3,609 re-runs of class-1 refusals at the
    tolerance their message quotes.
- **Mutants** (`mut.py`, each run over the 2,863 geom-brep tests at the default ε): the body's eight
  (`cone_plain` red on 4 rows; `conic_sized_plain` red on 2; the sphere's, the torus's `d` and `h`, the
  meridian's, the cylinder's `t_star` and the plane pair's each red on its own far-stated row, run as one
  build with exactly those six rows red); mine: `gap_charge_restored` (red on 6), three sign mutants (red),
  `openconic_other_delta`, `openconic_abs_delta` (red on `plane_cone_arc` and `section_bounds`),
  `nappe_inverted`, `c_sign_ignored` (red on the nappe rows); `c_charge_restored`,
  `zero_size_circle_apex`, `meridian_new_no_normalize` and `meridian_new_disagrees` (survive; the last is
  equivalent). My three rows against
  `cone_plain`: two red, one green.
- **Suites on the head**: geom-brep, the default set, at ε 1e-12 (2,864 passed), 1e-6 and the default (2,865
  passed each); the rows of the diff's files with the slow set included (`pn_apex*`, `a_plane_is_read*`,
  `section_end_poses`, `route_rows`): 49 of 50 at the default ε, 49 of 51 at 1e-12, 50 of 51 at 1e-6, the reds
  being the two rows of M1. On the merge base the same sweep and mesh rows: 12 of 13 at the default ε and at
  1e-6, 11 of 13 at 1e-12, the same rows red with the same messages.
- **Probes**: the `Interval` door's width and the `f64` door at overflow, underflow, NaN and ∞; the mesh
  golden's vertices, triangles and volume on both trees; `bare-rounding-allowlist.sh`; `work.py lint`.
- **The hosted run**, read step by step from the two jobs' logs: `slow set` ran 21 tests at the default ε and
  failed one; `test (kernel)` ran 14,545 at the default ε, at 1e-6 and at 1e-12, all passed, doc-tests
  included; `demos (tour + wild)` ran clippy in both demos.

Read only: `topo`'s default set at 1e-6 and 1e-12 (the hosted `test (kernel)` job ran it on this head; I did
not repeat it); `sweep`'s `section_end_poses` pose beyond running its row; the coaxial cone arms; the
`Interval` instantiation of the arms beyond the offset door itself; `docs/DESIGN.md` beyond the clauses named;
`crates/geom-brep/README.md` only by search (it does not speak of the apex lane's charge).

I saw no other review of this PR.
