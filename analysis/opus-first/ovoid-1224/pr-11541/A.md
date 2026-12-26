# Review of PR 11541: the revolve mints a spheroid

Head `1e91edbfd`, read as `git diff 6c04d5376..1e91edbfd`. Probes:
`crates/sweep/src/revolve/review_rows.rs` on this branch. Line numbers are
the frozen head's.

## Verdict: APPROVE-WITH-FIXES

0 MAJOR, 7 MINOR, 6 NOTE. The classification, the wall, its sense and the
placed meridian held against an independent oracle at three tolerances. What
is wrong is a refusal text that this change makes reachable, coverage gaps,
and some documentation. **Fix MINOR 1 before the merge.**

## MINOR

**1. A valid spheroid is refused with words that blame the input.**
DEMONSTRATED (`review_rows::words`). `crates/sweep/src/swept.rs:336` and the
shared ending below it (`sliver_text`). The half ellipse (1, 1.5) by
`Partial(1.0)`, and a band of it full and partial, end with:

> how the faces at the cap rim at loop 0 segment 0 meet, one of them on a
> spheroid, whose curvature the kernel does not yet read is undecided: margin
> is invalid (NaN or a refused enclosure) against the ambiguity band (1e-9,
> 1e-8). Recourse: check the operation's inputs upstream, then move the
> geometry; an unreadable margin may indicate a kernel bug worth reporting

Nothing upstream is wrong, and no move helps. `WedgeRung::is_chart_limit`
(`geom-brep/src/dihedral.rs`) says a refusal at `Kind` ends in "no way
through yet, not in a sized or levered recourse". `blend/mod.rs:3202` obeys
it with `NOT_YET_ENDING`. `sliver_text` does not. `kind_unbuilt` is true of
the spheroid alone, and nothing minted one, so this change is what makes the
arm reachable from a revolve. Before it, the same user got a true sentence
and a way out that works (lines and circular arcs). The integration row's own
header says "a refusal that blamed it would be wrong", yet `unbuilt_kind`
there reads the kind and never the words. The full half ellipse goes by
`CertifyError::KindUnbuilt`, whose text is true ("the geometry is valid").
`Normal`, `Image` and `Span` without a spent cap are chart limits too, and
take the same ending there: the class is wider than this kind.

**2. The way out that `EllipseUnbuilt` names first does not work yet.**
DEMONSTRATED. `revolve/mod.rs:1013`. "Centre the ellipse on the revolve axis
with one of its axes along it" leads to the refusal of MINOR 1. "Draw the
segment with lines and circular arcs" works. It becomes true when the
readers' unit lands. If this one merges first, main gives false advice
meanwhile.

**3. Two Zeros together put the wall more than ε from the drawn arc.**
DEMONSTRATED (`both_verdicts_at_once_on_a_band`). `revolve/axis.rs:998` and
`:1014`. A band between two planes, axis moved 0.95ε and tilted by 0.95 of
what the lever allows, classifies as a spheroid, and a point of the arc
stands off the wall by 1.32ε (1×10), 1.33ε (10×1) and 1.34ε (100×1). Each
verdict alone stays below ε (0.95 and 0.855). A half ellipse is caught by its
pole vertices (`SliverRadius`). A band has none. DESIGN `[intrinsic.absolute]`
asks for within ε of what is described, and `[verdicts.closeness]` that no
decision is composed from two. The comment argues each verdict alone. Whether
an at-rest reader will catch it cannot be asked today.

**4. The greater semi-axis refuses tilts that move nothing.** DEMONSTRATED
(`near_round_tilts`). `revolve/axis.rs:1013`. At radii (1, 1.001) a tilt of
2e-8 moves the arc by 0.02ε and is refused as DEFINITELY off; at (1, 1.1) one
that moves it 0.5ε is in band. The over-reading is `max(a, c)/|a − c|`
without limit. It is said in the comment, the decision's doc and the PR body.
It is still worth a decision:
- DESIGN `[tolerance]` calls an angle's reading wrong where what it decides
  is untrue of the geometry to within ε.
- `docs/DUAL-REVIEW-LOG.md` DR-304 records the same charge (`a·δφ` where the
  loci differ by `(a − b)·δφ`) being mended in the coplanar-ellipse arm.
