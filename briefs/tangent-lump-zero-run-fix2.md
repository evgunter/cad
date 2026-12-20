# PR 9565: fix pass 2 (after the zero-run delta review)

The delta review reported NOT MERGEABLE. Probes are on
`heldrecords/review-zero-run-delta-probes` (04b1fb207). Do these on
`heldrecords/tangent-lump-shared-run`, then push and report.

## Must fix
- **M1.** The new predicate `tangent_bound_side_of_locus`
  (`sectors.rs` ~1374) has no door prefix and is not in
  `crates/topo/tests/recourse_roster.rs` EXCEPTIONS. This makes the
  slow-set row
  `recourse_roster::every_decided_name_has_its_door_and_every_site_is_read`
  red, so main's nightly would go red.
  - Give the predicate the door prefix its decider belongs to, or add
    it to the roster's exceptions with a reason. Prefer the prefix if
    one door owns the decision.
  - Check `edit_refusal_recourse`'s predicate→recourse map too.
  - Run both rows, and the whole topo slow-set roster/recourse rows,
    with the default profile.
- **m3.** The line-cone membership must really DROP an abstaining
  sheet. Today `recl.rs` ~1888 `continue`s, but
  `Cone::reads_given_departed` (`link.rs` ~2380) still reads that sheet
  by its first-order plane and can use it as a parity reference. Drop
  it from the cone's sheet set for that bound, so nothing reads it.
  If that cannot be done cleanly, say why. At least make the error for
  an abstained sheet name the abstention, not "decided it off".
- **m4.** `tangent_lump` (`sectors.rs` ~1127) returns
  `ClassificationInvariant` when its single touch abstains. That is the
  "every touch abstains" check at the wrong level: the lump has only
  one face, and the neighbouring cell may decide. Make it the marked
  interim: hold On with the interim doc sentence, and list the lump in
  the interim row `a-zero-run-bound-holds-on-…`. Keep the
  all-abstain `ClassificationInvariant` only where every cell of the
  other body is in hand. Fold the two abstention counters (the lump's
  `Cell` and the membership's `mut`) into one rule or helper (style
  Q7), if the lump keeps one.

## Rows and text
- **m1.** File an open heldrecords row for the oblique bound levered
  short at the bare run: a bound at angle θ reads κ·sin²θ·run²/2,
  while the region both faces hold reaches run/|sin θ| along it.
  - It is introduced by this PR and can refuse (typed) a pose the door
    glued.
  - Cite the review probe
    `review_probe_an_oblique_bound_is_levered_short_at_the_bare_run`.
  - Remedy: the per-bound arm, min(own face's first exit along d,
    other face's first exit along d), as Ev's tier 3′ text now states.
- **m2.** Rewrite the PR body below "Decided: Question 1" (leave that
  section alone) to match the code:
  - the abstain behaviour;
  - the NoLength split;
  - the per-side arm;
  - the rows filed;
  - the new verdict diff, on 8cc106cee or later, vs its merge base.
  Do not claim rows are closed; the orchestrator closes them.
  Give the tangent-lump row a dated section for this pass, and fix its
  stale "§levered at the shared run" text.
- **Docs:**
  - `contact_verify::SecondArm::LocusOnly` (~331): false for N.
  - `shared_run.rs` module doc (~9): name `shared_run_by_side` and the
    per-side arm.
  - `TouchSide::FirstOrder`: say what side_read does with Abstains
    (~3464), as distinct from the descent.

## Should fix (style)
- **`NoLength` lives in geom-brep, but only topo mints it.** Move it
  to where it is produced, or have geom-brep produce it. Then
  `SharedRun`'s doc should list it.
- **`GluedRun { pair, sides: Option<_> }`.** Make it an enum, so the
  impossible `Arm`-without-sides and `NoLength`→`Unread` arms vanish,
  if this stays small.
- **Tests:**
  - a geom-brep unit row for `shared_run_by_side`;
  - promote the review probe `review_probe_a_bound_reads_its_own_sides_run`
    to a pin, since nothing else catches an Along/Against swap.
- **The lean decided at the bound's own reach (~1372).** This is a new
  refusal source no row exercises. Either pin a pose that reaches it or
  record it in the oblique row as a stand-in of the same class.

## Evidence
Run the per-test diff on the final head against its merge base:
- topo, editor-core and sweep at default ε;
- topo and editor-core at 1e-12;
- plus the default-profile runs of the roster rows above, and
  `no_body_at_the_crossing_rims_is_told_it_crosses` once in release if
  debug is too slow.

Report built→refused and refused→built, and the gate state. The known
red is topo `offer_rows::every_withdrawn_tolerance_stays_withdrawn`
(main red, green's row).
