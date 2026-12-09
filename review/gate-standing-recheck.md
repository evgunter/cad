# Re-check: gate-standing (PR 8269) at `ba441de8ba`

This is the R1 re-check of the lane's answer to
`review/gate-standing-fix.md` (`579b3e941e`): commits `0d907af2a4`
(the blocker) and `ba441de8ba` (the rest). It covers the three items the
orchestrator named, plus a glance at m4. Style lane as before.

## Verdict: NOT MERGEABLE

One blocker, a new one: the re-wording that cleared the at-rest
concision row turned **two other editor-core concision rows red**. Both
are green on main.

## Item 1, the old blocker: FIXED, sure

- **Re-worded at their homes, with nothing carved out:**
  - `merge_faces.rs`;
  - `side_reader.rs`;
  - the shell-role wrapper (`validate.rs`, now "a solid's shells cannot
    be wound: ");
  - `ShellClassifyError::RayInBand`'s payload (`props.rs`);
  - `PcurveMintError::Unminted` (`pcurves/mint.rs`, the `{face:?}` is
    gone).
- `editor-core::all refusal_concision_at_rest::every_at_rest_finding_renders_to_the_standard`
  **passes** on the head, run locally.
- `work/embedcorner/findings-at-rest-whose-words-break-the-concision-standard.md`
  is `status: closed`, `pr: 8269`.
- `finish::standing_tests` passes: all 6 rows, within 156/156 topo rows
  (`test(standing) | merge_faces | side_reader | tied_vertex | edge_join
  | result_refused`).

## The new blocker: two concision rows red, and the reds are the PR's. DEMONSTRATED, sure

- **Head `ba441de8ba`:** `editor-core::all` fails on
  - `refusal_concision_chains::every_admission_admits_a_row_it_is_needed_for`
    ("FILED Split/Finish/Merge merge_coplanar_faces", "FILED_NO_RECOURSE
    Split/Finish/Merge");
  - `refusal_concision_chains::every_node_refusal_renders_within_the_budget`
    ("Split/Finish/Merge no longer needs its admission of
    \"EdgeKey(null)\" (work/cleavetail/split-finish-arms-the-weld-renders-fall-short-of-the-shape-guard.md)").
- I ran both locally. The hosted closure job `148618324154` on this head
  fails on exactly these two.
- **Main `06ad98a850`:** both pass (run locally).
- **Cause:** `0d907af2a4` re-worded the coplanar merge's sentences (the
  stage prefix, the arena key and the missing recourse are gone). The
  admissions in `crates/editor-core/tests/refusal_concision_chains.rs:185`,
  `:220` and `:290`, which excused the old words, now excuse nothing, and
  both rows red on a stale admission by design.
- **Fix:** drop those three admissions, and close
  `work/cleavetail/split-finish-arms-the-weld-renders-fall-short-of-the-shape-guard.md`
  if they were its last. This is good news (the re-wording fixed a
  cleavetail row too), but the PR has to carry it.
  - Note: that row is cleavetail's territory, so closing it is a
    territory touch to log.

## Item 2, m1 and the exact class row: FIXED, with one hole, sure

- `ending_agrees` now compares the ending's class with the class the
  standing's own `Refusal::recourse` names (`standing_ends`), class for
  class.
- **My m1 mutant** (`WrapTipUndecided` and `ChartSingularityUndecided` →
  `Ok(Refusal::Limit)`) **reds the row**: 4 disagree.
- A second mutant, the poisoned arms of `SliverDihedral` forced back to
  `Limit`, also reds it (4 disagree). So m2's class is guarded too.
- **`ROW_TWO_WITH_A_LEVER` is mostly honest:**
  - Each entry carries its reason.
  - An entry excuses only `ending == Lever && standing == Limit`.
  - An entry that excuses nothing reds (`"… excuses no sample: drop
    it"`).
  - The entries are the row-2 lanes I listed in m2's third bullet, which
    I had called defensible.
- **The hole (MINOR, DEMONSTRATED):** the entry `"TiedVertexUnread"`
  matches the whole family by name segment, so it excuses any tie that
  ends in a lever and stands `Limit`.
  - Its reason covers `CurveAlike` and `Narrow(Zero)`.
  - **Mutant:** `TiedVertexUnread`'s poisoned-margin arm (words: the
    move and the unreadable note; standing `InBand` on the head) forced
    to `Limit`.
  - The row stays silent on `TiedVertexUnread/MarginDiag`. It shows up
    in no disagreement, while the same mutation on `SliverDihedral`
    reds.
  - So the list hides exactly the class m2 named, for the tie family.
  - The samples for the tie's causes are all named `TiedVertexUnread`
    with no cause segment, which is why the pattern cannot be narrower.
    Naming them by cause would let the entry name `CurveAlike` and
    `Narrow(Zero)` alone.

