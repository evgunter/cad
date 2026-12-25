CONE NAPPE CENSUS, 2026-12-25. HEAD 8e5642983e; `crates/*/src` is identical at origin/main a20b551eab2.
Everything is by reading and algebra. No cargo and no kernel run. The only numbers I computed are in 2e, 2f and 3a (a small Python script). No repo files changed.
Claims are `sure` unless marked. Paths are under crates/. h = (p−apex)·axis; ρ = distance from the axis; α = half-angle; ε / Kε = the band (K=10).
On the cone ρ=|h|tan α, and the distance from the apex is |h|/cos α. `Surface::Cone` is always the double cone.
"Zero" = |x|≤ε. "In band" = between ε and Kε, undecided.

**1. TABLE** (function, file; predicate; quantity; Zero/apex; in band; what the caller does)

FACE
- F1 `face_nappe_reading`, topo/offset_nappe.rs; `OffsetNappeRead::Nappe`; min and max h over the corners (edge starts + isolated vertices), metres, no slack. A Zero corner takes the other corners' side; both signs, or all Zero → `Straddles`; in band → `Escalated`. Five consumers, four treatments:
  - `face_nappe`/`group_nappe` (offset doors in replace_face, offset_axial, `shell::lift_to`): refuse on both.
  - `cone_nappe` (boolean/reduce.rs) and `face_held` (boolean/trace.rs): Straddles → None (double cone, left to the trim); in band → escalate.
  - `face_nappe_or_double` (face_normal.rs): Straddles AND in band → None = double cone.
  - boolean/ops.rs one-sheet test: Straddles → `Sheet::Not`; in band → `Sheet::Unread`.
- F2 `cone_nappe`, geom-brep/props/curved.rs; `ConeFaceRead::Nappe`; min and max of the SLANT h/cos α, at edge ends (`cone_loops`) or over each edge's cover range (`require_cone_cap`). One end Zero → the other end's; both signs → `NappeSpanning`; all Zero → `DegenerateFace`; in band → escalates.
- F3 `nappe`, topo/injective.rs; `InjectiveRead::Nappe`, at Interval; every boundary vertex's h. Undecided vertices (Zero or in band) are DROPPED; the decided ones must agree, else None. `on_nappe` reads None as true; `implicit_of` as no implicit.
- F4 `offset_charts_staged`, topo/replace_face.rs; `ReplaceFaceRead::ApexNappe`; near end of the group's v-window × F1's sign. Zero/negative → `ApexWindow` refusal; in band escalates. Asks "is the window clear of the apex".
- F5 `nappe`, geom-brep/chart_singularity.rs; `ChartSingularityRead::Nappe`; sign of v_lo+v_hi of ONE loop's walk, exact order (no band). No sign → `SideUnread::Straddle`. Also used by step-import normalize/singularity.rs.
- F6 mesh trimmed.rs `nappe`: any non-singular polygon point with v<apex → −1; raw f64. `singular_row_shape` refuses `BothNappes` first.
- F7 step-import normalize `mint_band`: `v_s*v_e<=0` refuses, then `v_s.signum()`; `seam_vertex_on_loop`: `uv.y.signum()`. Raw f64.

EDGE / WINDOW
- E1 `nappe_of`, geom-brep/pcurve_cache/projected.rs; `ProjectedRead::Nappe`; h of the carrier's MIDDLE over the window. Zero → sector refused; in band → escalated. Read by `chart_at` and `face_locus` (certification).
- E2 `derive_class_zero`, geom-brep/pcurve_cache.rs; `ChartClass::ConeNappe`; line: h of its ORIGIN, on Zero the axial slope (dimensionless); rim: centre height; ellipse: vertex height. In band → undecided.
- E3 `cone_conic_incidence`, same file and same predicate name; the conic's least |h|. Asks clearance of the apex plane, not side.
- E4 `require_cone_ellipse`, props/curved.rs; `ConeFaceRead::EllipseNappe`; least |h| over 128 pieces; non-positive or in band refuses. Also clearance.
- E5 `apex_nappe`, topo/pcurves/decision.rs; `PcurveJointRead::SingularNappe`; h at the edge's far end or middle, whichever is farther. Zero → `NoNappe`; in band → escalated; `face_above` needs both edges to agree (`TwoNappes`).
- E6 `rises_onto`, topo/ruled_region.rs; `SplineNappe`; control-net rise with ε+Kε slack; undecided → "may reach" (true).
- E7 `reaches_nappe`, same file; `RuledRegionRead::Nappe`; conic at its middle, line at both ends. A line end at Zero says nothing; anything else undecided → "may reach" (true).
- E8 `run`, geom-brep/curve_face/carrier_distance.rs; `EndRunRead::Apex` (ledger F70); height of a run's root and end about the apex plane. Undecided → the general crossing arm.

