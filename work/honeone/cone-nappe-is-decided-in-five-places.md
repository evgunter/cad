---
id: cone-nappe-is-decided-in-five-places
kind: issue
title: which nappe of a cone a face or point lies on is decided by five predicates in four files — one fact, five spellings, none reconciled
status: dispatched
branch: honeone/one-nappe
opened: 2026-09-08
priority: P1
cost: H
pr: 10985
---


Found by both reviewers of SHELL-6 (PR #2178, 2026-09-08; R1 MINOR-2,
R2's Q1/Q4 class finding), placed here by the SHELL orchestrator
because the sites span three programs' territory.

SHELL-6 gave the OFFSET lane one home for the fact:
`topo::offset_nappe::face_nappe` (predicate `offset_nappe`), read by
both offset doors, the apex-window gate and
`geom_brep::ConeOffset::displacement`. The same fact — which nappe of
the double cone a face's (or a point's) material lies on — is decided
independently, by name, in:

- `crates/geom-brep/src/pcurve_cache.rs` (`pcurve_cone_chart_nappe`,
  two sites, per POINT from its own axial station — the `copysign`
  shape SHELL-6 deleted from `displacement`) — TRIM's file;
- `crates/geom-brep/src/props/curved.rs` (`props_cone_nappe`, a
  window straddle refusing `NappeSpanning` — the twin of
  `ReplaceFaceError::NappeStraddles`, decided from a window instead
  of the corners) — PROPS' file;
- `crates/topo/src/solid_contain.rs` (`bool_cone_trim_nappe`,
  `bool_cone_trim_side`, `bool_ray_cone_nappe`, from a face's slant
  window) — S-BOOL's / CURVED's file;
- and inside SHELL's own fence `offset_axial_side` (per corner) beside
  `face_nappe` (per face), which SHELL-6's fix pass reconciles.

Five spellings of one fact can disagree with each other exactly where
it matters — a face whose corners sit on both nappes, a point near the
apex — and no test pins that any two agree. What closing this needs
is one vocabulary (`geom_brep::Nappe` exists now) and one decision
site per GRANULARITY (face, point), with the three programs' readers
calling it; the per-point reads may be right to stay per-point, in
which case the row that pins them against the face's answer is the
deliverable. Owner undecided between TRIM, PROPS and S-BOOL, which is
why this sits in `work/issues/`. Signed (SHELL orchestrator).

## Re-homed to PRED (2026-09-11, the cut in `docs/WORK-TRACKS-2026-09.md` addendum 3)

PRED collects the rows where one numeric fact is decided in several
places, each with its own margin. This row is one of them.

Its class at the cut was **H** — one numeric fact, five predicates,
three programs' files; owner undecided, agreement tests missing. The
class is a dispatch estimate made by reading the row against the tree on
2026-09-11, not a verdict on the finding, and a lane that finds it wrong
says so in its PR. The id, the `track:` letter where the row carries
one, and the body above are unchanged by the move.

## The census on 2026-10-01 (REACH, plane × cone split fix pass)

Re-swept for the string shape `"…nappe…"` passed to `decide`/`classify`
outside tests. The plane × cone split added two and its fix pass took
one back out (`props_cone_face_nappe`, folded into `props_cone_nappe`
when the cone face's flux and area got one home,
`geom_brep::props::cone_face_contribution`):

- `geom-brep/src/pcurve_cache.rs` — `pcurve_cone_chart_nappe` (three
  sites, per point);
- `geom-brep/src/props/curved.rs` — `props_cone_nappe` (per edge
  endpoint, in `cone_face_contribution`);
- `topo/src/solid_contain.rs` — `bool_cone_trim_nappe`,
  `bool_ray_cone_nappe` (and `bool_cone_trim_side`);
