---
id: paths-refusals-short-of-the-shape-guard
kind: issue
title: paths: refusals the viewer draws that state no recourse, by the shape guard's census
status: open
opened: 2026-09-29
priority: P2
cost: M
---

(CHROME `refusal-residue`, from the shape guard's zero-recourse check.)

## What

`test_utils::refusal::problems` now flags a refusal that states no
recourse: no `Recourse:`, no "There is no way through" in either case,
and none of the shared unlabelled repairs (`BARE_RECOURSES`). The
standard (`work/chrome/error-and-check-text-overflows-its-region.md`,
"The standard a refusal is rewritten to") says the recourse is the
part never to drop, and where there is no way through the sentence
says so.

These rows, raised through `PathError` (`crates/profile/src/path.rs`), `ProfileError` (`crates/profile/src/validate.rs`) and `StructureRefusal` (`crates/profile/src/structure.rs`), render with none. Each is admitted
by exact id, under the comment naming this file:

- `crates/editor-core/tests/refusal_concision_chains.rs`, `FILED_NO_RECOURSE`:
  its feature-tree rows.
- `crates/viewer/tests/refusal_concision_edits.rs`, `FILED_NO_RECOURSE`:
  its status-line rows.

Families: `Edit/ProfileProgramRefused`, `Profile`, `ProfileReplay`.

## Labels the shape guard reads as stage prefixes

The guard now reads a clause of any length, in any case, after `. ` and
`, ` as well; these rows open a clause with a label and are admitted
row by row in `refusal_concision_chains.rs`'s `FILED`:

- `ProfileReplay/Path/CircleSplitCount`: `circle_split needs between 2
  and 4294967295 arcs:` — a function name and `u32::MAX` on screen.
- `ProfileReplay/Path/SeamRetrimsArcFirstSide`: Rust syntax on screen,
  `fillet_arc(r, Center { c, winding, p: Start })`.
- `Profile/TangentialContact`: `tangential contact between loop 0
  segment 1 and loop 0 segment 3:`.
- `Profile/RayCastingExhausted`: `containment of loop 1 in loop 0:`.

## Repair shape

Rewrite each arm at its source to the standard: add the recourse the
raise site supports, or say "There is no way through" where none
exists (`geom_core::KERNEL_DEFECT_ENDING` and its siblings for a
kernel defect). Read the raise sites first: a recourse is a claim.
Then drop the row's entry. The lists carry a must-fire check
(`every_admission_admits_a_row_it_is_needed_for`, and the same check
in the edit and at-rest suites), so an entry left behind after the fix
goes red.

## A predicate's name on screen (CHROME fix pass, PR 3457)

A predicate's static name is routing: `geom_core::IndeterminatePayload`
no longer renders it, and every escalation now says in words what was
being decided (`test_utils::refusal::subjectless_escalations`). These
sites still put a name in the sentence; each wants the decision in
words, with the name left to `Debug`:

- `crates/profile/src/path.rs`, the stored-form fillet arms: "…
  ('{predicate}' classifies …)" (two arms).
- `ProfileError::Escalated` and `PathError::Escalated`'s fall-through
  now open with what the decision decides, from
  `validate::decision_subject`: one plain clause per name, for every
  name the crate decides except the fillet constructor's gates (routed
  to sentences of their own). `recourse_roster::every_decided_name_has_a_subject_or_a_sentence`
  holds that against `src`, so a name decided later without words goes
  red there. A name from outside the crate reads `geom_core::UNNAMED_DECISION`,
  which the shape guard reads as no subject.

## Escalations that offer a declaration the door cannot take (CHROME triage)

(From the triage in `work/chrome/escalations-forwarded-whole-are-untriaged-for-a-declarations-object.md`.)

- `StructureRefusalKind::Indeterminate` (`crates/profile/src/structure.rs`
  near :685, `Display` near :830) renders
  "{decision} cannot be re-verified at this scalar: {source}. The
  structure stays unconfirmed; narrow the parameter box and try again".
  That is the whole `Indeterminate` (ending in `COINCIDENCE_RECOURSE`)
  followed by a second lever of its own. The viewer reaches it as
  `NodeErrorKind::ProfileLaneReplay` (`crates/editor-core/src/eval/mod.rs`
  near :2069). A lane re-verification takes no declaration, and the
  lever the arm already names (narrowing the box) is the one to route
  in place of the menu.

For this program's judgement, not listed as a defect:
`ProfileError::Escalated` (`crates/profile/src/validate.rs` near
:1090) and `PathError::Escalated`'s fall-through arm
(`crates/profile/src/path.rs` near :2011) forward the menu whole for
every name in `validate::SHARED_CLAUSE_ONLY`. A profile's one
declaration is a tangent joint (`ProfileLoop::tangent_joints`). So the
declare lever is real for the junction and carrier names, and the
near-tangency note says how to pull it. It has no object for names
such as `loop_orientation`, `canonical_order_x`, `ray_side` or
`path_arc_bulge`. The list's doc says each listed name's levers are
"exactly the three" the menu names; for those, the first lever is not
one.

## After stage 4 G (`tangent-joints-are-derived`)

A profile stores no declaration now: `ProfileLoop::tangent_joints` is
gone, a tangent joint is constructed (`.tangent()`, the fillet, the
continuations, `.cusp()`) or decided Zero at validation and recorded,
and `UndeclaredTangency` is retired. The near-tangency site note
(`validate.rs`, `ProfileError::Escalated`'s `Display`) now names the
construct lever. The `SHARED_CLAUSE_ONLY` observation above stands: the
menu's declare lever has no object for those names, and now has none
for the junction and carrier names either.

## Re-homed at PATHS's close (2026-10-21)

Moved from `work/paths/` to PROFILEREST (`work/profilerest/`) when PATHS closed. PATHS's live rows went to four programs opened at this close and cut along the priority seam (PROFILE, PROFILEREST, PROFILETAIL, PROFILEPROSE; `docs/doc-ledger/paths-leaves-the-tracker.md`). The item's id, content and history are unchanged.

## A corner reason with no row (ROUND, 2026-11-06)

Found by the sweep in `round/corner-behind-names-its-recourse`, which
gave both anchor windows (`CornerWindow`) a recourse. One
`CornerReason` arm still names no lever:
`NoTangentCircle(NoCornerReason::NoCornerSideCandidate)`
(`crates/profile/src/path.rs`, `CornerReason::lever`), so a pair whose
only refused corner carries it renders "every tangent circle of that
radius touches a side past this corner" and stops. It has no census
row because it has no known producer (`NoCornerReason`'s own doc,
`crates/profile/src/validate.rs`; the hunt in
`crates/profile/tests/enclose_refusal_r2_probes.rs`,
`p6_hunt_a_surviving_no_corner_side_candidate_witness`), so a recourse
written for it cannot be checked by following it. Owed: the lever its
raise site supports (`crates/profile/src/sugar.rs`, the
`NoCornerSideCandidate` raise), or "There is no way through" if none.

Moved from PROFILEREST to PROFILE on 2026-11-20, by `git mv`, when PROFILEREST merged into PROFILE: PROFILEREST held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one PROFILE carries.

## Two labels gone (2026-12-25, `smooth/recourses`)

`ProfileReplay/Path/CircleSplitCount` and
`ProfileReplay/Path/SeamRetrimsArcFirstSide` open with no label and spell no
call, and their `FILED` entries are dropped.
