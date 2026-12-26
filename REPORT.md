# Review of PR 10954, head 52385eb026

**Verdict: NOT-MERGEABLE-AS-IS.** One regression: bodies read from STEP that
shell or move on main now refuse. What the PR sets out to do (native rings and
elbows) holds up well under independent volumes and records.

"Main" below is the merge base 880b51a8a4. Probes: `probes-10954/` on this
branch (`zoo`, `united`, `mutants.patch`).

## MAJOR

**M1. A swept point's record drawn on a sketch plane that holds its vector now
refuses in the per-chart door, where main moved it.**
`offset_restate::record_between` → `reauthor`, `ExtrudedPoint` arm
(`ReauthorRise`), called from `replace_face::plan_reanchors` and `read_ends`.
DEMONSTRATED, sure.

`step_import::adopt::mapped_self_description` writes every straight
one-surface seam as `ExtrudedPoint { place: translation(p_start), vec }`, so its
sketch plane is always horizontal. For a cylinder lying down, `vec` is in that
plane, its rise is zero, and `reauthor` refuses. The deleted
`move_mapped_endpoint` read the travel along `vec` and never asked for the plane.

| Body (native, exported, read back) | main | head |
| --- | --- | --- |
| Rod about x, r 2.5 mm, 30 mm; `replace_face_offset` of its end by 2 mm | builds, 6.283185307e-7 m³, as wanted | refuses |
| Pipe tee, radii 10 and 6 mm; `shell` by 1 mm | builds, valid, 4.806555276851e-6 m³ (native: ...829e-6) | refuses |

Sentence: "an extruded point whose extrusion vector lies in its own sketch
plane, so no station along it is read". The same bodies built natively pass on
both. Run `united cap` and `united tee`. This is an ordinary route: import a
part, push a face or shell it. The axial door has this refusal on main too; the
move into one home spread it to a door that did not have it. I ran the import
suite's 37 rows that shell, offset or scan imports: all pass, so none holds this.

## MINOR

**m1. An imported elbow's end now refuses as a kernel defect.** `reauthor`,
`RevolvedPoint` arm. DEMONSTRATED, sure. The importer's sketch plane is
horizontal here too, and need not hold the axis. With the ring's axis along `z`
it is square to the axis, so `read(..).z` is zero wherever an end moves to: the
arm reads "the end stayed in its plane", keeps the old angle, and hands the
attach door a wrong record. The certificate stops it (`DescriptionUncertified`,
`MappedSource`), and the user reads "There is no way through: this is a kernel
defect; report it". Main said "There is no way through yet". The doc comment
says that a plane without the axis refuses typed; this one does not. Zoo:
`ring2/q about-z step` and eleven others, both ends, d = ±0.3. No wrong record
gets out.

**m2. A ring read from STEP in a general position still refuses, with or without
the rod.** DEMONSTRATED, sure. Same cause: "a revolved point's moved corner
stands out of its family's sketch plane even turned to its own azimuth". Main
refused too, by another sentence. But the PR body, the tracker row ("Decided")
and the README, whose *Not yet* on this is deleted, all read as if the class were
gone. `united turnstep`; zoo `ring* turned step`. `ring2-tilt` refuses even
about `z`. It wants a tracker row and a *Not yet*.

**m3. A door drops a record in silence** (claim 6). `replace_face::derive_edge`
re-asks an `OnPair` edge with `|| Ok(None)`, so where the moved pair still
under-determines it, a declared record becomes `declared: None`. Its iso arm also
writes `declared: None`. BY-INSPECTION; sure of the code, unsure whether any body
reaches it (I found none). It is on main and not made by this PR, but the README
page and U2 say that an offset carries the record. `draft.rs` has the same
`|| Ok(None)`.

**m4. The axial door's refusals changed type, unreported.** `reauthor` and
`arc_about` now return `CarrierLaneUnsupported` ("an edge beside the face cannot
follow the offset") where the axial door returned `TogetherAxialEdge` ("an edge
of the body cannot follow the offset"). DEMONSTRATED (28 shells in the zoo, main
against head), sure. In a whole-body shell there is no "the face" to be beside,
so the new sentence is the less true one there. The body names the moved reads
and not this.