- `topo/src/chord_join.rs` — `split_cone_chord_nappe` (per point, the
  chord start's side for the arc-side frame) and `bool_cone_apex_nappe`
  (per vertex, in `cone_apex_closure`);
- `topo/src/offset_nappe.rs` — `offset_nappe` (per face, the offset
  lane's home);
- `topo/src/replace_face.rs` — `offset_apex_nappe`.

Blind spot: a nappe read through a sign of `(p − apex)·axis` that is
not passed to a named predicate (a bare comparison, or a `copysign`)
is not matched by this sweep.

## Moved by CHART (2026-10-24)

Branch `chart/ringed-curved-doors` (PR 5664) deletes
`bool_cone_trim_nappe` and `bool_cone_trim_side` with the cone chart
trim, and `bool_cone_apex_nappe` with `cone_apex_closure`. Its region
reading, `topo::ruled_region`, decides which nappe a POINT lies
on under one name, `bool_ruled_region_nappe`, at four sites, each the
sign of `(y − apex)·â`:

- `RuledFaceRegion::nappe`: the query's, and a generator's target from
  the apex;
- `RuledFaceRegion::reaches_nappe`: a conic edge's middle, a line edge's
  two ends;
- `RuledFaceRegion::landings`: a conic's root on a ruling leg's meridian
  plane.

The ray lane's cone arm reads a hit's nappe under `bool_ray_cone_nappe`.

Routing these through `offset_nappe::face_nappe_reading` was weighed in
PR 5664's review and does not fit. That door answers a FACE's nappe and
refuses a face whose corners straddle the apex. The region reads a
point's nappe on faces that may reach both nappes, and its own answers
must hold there. So these sites join the per-point granularity this row
already names: the count moved, but the row is not settled.

## Re-census (PRED orchestrator, 2026-10-25, main `2d5677e1`)

There are now fourteen named sites in ten files, and no agreement test
between any two predicates (`sweep/tests/shell6_nappe_home.rs` pins the
offset doors against each other only).

| granularity | names |
| --- | --- |
| face | `offset_nappe`; `props_cone_nappe` |
| vertex or window end | `offset_apex_nappe` |
| edge | `props_cone_ellipse_nappe` |
| point | `pcurve_cone_chart_nappe` ×4; `pcurve_projected_nappe`; `chart_point_cone_nappe` (geom); `split_ring_path_nappe`; `bool_cone_root_nappe`; `bool_ray_cone_nappe`; `bool_ruled_region_nappe` ×3 |

The per-point sites differ in what they do in band:
- `chart_point_cone_nappe` folds `Err(_)` into the opening nappe;
- `split_ring_path_nappe` charges slack;
- `ruled_region` escalates (`decide_nonzero`).

That difference is the row's real content: whether one point-granularity
home can serve both the escalating and the folding dispositions is a
design question.

Parked on two open PRs that rewrite sites here. PR 5500 (PCERT) moves
`pcurve_cone_chart_nappe` to `decide_reported`, and PR 5674 (CHART)
restructures `ruled_region`. A unit built before both merge would be
rebuilt.

## Sweep note (PRED `D292` lane, 2026-10-25)

`crates/geom-brep/src/props/curved.rs`, `require_cone_ellipse`, decides
`props_cone_ellipse_nappe` on `h_low`: the least over 128 pieces of a
per-piece lower bound on `|(P(t) − apex)·â|`, a SAMPLED directional
extent of the ellipse arc along the cone's axis. The exact extent now
has a door, `geom::curves::boxes::conic_arc_extent_along(carrier, t0,
t1, apex, axis)`, and `lo.max(-hi)` of it is the arc's least `|h|`
wherever that is positive — the nappe question this row is about. The
per-piece `|h|` stays needed there for the elevation bound's
denominator; only the nappe decision could read the door.

## Moved (2026-10-26)

PRED folded into PREDTAIL (Ev, in chat, 2026-10-26): PRED was handed back
`blocked` with this row and one other parked, and PREDTAIL now holds
PRED's parked rows beside its tail. Id, body and blocker unchanged.

Moved from PREDTAIL to HONEONE on 2026-11-02, by `git mv`, when PREDTAIL merged into HONEONE: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so the two came in under one budget.

## Un-parked (2026-12-22)

PRs 5500 and 5674 merged (2026-10-26, 2026-10-25). The per-point names of
the re-census are still separate predicates on main, so the design question
stands: one home for the sites that escalate and the sites that fold.

## Census note (TRACE, `trace/cone-face-nappe`, 2026-12-23)

The trace door adds one per-point read: `trace_cone_nappe` (`crates/topo/src/boolean/trace.rs`, `on_nappe`), a meeting's station along the axis from the apex, placed against the face's nappe. The face's own nappe it reads through the face-level home, `offset_nappe::face_nappe_reading` (`trace::face_held`), so it adds no face-level spelling.


## Re-census (2026-12-25)

Report, with every site: `cone-nappe.md` on `analysis/honeone/re-read-1225`, by reading only. It replaces the tables above.

- A face stores its surface, its sense and its loops, and not its nappe. Seven face-level sites derive the nappe again, from corners, a slant, an edge cover, one loop's walk or mesh points, and nine point-level and eight edge-level sites read a height with their own lever.
- `offset_nappe::face_nappe_reading` is the nearest to a home. Its five consumers treat an undecided corner in four ways: refuse, read the double cone, call the sheet unread, or skip the corner.
- **The question that this row carried is narrower than it said.** `split_ring_path_nappe` escalates in band and does not fold. `chart_point_cone_nappe` does fold, and hands out `singular` beside it.
- Wrong answers that trace to a reader not being told, or not using, the face's nappe: `a-cone-faces-normal-takes-the-raw-sign-of-the-height-where-its-check-reads-the-faces-nappe` (new, not reproduced), and pcert's `a-cone-faces-nappe-is-the-edge-middles-so-an-edge-on-the-other-one-certifies`. Embed's `a-cone-face-whose-whole-height-is-within-the-band-of-its-apex-reads-a-far-point-inside` is close to them.

**A second type for the same fact:** `pcurve_cache.rs` has a private `Nappe { Pos, Neg }`, whose `value` is the sign that `geom_brep::Nappe::turn` gives. It names the side of the apex that a ruling or a rim lies on, where `geom_brep::Nappe { Opening, Mirror }` names it already.

## 2026-12-28: a cone is one nappe (PR 10985)

Ev approved it, and `docs/DESIGN.md` `[surfaces]` says it. The cone's axis runs from the apex into its nappe. A point's distance to it is `√(e² + min(s, 0)²)`, with `e = ρ·cos α − h·sin α` and `s = h·cos α + ρ·sin α`, so that behind the apex the nearest point is the apex.

ONEROUND's `a-cone-is-stored-in-steps-form-with-its-apex-derived` is in flight and edits the same mints. The two are built in an order agreed with its orchestrator: with this rule, its stored radius is a length and a narrowing wall turns its axis.

## The build, re-censused and cut (2026-12-29)

On `honeone/one-nappe`, off ONEROUND's `oneround/cone-image-from-the-held-point` with main `1d9d98c769e` merged.

**The mints.** Production code makes a cone, or gives one another axis, in few places, and only two of them could put the wall behind the apex:

| Mint | Its axis |
|---|---|
| `revolve::surfaces::wall_surface` | the authored heading, whichever way the wall narrows: **turns** where it narrows |
| step-import's `CONICAL_SURFACE` | the file's, whose cone is the double cone: **read from the face** (`step-import::cone_half`) |
| the coaxial chamfer (`blend::arms::coaxial_chamfer`), recognition (`recognize::estimate_cone`) | runs into the wall already |
| `ConeOffset::cone`, `transform`, `step-import`'s `snap::carry` (private, in `snap.rs`), the seam turns of `blend::junction`, `blend::surgery` and `on_surface`, `quad_lane` | carries its source's |

There is no draft on main yet (PR 11600). Sections mint none. Export writes the held circle and its axis, a radius of 0 or more, which is what STEP asks for.

**The readers** are those of the census of 2026-12-25, and since then `replace_face`'s and `tangent_sectors`' use of `offset_nappe`, `step-import::normalize::nappe_at`, `pcurve_cache`'s slant and rim signs, now asked of `Cone::above_apex` and `Cone::radius_along`. `ConeApex::nappe` joins them with PR 12099.

**The cut.** Each lands on its own:

1. **The mints**: the revolve turns the axis, import reads the half once, and the test bodies are built so. A debug build checks it of every cone face of a body that tier 3 finds nothing in. No type or refusal goes yet.
2. **The distance**, to the half: the implicit reading, its gradient, the foot and the chart inverse, and with them the incidence that a boundary is held to. From here a boundary off its half is refused as one off its surface.
3. **The readers and the types**: `Nappe`, `NappeStraddles`, `NappeSpanning`, `BothNappes`, `TwoNappes`, `Placed::OffNappe` and `NappeGap`, `ProjectedChart::Cone`'s `nappe`, the sign in `pcurve_cache`, and the double cone's locus.
4. **The sections**: one branch of a hyperbola, the ruling on the half, no meeting with the other half. The *Not yet* in `[surfaces]` goes, and the design pages are put right.

The distance comes before the readers go, and not after: `NappeStraddles` and `NappeSpanning` are today what refuses a face on both halves, since every incidence is read against the double cone, which holds both. Taken out first, nothing would refuse it.

**An offset past the apex.** The offset of a half is the half whose apex has slid by `d/sin α`. Inward, a point nearer the old apex than `|d|/tan α` along its slant lands behind the new one, where the half is not: that part of the wall is gone, and a wall that reaches into it is refused (`ReplaceFaceError::ApexWindow`), as today. Outward, the new half runs on from the image of the old apex to its own; no face reaches that part unless its boundary is derived there.

SHELL's PR 12078 merged to main while the first part was built, and adds three readers for the third: `offset_axial::cone_side`, `replace_face::tips_outside` (`ReplaceFaceError::ApexInsideFace`), and the pick of a hyperbola's branch in `offset_derive::section_components`. With one half to a surface, `cone_side` goes, or reads the surface. `work/shell/a-corner-at-a-cones-apex-ties-between-the-nappes.md` may close with it.

The first part also takes one step of the fourth: `geom_brep::carrier_eq` reads a cone's axis as a direction, so the two halves are two carriers. Without it, the union of two funnels tip to tip, each with a wall of its own, refused.

**The second part** (`honeone/one-nappe-distance`). The distance has one statement, `geom::ConeSlope::signed_distance`, with the side beside it, `along_ruling`: `geom::Cone::{signed_distance, along_ruling, distance_gradient, distance_hessian_form}` read it at a point. `geom_brep::implicit_residual` and its derivatives, the chart inverse, `circle_distance`, `pcurve_cache::chart_distance`, the props' incidences, `geom::cover::Meridian` and the clearance's part distance, and topo's point doors take it. A point behind the apex is off the cone by its way to the apex, and a cell or a walk window of a cone's chart ends at the apex.

What still reads both halves reads it by name, for the fourth part:
- `geom_brep::implicit::search_residual` and its derivatives, which the root finders and the marched sections run on, and `double_cone_elevation` under it;
- `geom_brep::variety`, whose certificate is that a polynomial vanishes, and the cone's quadratic vanishes on both halves whatever the surface is. This one stays;
- `solid_contain`'s ray (`behind_the_apex`) and `reduce::place_crossing`, which drop a root on the other half.
- `reduce::on_a_cones_other_half`, by which an edge that lies on the double cone, and a section's witness (`ops::place_witness`), are read off a face when they stand on the other half. An edge along a ruling from half to half, with no vertex at the apex, is refused there (`CurvedPierceUnsupported`): it meets the face up to the apex alone, and no reader ends it there.

For the third part: `pcurve_cache/projected.rs`'s nappe, `ruled_region`'s, `ChartChannels::Cone`'s `mirror`, and the names listed above.

**Text for the third part.** These still describe a stored cone as both halves, or as standing on either, and are put right with the readers that they explain:

- `docs/GERM-CONE-SECTOR-SPEC.md` and the nappe rows of `docs/predicate-dimension-audit.md`;
- `crates/topo/README.md`, `crates/topo/src/link/README.md` and `crates/geom-brep/README.md`;
- geom: `surfaces.rs` (the chart's paragraph, and the note at its tests) and `surfaces/cone.rs` (the signs of `above_apex` and its neighbours);
- geom-brep: `offset.rs` (`Nappe`, the pushforward's two halves);
- topo: `offset_nappe.rs` (the module's page) and `replace_face.rs`;
- sweep: `blend/reach.rs` and `blend/reach/grown.rs`;
- step-import: `build.rs`, `recognize.rs`, `normalize.rs` and `normalize/singularity.rs`, which read the side of the apex again after `cone_half` has read the half.

**What reports a face behind its apex, once the readers are gone.** Until the third part it is the readers' refusals, and `validate::behind_its_apex` in a debug build (which the release profile here is too, by its `debug-assertions`). That check does not see a face whose every corner is within the band of the apex, nor one that runs behind it between two corners ahead of it, and it is not asked of a body with another finding. The distance to the half now refuses such a boundary as off its surface, where its edges are sampled; the third part shows that by a body for each of the three, or keeps a typed finding.

**No built body reaches `Nappe::Mirror`** since the first part. The branches that read it are held by unit rows alone until they go.