- The reason given for not using the difference ("asks nothing of `a − c`")
  is thin: the profile's `Gate::EllipseSemiAxesApart` has already decided it
  definite, and as a lever it is multiplied and never divided by. With the
  lever `|semi_u − semi_v|` all nine `spheroid_rows` stay green.

If it stays, it is a disclosed narrowing with no tracker row.

**5. The least radius's membership gate is held by no row.** DEMONSTRATED.
`revolve/axis.rs:412`. With `lo = lo.min(rc - by)` (the whole ellipse's
least) all nine rows pass. The gate matters: a band clear of the equator
reads as lying left of its axis, is turned over, and refuses as
`VertexCrossesAxis`, a false refusal of a sound profile.
`the_reach_is_the_arcs_farthest_points` stands its ellipses at x = 5 and
reads `extent()` alone, so `lo` cannot show. The code is right:
`a_band_clear_of_the_equator_revolves_on_its_own_side` passes at the head and is red on that mutant.

**6. What rests on the two Zeros is held by no row.** DEMONSTRATED.
`revolve/axis.rs:1058-1059`. Dropping `resting_on` from the centre, or from
the radii, leaves `spheroid_rows` green.
`tests/a_revolves_wall_names_the_zero_it_was_read_on.rs` holds this for the
other walls and has no spheroid row. No built body is needed to hold it on
the classification. Also green, on
the integration row too: `axial_reach`'s ellipse arm reading the radial for
the axis (`leg.rs:293`), and `section_centre`'s point at half the sweep
(`partial.rs:763`).

**7. Documentation left behind, or ahead.** BY-INSPECTION.
- `crates/profile/README.md:186` says a revolve about the ellipse's own axis
  "makes a spheroid", inside a *Not yet* paragraph, and drops the link. No
  such revolve finishes. The gap needs a link to
  `a-spheroid-face-is-read-by-every-reader-at-rest`.
- `crates/geom-brep/README.md:325` sends "a curve on a spheroid has no lane"
  to this unit's row. The split moved that work to the readers' row, so the
  marker will point at a closed row.
- The tessellation, STEP, measure and plane-cut rows in `work/ovoid/` are
  `blocked_on` this unit alone. When it closes they read as ready, with no
  body to work on. They need the readers' row too.

## NOTE

**1. An off-axis arc that also crosses the axis is called unbuilt.**
DEMONSTRATED. Radii (1, 0.6) centred at x = 0.5, both ends clear, interior
across: `EllipseUnbuilt { off: Centre }`. The words are true, and its second
way out then fails: the circle of the same pose gives `ArcCrossesAxis`. The
standing says "valid input" of a profile that no revolve can take.
Disclosed. One consequence is not: `viewer/src/axispick.rs` maps
`ArcCrossesAxis` to "is on both sides of it", so this line gets the
unbuilt-wall sentence.

**2. The axis picker now offers lines that always fail.** BY-INSPECTION.
`revolve_admits` answers `Ok` for a spheroid, so `axispick::candidates`
offers the line, and the build refuses until the readers land. Its doc
allows this ("not a promise").

**3. `cosurface` drops a refusal in silence.** BY-INSPECTION.
`swept.rs:1587`: `SketchSpan::ellipse(..).ok()` turns any refusal into "two
surfaces". Its doc says a validated arc never refuses, so the arm is dead or
it hides a defect. DESIGN `[loud-failure]` would have it say which.

**4. The mate prompt names a face that no feature makes yet.**
BY-INSPECTION. `viewer/src/placement.rs:2017`. The deleted filter's reason
still holds until a spheroid body finishes. The spec asks for this change, in
the unit where bodies come to rest.

**5. The interior check's lever is not observable.** DEMONSTRATED. Metering
at `semi_max` leaves every row green. I found no input that parts the two:
the margin is a large turn wherever both ends are clear.

**6. Disclosed as not run by the author:** `sweep` at ε 1.37e-12. I ran the
spheroid and ellipse-arc rows there, green, and not the whole crate.

## The claims