## Item 3, m2: FIXED, and nothing moves outside the gate, sure

- **The post-pass is gone.** `ValidationError::refusal` now returns the
  match directly, and the head doc says once that a margin which could
  not be read stands as its arm's ending reads.
- **`KeptBoundaryOffFace`** stands as
  `End::lever(EDGE_ON_FACES_LEVER).standing(rest)`.
  - `UnsupportedConfiguration` and `PeriodClosure` now stand `Limit`;
    their new words end "not yet".
- **Leaf reach.** `Shows::standing` (geom-core) is reached only through
  `SizedDecision::standing` / `sign_certain_standing`. `LeverOnly::standing`
  (geom-brep) is reached only through `End::standing`. I traced every
  caller of `End::standing` and of the payloads' `standing()` built on
  it (`IncidenceRead::standing`, `PcurveCertifyError::standing`,
  `CertifyError::standing`, `SsiError::end`, the `GRAZE` text arm).
  They are:
  - the at-rest classifiers in `validate.rs`;
  - `TieRefused::refusal`, called only from `ValidationError::refusal`;
  - `JoinUndecided::at_rest_refusal` (`edge_join.rs:310`), called only
    from `ValidationError::refusal`.
- **No ladder's `refusal()` reads them.**
  - `ChartRegionError::refusal`, `ContainError::refusal`,
    `PropsError::refusal`, `chart_singularity::Unread::refusal` and the
    `NormalAbort` standings each keep their own table.
  - `Kept::of` still keeps an invalid margin `Blocked` in a climb.
- The geom-core / geom-brep standing, recourse and ending rows pass,
  bar one main red (below).

## m4: HOLDS, sure

- `NotFinished::refusal` now offers a tolerance only where every
  remaining finding, `Unsettled` included, offers one. A margin beside
  the kernel's limit therefore stands `InBand` (the move), in either
  order.
- The row `a_margin_beside_a_finding_at_the_kernels_limit_offers_no_tolerance`
  pins it both ways, and pins `Unsettled` alone. It passes.
- The doc's argument (loosening widens the band the margin sits in) is
  sound.

## Other reds on the head

- **Hosted `test (kernel)`** (`148619347553`): only main's two:
  `bisector_nodes::the_near_node_poses_at_the_witness_band` and
  `square_search` (seed `0x4767758683b91a06`).
- **`geom-brep::all recourse_roster::every_decided_name_is_read`** reds
  locally: "a site names the const `WALL_FRAME`, not declared a carrier:
  `curve_face/carrier_distance.rs`".
  - It also reds on main `06ad98a850` (run there).
  - The PR touches neither that file nor the roster.
  - It is not this PR's, but it is a main red outside the two you listed.

## Blockers

1. `refusal_concision_chains::every_admission_admits_a_row_it_is_needed_for`
   and `refusal_concision_chains::every_node_refusal_renders_within_the_budget`
   are red on the head and green on main, made stale by the merge
   re-wording. Drop the three admissions, and close the cleavetail row if
   they were its last.

**NOT MERGEABLE.** Blocker: the two stale-admission concision reds
above. Non-blocking: the family-wide `"TiedVertexUnread"` entry in
`ROW_TWO_WITH_A_LEVER` (MINOR).
