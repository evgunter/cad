# EMBEDCORNER design question: which tier reads the sides of two arcs of one curve tied at a vertex

You are one of two designers.
- Read `docs/prompts/designer.md` in full first. It is binding.
- Your deliverable is a recommendation with its argument, in the shape that file gives, including
  its `For Ev` and `For the orchestrator` sections.
- The options are yours to find.
- **Do not read PR 8189's body or its reviews (`review/arc-overlap-tie.md` on
  `origin/embedcorner/review-arc-overlap-tie`) until your recommendation is formed.** They carry
  candidate answers and a reviewer's lean. The facts you need are restated below.

## The problem

**Validation tiers** (`crates/topo/README.md`; `docs/DESIGN.md`'s `[topology.tiers]`):
- Tier 3 is the local battery. It includes the tied-vertex reading (`crates/topo/src/tied_vertex.rs`):
  at a vertex where two edges leave along one ray, a tie is read by parting, curvature and so on,
  and kept as a fact.
- Tier 3′ is the census. It reads every touch for sides: whose material lies where across a
  coincidence.
- Some doors stop at tier 3. Others run tier 3′ too.

**The ratified sentence.** `crates/topo/README.md`, about line 829, reads: "Tier 3′ reads every
touch for sides, the coincident edges on one piece included."
- It came in with PR 4795, which Ev merged on 2026-10-19. That PR ruled D1, the material deciding
  the edges where more than two sheets meet on a line.
- Changing what that sentence decides is Ev's call.

**Lines today.** Two straight edges leaving a vertex along one ray read `TieRefused::HigherOrder`,
and `settle` passes them as `Settled::StraightPair`. Tier 3 keeps no fact and refuses nothing. The
census reads their overlap and their two material wedges at tier 3′ (`census::ee_collinear_lane`,
`ee_overlap_sides`).
- A door that stops at tier 3 therefore ships a wrong-side pair of coincident lines unread.
- `Body::revert` refuses coincident lines structurally (`RevertError::CoincidentEdges`), so `∖`
  never builds that pair.

**Arcs on main.** Two arcs of one curve tied along one ray also read `HigherOrder`. With no census
lane for them, tier 3 refuses them all: `TiedVertexUnread { HigherOrder }` (PR 8097).
- That refusal also stopped every door, tier-3-only ones included, from shipping a wrong-side
  arc pair.
- It also refuses valid bodies. The witness is a keel-slit cavity
  (`crates/sweep/tests/a_curved_keel_in_the_plane.rs`), which never finishes.

**The unit** (EMBEDCORNER, branch `embedcorner/arc-overlap-tie`, head `d33045a414`):
- Gives the census a curved lane: `census::curved_overlap` → `curved::one_curve_overlap`. Tier 3′
  pass 5′ reads a certified curved overlap's sides with the line overlap's wedge test, at the
  run's meeting point and at each end of the run.
- Makes `∖` refuse coincident arcs before it reverts (`RevertError::CoincidentArcs`).
- Makes tier 3's `settle` read a one-curve tie's two wedges itself (`census::curved_tie`): pass
  if disjoint, refuse with the census's finding if they overlap or cannot be read. Only two arcs
  on two curves keep refusing `HigherOrder`.
- The doors that stop at tier 3 (`Body::revert`, the void door, `validate_geometric`, split) read
  no band, so they cannot read a curve. The unit relies on tier 3's new reading to stop a
  wrong-side tied arc pair at those doors.

**What needs deciding:** for two arcs of one curve tied at a vertex, which tier reads their sides,
and what each door then guarantees about a wrong-side pair.
- The keel cavity is valid and should finish.
- A wrong-side pair of tied arcs, built through any public door, must not be certified, or must be
  shipped unread only on terms Ev has accepted. For lines, the tier-3-only doors already ship such
  a pair unread.
- The tier boundary is ratified text, so name whatever your answer changes in it.

**Also ask:**
- whether lines and arcs should be split between the tiers the same way;
- whether a door that stops at tier 3 owes anything about sides at all;
- what a reading at tier 3 that is not local to the vertex costs. The unit's reading looks at the
  run's meeting point and its far ends.

**A related fact.** An untied curved pinch is built today through `insert_voids` with a reversed
curved pinch: a cylinder under an annulus touching only along one circle, seams 50° apart, so
nothing ties.
- Tier 3 passes it, and only tier 3′ refuses it.
- Whatever you recommend for the tied case, say whether it should treat this one alike.

**Where to look:**
- `crates/topo/src/tied_vertex.rs` (`settle`, `tied_vertex_errors`, the module doc), both on main
  and on the unit's branch.
- `crates/topo/src/census.rs`, `census/curved.rs`, `revert.rs` and `boolean/ops.rs`
  (`no_unjoined_line`), on the branch.
- `crates/topo/README.md`, the tier paragraphs around line 780–860, and `docs/DESIGN.md`'s
  `[topology.tiers]`.
- `work/topo/revert-refuses-coincident-lines-but-reverts-coincident-arcs.md` on the branch.
- Which doors run which tiers: grep for the tier entry points in `crates/topo/src/validate.rs`.

**Mechanics:**
- Use your own session. You may build probes on `embedcorner/design-tied-arc-sides-tier-<a|b>`;
  never merge that branch.
- Foreground rule: never end your turn while a build or test of yours is unfinished. Run any job
  over 600 s `setsid`-detached, and poll it in the foreground.
- Commit your report as `design/tied-arc-sides-tier.md` on your branch and push before you send
  anything. Messages between sessions have been lost this sitting.
- Do not name your model.