**m5. The inventory of 27 bodies had no imported body.** Yet
`step-import/src/adopt.rs` is a mint of all three record families. The PR's
"only three kinds of record occur at rest", and the same sentence filed in
`work/shell/offset-door-declared-transport-has-no-built-witness.md`, are about
native bodies only. A fourth kind (a placed line on a spline wall's straight rim)
is minted there. Sure.

## NOTE

- **n1.** `carried_record` still refuses a turned point under a rigid shift. The
  body's list of kept refusals leaves it out. I found no body that reaches it:
  a collinear profile vertex on a washer, tube or cone is joined away, and only
  a torus keeps such a circle. Likely unreachable.
- **n2.** A record whose locus is right but whose split of angle and range is not
  (angle doubled, range halved) passes the certificate and every row, since both
  read `eval`. My reader checked angle, start and span apart; none is wrong.
  BY-INSPECTION, sure.
- **n3.** A ring with a rod leaning at 0.5 : 1 : 0.1 refuses `CornerSection /
  NoRoot`, and an off-centre rod whose seams are turned 0.7 refuses
  `MovedCornersPass`. Both are the known class
  (`a-shell-whose-inset-slides-a-seam-past-a-corner-or-an-edge-refuses`) and not
  records. Turned 1.3 or 2.3, the off-centre rod shells.
- **n4.** The row `reauthor-drops-the-sketch-plane-coordinate...` has a "Done"
  section and status `open`, with no `pr` or `branch`.

## Claims

1. **Records are true: held for native bodies.** 65 stations on the edge and 65
   from −0.3 to 1.3 of it, plus angle, start, span and carrier span. Worst gap
   1e-14 m on 20 m bodies, 1e-17 on 20 mm ones. Rings with 2 to 4 cuts; turns of
   full, π/2, −1.1 and 4.5; turned, mirrored, tube grown and shrunk; elbows of
   −1.4, 2 and −4 rad with a rod; a second shell; out to STEP and back (volume to
   3e-11). A ball, frustum and second ring only by the PR's rows. Scaling not
   tried: I found no scale operation. For imported bodies no wrong record gets
   out, but see M1, m1, m2.
2. **Volumes: held.** Against my own quadrature (Gauss by trapezoid over the
   rod's disc, roots by bisection): rod through the middle, closed 2.9e-11 and
   open 2.9e-11; 0.05 mm wall 2.8e-12; 2.2 mm wall 1.3e-11; mirrored 2.8e-11; off
   centre by 3 mm and off the middle plane by 1.1 mm 3.0e-12; post leaning 0 to
   0.5, on and off the plane, ten poses, at most 3.4e-11; shelled again 1.6e-11;
   elbows 4e-9 to 9e-9, inside the ε-wide wall. All valid at tier 3 and meshed.
3. **Move changed nothing unnamed: fell** (M1, m1, m4). In the zoo four calls
   that built now refuse, all M1. Every other changed verdict is a refusal that
   now serves, or a refusal that now reads otherwise. Nothing newly served
was invalid: 144 results do not finish at rest, the same 144 on both sides
(sphere poles, no records).
4. **Kept refusals unreached: held for the two named, not settled for imports**
   (m5). The refusal that ordinary bodies do reach is neither of the two (M1).
5. **Off-plane segment refuses: held.** The unit row fails with the check off.
   No body in the zoo or in the rows is lost by it.
6. **No door drops a record: fell by inspection** (m3). The fitted wall's arm is
   as described: it refuses a declared record.
7. **One home, one rule: partly fell.** No second copy of the rule is left. But
   the rule carried in the axial door's premise that a turned point's plane holds
   the axis and a strut's plane is crossed by its vector. Neither is written as a
   precondition, and the per-chart door's callers do not meet them.
8. **Rows can fail: held**, table below.
9. **Tolerances: held.** `volume_pad + 1e-9·want + 6e-3·ε` is about 6e-12 m³ at
   ε 1e-9 on 4e-6 m³. Measured misses are 1e-16. 6e-3 m² is less than the area of
   both skins. The width of the reading is a real term. All seven rows pass at
   1.37e-12 on this head.
10. **README: fell in one clause.** Deleting the *Not yet* overstates (m2).

### Mutants (an environment switch in `offset_restate.rs`)

"Fast" is the eight `reauthor_rows`, then 32 rows (`shell7_seam_corner`,
`torax_axial`, `probe_late`). "Slow" is `an_elbows_end` (E) and `a_bent_rod` (B),
with others where named.

| Mutant | Fast, unit | Fast, bodies | Slow |
| --- | --- | --- | --- |
| Start's phase reversed | caught | caught | E |
| End's phase reversed | **no** | caught | E |
| Sense | caught | caught | E, B |
| Radius ×1.001 | caught | caught | E, B |
| Height +0.01 mm | caught | caught | E, B |
| Sketch plane turned 0.1 | **no** | caught | E, B |
| Record left at the old wall | **no** | **no** | B, two rings |
| Ends not moved | **no** | **no** | E, B |
| Plane check off | caught | no | no |
| Wrong branch (turn + π) | caught | no | E |

- So the per-chart door's own wiring, which is what this PR adds, has no row in
  the fast set. B and E cost 0.93 s and 0.35 s by the PR's figures, over the
  0.25 s bar, so the placement follows the rule. A unit row on `carried_record`
  and `record_between` would cost nothing, and neither has one.
- The certificate catches every mutant first. `records_run_their_edges` never
  gave the verdict.
- "Left at the old wall" passes the ball and the elbow-with-a-rod rows, because
  `record_between` draws those records a second time. The final record is right.

## Deviations

Reported: the kept refusals, the re-based `probe_late` row, the moved reads.
Silent: the changed refusal type (m4); the strut's travel along its vector
replaced by its height over the rise (M1), which the body calls "now has one
home"; the turned point under a rigid shift (n1).

## Rubric

- **Idiom and structure: 3.** One rule replaces two and 800 lines move cleanly,
  but it was joined without comparing what each caller could hand it.
- **Test quality: 4.** Independent volumes and records on real bodies; no
  imported body, and no fast row for the new wiring.
- **Doc and comment honesty: 3.** Much stale argument is deleted and costs are
  open. The scope of "what is reachable" and of the README is overstated.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 in part. The first two matter most.

- **`offset_restate.rs`, `reauthor`: preconditions held by nobody** (Q2, Q5;
  sure). The doc argues at length why the arms are right, from facts about how
  `sweep` places its sketches. A record is a public shape with a second mint in
  `step-import`. This is a class: look at any reader of `place` beside `axis` or
  `vec`.
- **The home borrows from its user** (Q1; sure). `reauthor` calls
  `offset_axial::arc_about`, which stays there with `keep_turn`, while
  `offset_axial` calls `reauthor`. The module says that no door owns the rules,
  and the arc's rule is owned by one.
- **Three entries, two of them wrappers that mostly forbid** (Q7; likely).
  `carried_record` and `record_between` differ from `reauthor` by which source
  kinds they refuse, so "which record can follow which move" is spread over three
  matches. `record_between` refuses an arc that `reauthor` can draw, and the
  reason given ("cannot redraw") is not true of the function below it.
- **Records are drawn twice** (Q7; likely). `carried_record` draws over the old
  range, then `record_between` draws again at the solved corners. The first is
  waste on such edges, and can refuse before the second is asked.
- **`offset_restate.rs`, `reauthor`'s doc** (sure): one line of about 105
  columns, left unwrapped by an edit in the middle of a paragraph.
- **`shell_pipe_tee.rs` header** (likely): the sentence on records splits the
  paragraph on volumes, and "has no such number here" now follows a sentence
  about rings, which do have one.
- **`shells_and_meshes`** (sure): reads the records of both bodies twice, once in
  `holds` and once itself. In `holds`, `after >= before` is implied by the later
  equality for every shell row.
- **`records_run_their_edges`** (sure): the check against the faces follows from
  the check against the carrier plus tier 3, so it can hardly fail alone.
- **`reauthor_rows`** (likely): `main_turn` and `composed_reading` keep "main's
  reading" as a history of the code, moved verbatim into the new home.
- **`pcurve_p1b_r2_probes` R2-S6** (sure, not of this PR): prints and passes
  whatever the door answers. It is the row nearest to this subject.

## Executed

- Read in full: the brief, style lane, implementer discipline, O4, U2 with its
  (Q3) note. Of `reauthor`, a diff of old against new, line by line.
- `zoo` on main and head: 12 turned shapes at 4 turns and 3 prisms, each at rest,
  turned, mirrored, and read from STEP in three poses; every chart by ±0.3 and a
  closed shell. `s-bar` did not build.
- `united` on head: the poses in claim 2; `cap` and `tee` on both.
- Ten mutants as tabled. All seven new rows at the default ε and at 1.37e-12.
- `demos/tour`: `verbs_teapot` and its probes, 21 pass. `tour_runs_green_at_default_eps`
  had not finished after four minutes in a dev build, with no failure shown.
- `editor-core`: the 79 rows matching `shell`, `offset` and
  `refusal_concision`, all pass. `step-import`: 37 rows, all pass.
- Built in release at opt-level 1, debug assertions on.

**Not done:** the rest of editor-core, step-import and the demos; the interval scalar; naming
through the editor; a save and a load; imported lofts under a cap move; sweep's
whole fast set; clippy, gates and rustdoc.

**Isolation:** kept. I listed file names under `work/` only, and opened none of
the barred paths.

**Time:** 25 December 06:07 to about 06:27 UTC, then a break (usage limit), then
26 December 07:15 to 07:53 UTC.

**Tokens** (my transcript, each message id once): input 100, output 57303, cache write 517475, cache read 13629225;
55 messages, up to the writing of this line.
