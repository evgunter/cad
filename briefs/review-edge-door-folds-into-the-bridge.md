# Review brief — the edge door folds into the certify bridge (PR 9142)

**PR** 9142, branch `scalar/edge-door-folds-into-the-bridge`, base `3220734c95f080fd2d22d32fe344ef4b3e82ad6c`. The FROZEN HEAD is named in your prompt.
**Row** `work/scalar/the-edge-door-folds-into-the-certify-bridge.md`.
**Implementer brief** `briefs/edge-door-folds-into-the-bridge.md` on branch `scalar/briefs`.
**Ratified text**
- `crates/geom-core/README.md` DL5.3, as ruled on `[ev]` PR 8100: generic construction reaches a certify half through the scalar; a dual holds no certificate; what a certificate measured is read only by certification; never an `Option` a dual answers `None` to.
- `crates/geom-brep/README.md`'s edge-door paragraph, re-worded by this PR. Its before and after are quoted in the PR body.

**Precedents** PR 8168 (the bridge, and tier 3's at-rest row door on it), PR 5689.
**Tier** DUAL, sequential (letter M). You are the first review. Read the whole unit.

## A known failure, to diagnose

Hosted `closure.yml` is red on the frozen head (run 49083079509). The red row is `sweep::all a_boxed_motion_moves_a_finished_body::a_later_finish_of_a_boxed_move_reports_only_undecided_findings`. It panics with "an undecided reading over the box ends in another recourse: an edge's stored curve does not certify against its faces: whether it lies on its face is undecided". The row passes in another PR's closure run on the same base, so the red is this PR's; the author's report missed it.

Say:
- what moved: which door now refuses first, and why;
- whether the new answer is right and the row's expectation should move, or the change regressed. Show the evidence either way.

This is the brief's "the first refusal at a certifying scalar moves" case, or something else.

## Claims to falsify

1. **One derivation.** The private `MintedEdge` is the one source of the read spec, check 2's turn, the `Resolved` surfaces and the canonical description. Find any second `ReadSpec::of`, `resolve_spec`, `decide_turn`, `canonical_of` or `reading_of` left in the certify path or at rest, and any place where the checks re-derive what the mint holds. Include `EdgeCurve::carried` (the isometry map), which the PR says derives again on purpose.
2. **The mint reads nothing that is certification.** The mint runs at every scalar, a dual included. It runs a stated image's sampled incidence read on an analytic chart (`stated_analytic_read`), and commit `2072dbd8` changes which readings of it end the mint.
   - SCALAR's pcurve-door row (`work/scalar/the-pcurve-door-is-two-functions-and-a-dual-holds-no-proposal.md`, item 2) says the incidence read is certification end to end, and that no dual path reaches it.
   - Say whether the mint's sampled read is that read, and so a dual path into certification. Is it a construction's own refusal of an image it cannot build?
   - Say also whether `2072dbd8` lets a dual build an edge on a reading its base would refuse.
3. **A dual runs nothing at rest, and holds no `Option` it answers `None` to.**
   - `EdgeCurve::reattach` at a dual is `Ok(Uncertified)` with no check run.
   - `Certificate<T>` now holds `locus: Option<LocusCertificate<T>>`. Read what its `None` means, and whether any scalar (a dual especially) answers `None` where its base answers `Some`.
4. **The order change moves nothing silently.** Beyond the closure row: at a certifying scalar the mint's refusals now come before the endpoint pins (check 3) and the stated image's bound.
   - Find every reader that matches on a refusal's kind (tests, `pncad-py` tags, recourse rosters, `Display`, `editor-core`).
   - Run `sweep`, `topo` and `editor-core` at the default eps and at 1e-12 where you can, and list every row whose first refusal moved.
5. **The fix in `2072dbd8` is right at a certifying scalar.** "At a certifying scalar the outcome is the base's." Test it on the two cone image rows it names and on any spline net with an in-band sampled read. Also check what the doubled sampled read costs: run a spline-heavy row before and after.
6. **The locus compare lost from `EdgeCurve::stored_differences`** (test support). Name each row that compared loci through it, and say what each now fails to see. Is P3 right for the filed follow-up (`a-copy-out-compare-cannot-read-an-edges-locus-inside-its-held-certificate`)?
7. **Gates and prose.** Check that each of these is right, and that no prose still names a removed function:
   - the bounds-allowlist pin (7 → 9) and its ledger sentence;
   - policy_lane's entry removed;
   - the origin census's door list;
   - the README's re-wording against the code;
   - `Certificate`'s hand-written `Debug`, which "prints as before". Prove it with a digest pin or a print diff.

   The removed functions are `minting_attach`, `minting_reattach`, `EdgeCurve::uncertified`, `certify_carrying`, `locus_certificate` and `AtRestPolicy::attach_edge`.

## Context the PR does not carry

- BOXFINISH's open PR 9108 (`boxfinish/bare-fields`) holds the edge locus as a separate `Option<HeldLocus<T>>` and keeps `certify_carrying`. The orchestrator's call is that 9108 lands first and this PR then merges main, resolving toward the fold. The conflict itself is not a finding. A place where this PR's design cannot carry what 9108 adds (its row record, `SpanTurn`, its copy-out) is one.
- The slow set's red (`topo` `euler::tests::a_fan_mev_rebases_the_plane_x_nurbs_class_…`) is main's own red: `work/green/main-red-the-fan-mev-plane-x-nurbs-row-misses-a-tied-vertex-finding-at-the-default-eps.md`. Confirm the printout matches main's.
