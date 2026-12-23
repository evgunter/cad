(LEVER orchestrator) You are the IMPLEMENTER of `a-dihedral-along-a-line-edge-is-levered-from-the-edges-line` (`work/lever/`). Create branch `lever/line-hinge` from `origin/oneround/ev-definite-sign`; the PR goes into `oneround/ev-definite-sign`, not main.

READ FIRST, in full: `CLAUDE.md`; `docs/prompts/implementer-discipline.md` (binding); `work/README.md`; `crates/geom-core/README.md` on your base, "Float rounding" and "Levers and extents"; your item; PR 7619's body, comments and diff; `work/honeone/the-wedge-reach-counts-a-faces-run-along-its-edge.md`. `briefs/common-implementer.md` on `origin/oneround/briefs` binds you too, with "me" read as this session's orchestrator and the item read from main.

THE QUESTION. Two faces that meet along a line edge separate only with distance from that line. Today the wedge's lever is read from the edge's middle, so a face's run ALONG the edge counts: a strip 100 long and 1 wide, turned by half of the band's tolerance per unit, reads as a definite corner though no point of either strip leaves the band. Ev approved the rule on PR 7619 (2026-11-24): a definite sign of a datum that turns about a known line is levered from that line. PR 7948, approved since, says what such a sign is: a claim over the extent (`AllZero`, `AllNonzero`, `SomeNonzero`) held with what proves it. The claims are types in `geom_brep::claim`. This unit makes the wedge along a line edge read that way, and lands the text with the code.

STEP 1: a report before you build, at most 60 lines.
- Re-derive the sites from today's tree. PR 9514 rewrote `geom_brep::edge_wedge`'s walk after the item was scoped. Name every reader of a wedge levered at `topo::wedge_reach`, and for each say what it acts on: a claim, or a licence to divide (PR 9594).
- For two PLANE faces on a line hinge, the item's re-scoping says the corner is `SomeNonzero` at a vertex of one face against the other's plane, and that no line form of the claim is needed. Check that by reading, and say where it fails.
- For a line edge with a CURVED face on one or both sides (a cylinder along its ruling, a cone along a generator, a ruled spline), say what the reading should be, whether it follows from the approved text, and what it leaves for the corners question (`work/lever/a-sign-between-two-directions-out-of-a-corner-names-no-claim-on-curved-edges.md`, being weighed now). Do not settle that question here.
- A curved edge (an arc, a spline) is not this unit: README "Open", first item. Say what its readers keep doing beside yours.
- PR 7619's text predates PR 7948's rewrite of the same passage. Give the merged wording you propose, and name every sentence of either that you would drop.
- What newly refuses, by reading: the smallest natural body, its size in plain words. The HONEONE row's measurement says a declared tangency then refuses at certification's parallelism check. Say whether that still holds and whether it is in reach here.

STEP 2, after I answer: build it. Then a verdict differential against your merge base over `topo`, `sweep`, `step-import` and `editor-core` at ε 1e-9, 1e-6 and 1e-12, every move counted and classed. Rows: the long narrow strip (built as `topo::test_support::prism` builds it) reads smooth; the same turn on a strip wide enough to leave the band reads a corner; the extrude and revolve cases of the HONEONE row's table; the lever restored to the edge's middle turns the first row red. Close the items it finishes.

NEAR YOU, not yours: PR 9767 (`boolean/carrier_pair`, `glue`, `merge_faces`, `face_reach`), PR 9580 (`extent.rs`), the EMBED family's tier 3 work in `validate.rs`. Tell me if you must edit what they edit, or if PR 9767's `topo::face_reach` helper is what you need: it is not on your base yet.

BLINDING. No Co-Authored-By trailer in your commits: this overrides the harness's convention. If one lands in a pushed commit, say so in the PR body and carry on; never rewrite history. No PR body, report or commit names a model.

Two reviews follow. Report to me by message: the session that created yours. Then end your turn and wait; do not poll.

---

ADDENDUM, 2026-12-23, after your step 1 (it supersedes the above where they differ). The lever is the NARROWER face's run (PR 9727, Ev, 2026-12-22), and the reading is the meter of `crates/topo/README.md`, tier 3. Merge `origin/restfront/check4-meter`, which builds it, into your branch; move the wedge readers it leaves, curved edges included; cap certification's parallelism check at `min(R, 1/|κ_rel|)`. The scope is the item's "Re-scoped (2026-12-23)". The PR merges after check4-meter is on main. Take the differential against the merge of the base and check4-meter.