POINT
- P1 `ChartInverse::point`, geom/chart_point.rs; `ChartPointRead::ConeNappe`; h. Zero OR in band → opening channels with `singular:true`. See 3a.
- P2 `nappe`, topo/ruled_region.rs; `RuledRegionRead::Nappe`; h. Zero and in band both refuse: `contains` → `RegionRefusal::Escalated`, `opening` → `RayFault::InBand`, `apex_generator` → `Unread` (next target).
- P3 `Quadric::paths`, topo/ring_path.rs; `RingPathRead::Nappe` (split_ring_path_nappe); h of both ends, charged with `resolution(from,to,apex)`. Zero, or ends on two nappes → empty path list; in band ESCALATES.
- P4 `on_nappe`, boolean/trace.rs; `TraceRead::ConeNappe`; h. Zero → `TraceFault::Apex`; in band → escalated.
- P5 `place_crossing`, boolean/reduce.rs; `ConeNappeRead::Own`; elevation to the face's own nappe. For a point ON the other nappe that is **2|h| sin α**, not |h|. Positive → OffNappe; Zero → the trim; in band → NappeGap, which escalates.
- P6 `root_outward`, topo/solid_contain.rs; `RayConeNappe`; h. Zero → graze; in band → `RayFault::InBand`. Used only as "clear of the apex plane".
- P7 `end`, geom-brep/pair_section/cones.rs; `RulingRead::ApexNappe`; an arc witness's h. Zero → unaccounted; in band → undecided.
- P8 `section_side_as`, curve_pair/on_surface.rs; h with a `reach` allowance; Zero → Positive (the apex lies on every generator).
- P9 `side_of`, topo/offset_axial.rs; `OffsetAxialRead::Side`; h against the MOVED apex. Zero refuses, in band escalates. A different apex, so a different question.

DIRECTION AT THE APEX
- D1 boolean/fan.rs `one_cone`, `FanNappeRead::Nappe`: direction·nappe axis × the sector's arm; not positive → outside; in band escalates.
- D2 link/rest/apex.rs `whole_nappes`: in band → `TouchUnread::InBand`.
- D3 boolean/join.rs `cone_apex_plane`: bare `unit_sign`; undecided → hull [−1,1], and a later conditioning check escalates.

BARE SIGNS, no predicate
- `implicit_gradient` (`copysign(h)`) and `Surface::foot` (`copysign`).
- `chart_normal` (ring_path) and lean's `under`: `h.select_le_zero`. **Opposite tie rules**: h=0 → mirror here, opening under copysign(+0).
- sweep blend/arms.rs `trace` (`unit_sign`); on_surface `parallel`; `path_on_face` in cell_region (product of signs of v); `line_incidence::cone` (`signum`, evaluation only); cone_shape `foot_of`; mesh join.rs `point_at` (`h<0.0`) and chart_table.rs; ssi/enclose.rs `Elevation::gate` (a box holding h=0 gives None).
- `cone_elevation(None)` takes |h| (the nearer nappe): `curved_interior_placement`, `solid_contain::face_holds`, `section_cert`, `carrier_distance`, `implicit_residual`, `offset_axial::surface_residual`. They read carrier membership and leave the nappe to the trim.
- `offset_derive::nearest`/`section_closed` asks NO nappe: it takes the coaxial circle nearest the old middle.

Four vocabularies: `geom_brep::Nappe{Opening,Mirror}`; private `pcurve_cache::Nappe{Pos,Neg}`; bools of opposite sense (true = opening in ruled_region, true = mirror in `ChartChannels::Cone`); ±1 as T/f64 (props, mesh, import).

