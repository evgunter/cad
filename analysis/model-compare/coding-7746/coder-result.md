# Correspondence coding: PR 7746 at 633d97703d, reviews A and B

Verdicts: A APPROVE-WITH-FIXES; B NOT-MERGEABLE-AS-IS.
Evidence column: DEM = demonstrated by execution, INSP = by inspection.

## Findings (deduplicated)

| # | Finding (underlying defect) | Coding | A id / sev / evidence | B id / sev / evidence | Class |
|---|---|---|---|---|---|
| 1 | `spline_face::settle` states a reach (speed x Krawczyk box width) that does not bound the candidates its check admits; feeds `spline_interior` | BILATERAL, severity diverges | M1 MAJOR, DEM (probe: two definite answers at K<3) | F9 NOTE, INSP | code |
| 2 | `Along::decide_every` (`cross.rs:180`) refuses far more widely than the PR states: the newly refused class is understated | BILATERAL, same severity, mechanisms differ (see note a) | m1 MINOR (+s7), DEM (probe3 margins) | F5 MINOR, INSP | code |
| 3 | `Place::decide` / `value()` / `point()` hand readers the candidate with no reach; the readers at `on_surface.rs:1358,1367`, `solid_contain.rs:3868`, `face_reading.rs:234` were not swept | BILATERAL, same severity | m2 MINOR, INSP | F4 MINOR (+S3), INSP | contract-API |
| 4 | `joined_on_face` / `walk_joined` (`face_reading.rs:738-748`) decides through `place.decide` with no reach; Vertex branch gives a definite end answer with no containment after it | BILATERAL, severity diverges (see note b) | m2 list item (`face_reading.rs:740`) MINOR, INSP, "unsure any flips" | F1 MAJOR, INSP | code |
| 5 | Head's required CI is red (`test (kernel)`, `gate ok`) and the reds are not accounted per row; geom-brep `recourse_roster` red on names the diff adds while the PR body reports the roster green; whole-body suites skipped | UNILATERAL-B | not raised | F2 MAJOR, DEM (CI log, not re-run) | code (red rows) with a claim component |
| 6 | The `offer_rows` red is attributed to the closed SCALAR row; the open owner row is `work/green/main-red-offer-rows-neighbours-...` | BILATERAL | claim 8, unnumbered, INSP | F2 sub-bullet (under MAJOR), INSP | doc-or-claim-only |
| 7 | `curve_face::own_place` (`cross.rs:636`) places the candidate with no reach; `Inside` is not every candidate's answer; absent from the reader table | UNILATERAL-B | not raised | F3 MINOR, DEM (four-candidate probe) | code |
| 8 | Filed rows that keep the P0 live carry no `priority`/`parent`; the conic bisected-root door was within reach of the unit and left out | UNILATERAL-A | m3 MINOR, INSP | not raised (B's S2 notes the reach-less doors, not the rows) | doc-or-claim-only |
| 9 | Measurement row `a_crossings_containment_turns_on_its_admitted_parameter.rs` deleted without disclosure; its subject still answers four ways | UNILATERAL-A | m4 MINOR, INSP | not raised | test-gap |
| 10 | `escalation-question-marks-callee.counts` decremented (`face_reading.rs` 4→3, `reduce.rs` 5→4) because the matcher cannot see a `?` behind a closure | BILATERAL, same severity | m5 MINOR, INSP | F6 MINOR, INSP | test-gap (gate) |
| 11 | `face_reading.rs:347` records the reach refusal as a degenerate window `(at, at)` rather than the reach's stretch | UNILATERAL-A | m6 MINOR, INSP | not raised | code |
| 12 | `near_end` (`composite/walk.rs:885`) swallows escalations via `matches!(decide(..), Ok(Sign::Zero))` | UNILATERAL-B | not raised | F7 MINOR, INSP | code |
| 13 | `implicit_residual` is linearized; `|f| <= zero*divisor` is exceeded at real numbers by ~`zero/2R` relative | UNILATERAL-A | n1 NOTE, INSP | not raised (B's 35-root probe found no ratio below 1) | code |
| 14 | `every_candidates` `End`→`Joined` step: `on((t, t_end))` certifies only the run from the stored `t` | UNILATERAL-A | n2 NOTE, INSP | not raised | code |
| 15 | Leaf-against-witness agreement is shown at placement only, not through `face_crossings`; `drive.rs` compares verdicts, not parameters | BILATERAL | n3 NOTE, INSP | claim 5, unnumbered ("survived, weakly"), INSP | test-gap |
| 16 | Thin-torus reach ~1000x the measured stretch (true bound, very loose) | UNILATERAL-B as a finding (A lists the torus R/r factor only as a declared deviation) | declared-deviation mention only | F8 NOTE, DEM | code |
| 17 | At a dual a non-finite reach surfaces as `BeyondReach` at the reader where the certifying door refuses `Unbounded` | UNILATERAL-B | not raised (claim 7 finds no dual-only arm) | F10 NOTE, INSP | contract-API |
| 18 | `work/splice/one-end-rule-for-every-lane.md:23` stale against the new `near_end` | UNILATERAL-B | not raised | F11 NOTE, INSP | doc-or-claim-only |
| 19 | One concept in two types (`solved::Reach`, `Along`) and two decide-for-every routines; the door's `Admitted` reach is discarded at `certify.rs:2996,3046` and rebuilt through the public `Reach::restated` | BILATERAL | s1+s2 Style (sure), INSP | S1 Style (sure), INSP | contract-API |
| 20 | `Reach::restated` doc says it is for a dual's lifted value; it is called at every scalar | UNILATERAL-A | s3 Style (sure), INSP | not raised (S1 cites `restated` for a different point) | doc-or-claim-only |
| 21 | "States no reach" is spelled `None`, the same as a closed form, so a reach-less searched door reads as exact | BILATERAL | s4 Style (sure), INSP | S2 Style (sure), INSP | contract-API |
| 22 | `solved.rs:71` doc claims a fitted-net entry "returns the same `Admitted`"; none does | UNILATERAL-A | s5 Style (likely), INSP | not raised | doc-or-claim-only |
| 23 | Refusal assertions pass on any error (`face_reading_rows.rs:1014`, `matches!(near, Err(_) | ..)`) | BILATERAL | s6 Style (likely), INSP | S5 Style (likely) + claim 5, INSP | test-gap |
| 24 | Place-level rows hand-state their reach (`Along::stated(0, Some(1e3), ..)`, `2*zero/H`) instead of taking the walk's | UNILATERAL-B | not raised | S5 Style (likely), INSP | test-gap |
| 25 | Ratified `crates/geom-brep/README.md` curve x face paragraph (~1369-1389) is stale; both give the same must-say list; both note it is declared | BILATERAL | s8 Style (sure), INSP | S6 Style (sure), INSP | doc-or-claim-only |
| 26 | `AT_CREASE` is decided twice per crease in `settle` | UNILATERAL-B | not raised | S7 Style (unsure), INSP | code |

Folded, not separate entries: A's "crease row is named 'within its reach' but pins the
inflation" (into 2); B's "`Stored::into_parts` makes the no-parameter-without-reach doc a
convention" and `Proposal::candidate/point/bracket` (into 3; A's claim 2 reads `into_parts` as
surviving, a disagreement inside that entry); B's "no row holds the joined end's off-face answer
against a moved candidate" (into 4); B's doc-honesty items (into 3, 4, 5, 7). A's s7 and B's S4
(`END_REACH`) both conclude no tuned literal: not a defect, not counted.

Notes on judgment calls:
- (a) Entry 2. A's mechanism: the reach is decided at `esc*lever` instead of `zero*lever`, about
  K times too wide, measured on the crease fixture. B's mechanism: with a lever `decide_every`
  never answers Within, so every searched crossing landing on a trim edge or vertex refuses. Both
  locate it at `cross.rs:180`, both call it sound-but-wider-than-stated. Coded as one defect
  ("refused class understated at `decide_every`"); if split, each half would be a unilateral MINOR.
- (b) Entry 4. A never develops the Vertex-branch asymmetry or the mirror-row argument; it lists
  the same site (`face_reading.rs:740: walk_joined`) as one reach-less `Place::decide` reader
  inside m2. Coded BILATERAL because the site and the defect (decides on the candidate with no
  reach) were named; a stricter reading would make it UNILATERAL-B. It is BY-INSPECTION either
  way (B could not build `topo`).

## Tally candidates

Criteria: (a) unilateral and MAJOR, (b) class code / test-gap / contract-API, (c) deduplicated,
(d) demonstrated by execution.

- **Entry 5 (B F2, head CI red and unaccounted): the only candidate, with caveats.** Unilateral-B,
  MAJOR, evidenced by red CI rows. Caveats the tally owner should weigh: the demonstration is the
  CI log of run 47135016522, not re-run; B is "unsure which [reds] are this change's" and main's
  state on those rows is unknown; part of the finding is a claim defect (PR body's roster line);
  A touched one sub-point (entry 6) without asserting the reds as a defect.

Near-misses:
- Entry 1 (A M1): MAJOR, code, DEMONSTRATED, but bilateral: B raised the same defect as NOTE F9.
- Entry 4 (B F1): MAJOR, code, but BY-INSPECTION only, and A listed the same site in m2 (MINOR).
- Entry 7 (B F3): unilateral, code, DEMONSTRATED, but raised as MINOR.
- Entry 2 (A m1): code, DEMONSTRATED by A, but MINOR and bilateral (B F5).
- Entry 16 (B F8): DEMONSTRATED, but NOTE, and a true (loose) bound that A lists as declared.
- Entries 9, 11, 12, 13, 14, 17, 24, 26: unilateral and code/test-gap/contract-API, but MINOR,
  NOTE or Style and BY-INSPECTION.

## Bilateral headline

Both reviews independently find that the PR's central claim is wider than its diff: the composite
reach mechanism holds (each re-ran the same three mutants and saw them killed; each found
`near_end` behaves as declared), but the `Place::decide` / `value()` / `point()` doors still hand
readers the candidate without its reach and the sweep missed those readers (entry 3, MINOR on
both sides), the refused class at `Along::decide_every` is wider than the PR describes (entry 2,
MINOR on both), the spline-face door's reach is not a bound on what its check admits (entry 1;
A demonstrates it as MAJOR, B notes it by inspection), the gate counts fell by matcher blindness
(entry 10), the reach concept is duplicated with a public rebuilding constructor and an ambiguous
`None` (entries 19, 21), and the ratified README paragraph is stale (entry 25). They diverge on
what blocks the merge: A's sole MAJOR is entry 1; B's two MAJORs are the joined-end Vertex branch
(entry 4, which A only lists as a site) and the red CI (entry 5, which A does not raise). Neither
could build or run `topo`.

## Counts

- Total distinct findings: 26
- BILATERAL: 11 (entries 1, 2, 3, 4, 6, 10, 15, 19, 21, 23, 25); severity diverges on 1 and 4
- UNILATERAL-A: 7 (entries 8, 9, 11, 13, 14, 20, 22)
- UNILATERAL-B: 8 (entries 5, 7, 12, 16, 17, 18, 24, 26)
- Tally candidates: 1 (entry 5, with caveats)