| # | Answer | What I ran |
|---|---|---|
| 1 | **Held** | 25,920 poses at each of ε 1e-6, 1e-9, 1.37e-12: six radius pairs to 10:1 both ways, six shapes (material on either side, both windings), four principal directions, both sides of the axis, tilted and moved axes, both headings, three planes, full and four wedges. My own Rodrigues turn and residual; then the surface's `eval` back to the same points. Worst relative residual 7.3e-16 |
| 2 | **Held** | Same run: axis = authored heading placed, `u_ref` = the radial towards the profile, the pole by `eval`'s signed latitude, the outward normal against the drawn material, bowls and pits included |
| 3 | **Bound proved, each verdict held alone; together they pass ε** | A turn by φ changes the ellipse's support function by at most φ·max\|h′\|, `h′ = (c² − a²)sc/h ≤ \|a − c\| ≤ max(a, c)`. So the lever is an upper bound. Measured 0.855ε at 0.95. MINOR 3 and 4 |
| 4 | **Held** | Both namings, gaps from 1e-1 to 1e-5: the radii are never exchanged. By reading, nothing divides by the difference or reads its sign |
| 5 | **Held** | Runs of two and three arcs, 16 name pairs, cuts at 0.001 to 0.999, whole half and just short of it, full and wedge: one arc, its phases on its vertices, the placed end on the vertex. Carriers 0.5ε apart join; at 3ε, 100ε and 1e5ε the profile's validation refuses first. At ε 1e-6 my row stopped on inputs the profile reads otherwise (a flat 0.001 piece is a line; one undecided junction), not on the run |
| 6 | **Held, with NOTE 1** | 3,000 random arcs and axes against samples; the refusals by pose |
| 7 | **Held** | Both ends on their vertices, near and turned stations, at `f64`, `Interval` (≤ 1.6e-14), `Dual64` values, `Sym<Interval>` (decided Zero) |
| 8 | **Held** | Switching `WallSeg::Ellipse` to `SweptEllipse` gives three errors, all in that `impl`'s signatures. `cargo check` stops there, so later errors are not excluded. `admit`/`get`/`map` is about the least that serves; I have no simpler shape |
| 9 | **Held as far as run** | The fold: at the base the one caller passed `place.point` and `None`, so the surviving arm is the same expression. `sweep` at ε 1e-9 in two filtered parts that together cover the per-PR set: 1,136 of 1,136 (names of revolves, turns, sweeps, balls, tori, spindles, extrusions, lofts and the like) and 2,127 of 2,127 (the rest), 3,263 in all |
| 10 | **Broken** | MINOR 1 and 2. The in-band texts are true |
| 11 | **One site missed** | Matches on `SweptKind`, `WallKind`, `RevolveError`, `ClearanceDecision`, `SurfaceKind::Sphere`, `WedgeRung::Kind` and `_ =>` in the revolve. `sliver_text`'s ending is the miss. `pncad-py` keeps one tag and does not say `off` |
| 12 | **Mostly** | 26 mutants on `spheroid_rows`: 17 red, 9 green (below) |

Mutants, red: radii swapped (both, and one naming only), lever at the lesser
semi-axis, sense, run end phase, run sweep, greatest reach, least reach
dropped, interior not refused, interior at the far point, meridian sine,
meridian semi-axes, backward phases, backward sweep, wall centre, frame
turned over, run never one carrier.
Green: lever `|a − c|` (a legitimate alternative), least reach's gate,
interior's lever, axial reach's direction, centre's rest, radii's rest,
section centre, description's ends, `sketch_direction`'s ellipse arm.
The integration row
(`a_spheroids_revolve_is_refused_for_its_kind_alone`) was run against six of
the green ones: it catches the description's ends swapped, and stays green on
the least reach's gate, the axial reach's direction, both rests and the
section centre. So 18 of 26 are caught by the PR's rows.

## Spec deviations

- Reported: the unit is split and no body finishes; 990 m for 1e3; the lever
  at the greater semi-axis.
- Not reported: the spec's refusal "names SPLINEWALL's row". The variant's
  doc does and the text does not, which seems right for a user.
- The spec levers the tilt "by the semi-axis it turns". The PR departs from
  it, rightly, and says so.

## Rubric

- **Idiom and structure: 4.** One arm type for the verbs that refuse, one
  membership predicate for circle and ellipse; one shared text missed.
- **Test quality: 4.** The rows pin radii, frame, sense, verdicts and runs,
  and name mutants that do go red; the least reach and what rests on the Zeros are not held.