**2. PAIRS THAT CAN DISAGREE**
- a. **F1's one in-band answer, handled four ways.** Input: a cone face with a corner at ε<|h|<Kε. One Boolean can reach `cone_nappe` (escalates), `face_nappe_or_double` (double cone), one-sheet (Unread) and F3 (skips the corner, names a nappe). It is refuse versus answer; I found no pair of opposite definite nappes here.
- b. **F1 vs F2**: h vs h/cos α on the same corners. At α≈84° and h=0.5ε, F1 reads "at the apex" and F2 is in band. F2's cap arm also reads edge interiors, F1 only corners. An offset followed by props reaches both (`likely`).
- c. **E1 (edge middle) vs F1 (corners)**: an edge wholly on the other nappe is certified against its own nappe, never the face's; an edge through the apex is held to its middle's. The same operation reaches both. Filed (pcert row, section 5).
- d. **P2 decided vs E7 "may reach"**: a filed WRONG ANSWER, not re-run by me: work/embed/a-cone-face-whose-whole-height-is-within-the-band-of-its-apex-reads-a-far-point-inside.md. α=89.9°, a face at slants 3.5e-8..1.05e-7, cone moved 0.9e-9: points at slants 1e-5..1e-4 read INSIDE.
- e. **Raw-sign normal vs the face's nappe** (latent, `likely`; not filed that I found). `face_outward_normal_or_why` accepts p when its elevation to the face's own nappe is Zero (2|h| sin α≤ε), and `cone_axis_clearance` passes when ρ>Kε; both hold on the wrong side of the apex plane for α above about 87°. `implicit_gradient` then takes h's raw sign and returns the other nappe's normal. By my numbers at α=88°, |h|=0.5ε, it is 176° from the face's. Callers: boolean reduce, join, fate, slit, and census. No kernel run shows it.
- f. **P5 vs P2/P4 on a needle**: at α=0.5°, |h|=20ε, h is definite and 2|h| sin α is Zero. In a Boolean this is harmless: P5's Zero goes to the trim (P2), and `span_verdict` treats OffNappe and Out alike. P5 and P4 ask one question with two levers, but I found no operation that reaches both.
- g. **P1's fold vs `Surface::foot`'s raw sign**: reconciled on purpose in `QueryFoot::read`.
- h. **E2 (origin) / E1 (middle) / E5 (far end)** can name different nappes on one ruling through the apex. Harmless for E2, whose image azimuth does not depend on the choice.
- Only look alike: F4, E3, E4, P6 (clearance); P9 (moved apex); D1/D2 (directions); `cone_elevation(None)` (carrier); `ConeDecision::SphereBetweenNappes`.

**3. IN BAND, WITHOUT ESCALATING: WHY**
- a. **geom chart site (P1).** It returns no Result, and the apex is a legitimate query for walks and stations, so escalating would refuse valid queries. `singular:true` travels with the fold and is honoured by `QueryFoot::read`, `walk_loop`, step-import `uv_of` and `part_distance::foot_station`; `clearance::meeting_stations` ignores it but uses uv only as a hint. The comfort "in the band both nappes agree" is not exact: the band is on h, and the folded foot can sit 2|h| sin α away (18ε at α=88°, |h|=9ε). For α<45° the folded v is negative, so the foot is not on the opening nappe either. `ruled_region` on such a foot still reads in band and escalates (`likely`). I found no wrong answer from the fold.
- b. **`split_ring_path_nappe` (P3): the row is wrong that it folds.** In band escalates; only Zero offers no path. Callers in chord_join.rs then try the next reference or detour, and end in `Undecided` or a typed refusal.
- c. **`ruled_region`.** P2 escalates. E6/E7 say "may reach", which is conservative for the one claim they support ("outside"), but the query then goes on to the legs, which gives 2d.
- d. **`trace_cone_nappe` (P4): no fold.** `face_held` reads Straddles as the double cone, right for a two-nappe face. Its over-refusals of the other nappe are filed (trace, P3).
- e. **`face_nappe_or_double`.** In band → double cone, because escalating would refuse normals on valid faces near the apex. The cost is that a point on the other nappe is accepted. Its doc ("as a full cone's do") is stale: a full cone now reads one nappe.
- f. **`injective::nappe`.** Drops undecided vertices because an apex vertex always reads undecided; it also drops a corner truly just across. `face_extent` is guarded by `on_nappe`; I saw no guard in `implicit_of` (`likely`).