- **Honesty of docs and comments: 4.** The lever's price and the unfinished
  bodies are said plainly; the profile README and one test header claim more
  than is so.

## Style

Exercised: Q1 to Q8. The two that matter most are marked **(!)**.

- **(!) `swept.rs:319`, `sliver_text`: the chart-limit ending is spelled per
  door.** sure. `WedgeEscalation::limit_ending` exists for this, and this
  door does not call it, while `blend` writes its own arm. Q1 and Q4: the
  change made an unreachable arm reachable, and the arm had drifted. I would
  look at every other match on `escalation.rung()`.
- **(!) `axis.rs:1006-1013`: the comment is longer than the decision it
  defends.** likely. Eight lines argue for a lever that the last two concede
  refuses sound input. Q2: mild evidence that the lever is the thing to
  revisit.
- **`swept.rs:1030`: `sketch_direction`'s ellipse arm is never asked.** sure.
  `placed_segment_spec` reads `ellipse.principal` itself, and the other
  callers are arc arms. A panic there leaves the rows green. So the function's
  doc, and `placed_segment_spec`'s, describe a path not taken.
- **`partial.rs:752`: a one-segment ellipse's centre cannot be reached.**
  likely. A whole ellipse on the axis crosses it, and off it is unbuilt. The
  match must answer, but the doc presents it as a case.
- **`axis.rs:988-1066`: the sphere's and the spheroid's arms are near
  copies.** likely. Centre verdict, interior verdict, `ArcCrossesAxis` and the
  sense expression are written twice. `classify_segment` grew by some 80
  lines, and it was already the longest function in the file.
- **`swept.rs` module header, `axis.rs:8`: re-flow left short lines**
  ("axis), and the"), and `axis.rs:734` still lists "sphere/torus" alone.
  sure, small.
- **`mod.rs:1269`: `swept_segments` is now two functions of one name**, the
  wrapper dropping an `Infallible`. unsure. A reader of `leg.rs` has to know
  which it calls.
- **`EllipseUnbuilt` is three things**: a struct in `swept`, a variant in
  three errors, and its `off` in one of them. unsure. The revolve's no longer
  comes from the struct.
- **`EllipseOffAxis::Principal` is decided only where the centre is on the
  axis**, so an arc that is off both ways is told of one, and meets the other
  after mending it. likely. The recourse does name both.
- **`spheroid_rows.rs`: the interval row asserts equal bits of two typed
  radii.** unsure. It shows that the radii are carried, and little about the
  verdicts over an enclosure that its title names: every margin there is
  exactly zero. A width on the axis would ask more.
- **The integration row passes on any refusal that names the kind** (Q3).
  sure. It cannot go red when the words are wrong, which its header says it
  guards.
- **PR body: "twelve mutants each fail a row"** (Q6). likely true. Which
  mutants is in the doc comments of the rows only, so nobody can re-run the
  twelve.

## What I executed, and what I did not

- My 11 probes at ε 1e-9 (all pass), nine of them also at 1e-6 and 1.37e-12 (all pass
  but the run row at 1e-6, see claim 5).
- The nine `spheroid_rows`, and the seven rows named `an_ellipse_arc…`, at
  ε 1e-6, 1e-9 and 1.37e-12: all pass.
- 26 mutants against `spheroid_rows`, six of them also against the
  integration row, and the least reach's against my own.
- `sweep` at ε 1e-9 in two filtered parts that together cover the per-PR set: 1,136 of 1,136 (names of revolves, turns, sweeps, balls, tori, spindles, extrusions, lofts and the like) and 2,127 of 2,127 (the rest), 3,263 in all, run with my probe module compiled in. A first unfiltered run was interrupted at 901 rows and is superseded.
- One slow-register row, `planes_nearly_along_the_axis_through_a_seam_vertex_split`,
  is red at ε 1e-6. It cuts cylinders, has no ellipse arc, and is outside the
  per-PR set; I did not run it at the base.
- Not run: `viewer`, `editor-core`, `pncad`, `pncad-py`, clippy, the doc
  gate, the whole of `sweep` away from ε 1e-9, and `ApproxNurbs` or other
  scalars than the four named. NOTE 1's and 2's viewer consequences are read,
  not run.
- PRs 10460 and 10812 were not read.