**4. RECORDED vs DERIVED AGAIN**
- `topo::entity::Face` stores surface, sense and loops; no nappe.
- Recorded nearby: rest_facts' singular vertices of a face; per edge, `ProjectedChart::Cone{nappe}`, `Derivation::ConeRim{nappe}` and the sign of the image's v; `LocusCertificate::reads_both_nappes` (whether, not which); `MovedChart.nappe` (one offset); `editor_core::TracedFace.nappe` (one evaluation).
- Derived again from geometry at each call: F1 (every caller), F2, F3, F5, F6, F7, E1.

**5. RELATED ROWS** (one missing fact = "this door is not told the face's nappe")
- Same fact, open: `pcert/a-cone-faces-nappe-is-the-edge-middles…` (P2); `shell/the-offset-lane-seeds-a-cone-offset-on-the-mirror-nappe` (P2; F1 has the answer, the consumer never asks).
- Same fact, closed by reading F1: `trace/a-line-past-a-cones-apex…`; `shell/mint-offset-ignores…`. `attempts/a-charts-nappe-…` (PR 10913, 12-25) cured the in-band skip in `group_nappe`; F3 has the same shape and was not touched (`likely`).
- Not the same: `pcert/check-four-divides-by-a-cones-lever…` (P1; nappe known, distance wrong behind the apex); `embed/a-cone-face-whose-whole-height…` (point vs edges in band); `splice/the-cone-nappe-gap-arm` and `ciw/spline-nappe-gap` (escalation bookkeeping); `lathe/copysign-stands-in-for-a-nappe` (P2; undecided spelling in arms.rs); `pcert/cone-chart-nappe-zero-says…` (closed, wording). Partly the same: `pcert/an-on-chart-net-through-a-double-cones-apex` (P3).
- Bear on F5: `quad/props-and-tier-3-each-derive-a-loops-chart-position-again` (P1) and `importgate/import-reads-a-chart-singularitys-side…` (P2), under which `chart_singularity::nappe` is to retire.
- Row errors: "five predicates in four files" and offset_nappe.rs's module doc ("solid_contain.rs (three predicates)") are stale; solid_contain has one. Predicates are now enum variants, so the row's string sweep matches nothing in code. Sites not in the 10-25 census: F3, F5, E5, E6, P4, P7, D1, D2 (some may predate it).

**6. WHO ELSE IS ON THESE LINES**
- **PR 10890** `coneslope/slope` (open draft, 358 files, updated 12-25): `half_angle` → `slope: ConeSlope` everywhere. It edits 12 of the 13 main nappe files I checked (not offset_nappe.rs). Mostly mechanical, but it breaks the build of any branch that reads a cone.
- Open PRs whose diffs change nappe code: **10600** embedgate (takes a `face_nappe` out of injective.rs's F3); **10891** attempts/ladder-sites (adds `OffsetNappeRead::GroupNappe`); **10902** sect/clear-loops-skipped (P1's channels); **10909** sectarms (P7's tie arm); **10770, 10772** ciw (P5's gap and `cone_nappe`'s escalation in reduce.rs); **10930** shell/tangent-rim (a NEW reading, `SquareEndRead::Nappe`); **10369** canal (blend arms.rs, plus a new sign in blend/reach.rs); **10923** scalar (projected.rs, looks like tests, `likely`).
- Nearby, no nappe line in the diff: 10418 and 10461 (shell open conics), 10463 (notch at an apex).
- Logs: CONESLOPE, SHELL, LATHE and HONEONE active; PCERT and TRACE handed back `ready`; SECTCONE last worked 12-24.
- Earlier design forks on remote branches, worth giving the designers: `analysis/design-fork/{cone-apex-reading, oneread-cone-reader, oneread-line-cone-side, cone-ring-containment, boolean-at-a-cone-apex, tesslane-cone-apex-split-side}`.

**7. WHAT THE SWEEP COULD NOT MATCH**
- Regex over single lines, test files skipped. It misses a sign of h under another variable name or split over lines, a nappe implied by an azimuth shift of π, and a min/max/abs folding the nappes outside `cone_elevation`.
- Seen but not read in full: `interval_sign_as` (F3's dropping rests on its use as a filter), `cones::apex_stance`'s copysign, `geom/cover.rs`'s cone, `shell::lift_to`. `curve_face`'s line/conic × cone rungs (`ConeApex`, `AtApex`), read in part, treat the double cone and name no nappe.
- I did not check what happens to `pcurve_cache::chart_distance`'s nappe argument.
- `HalfAngle` admits anything in (0, π/2), so flat cones (2b, 2d, 2e) are valid inputs.
