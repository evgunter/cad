---
id: a-short-arm-straight-pair-passes-tier-3-silently-though-its-sense-is-undecided
kind: issue
title: A short-arm straight pair whose sense the band does not decide passes tier 3 silently (StraightPair's sub-band case), though DESIGN item 3 makes a tie legal only where it is jet-determinate
status: open
opened: 2026-12-12
priority: P2
cost: M
design: true
---


## Finding

Found by the `embedcorner/coincident-tie-to-gate` lane (PR 8844), while it implemented Ev's ruling on PR 8208 (DESIGN `[topology.tiers]` item 3: two edges leaving a vertex along one carrier are a coincidence, not a tie).

Main's `Settled::StraightPair` arm (`crates/topo/src/tied_vertex.rs`) passed two kinds of straight pair silently:
1. **Two lines along one ray.** This is a coincidence, and under the ruling PR 8844 hands it to the at-rest gate.
2. **"On an arm shorter than the band, two straight sides whose sense it does not decide".** These are NOT on one carrier. They read `CurveAlike` only because two straight sides always part at Zero past first order.

PR 8844 keeps case 2's silent pass: no fact, no refusal, nothing handed on. That keeps the PR to the ruling (orchestrator, 2026-12-12, the lane's option (a)).

**The question this row holds.** DESIGN item 3 makes a tied vertex legal only where its tangency is jet-determinate. A pair whose sense the band does not decide is not, yet it passes silently. PR 8208's body records this exception as agent-written and never put to Ev (designer B's reading). The options as the lane saw them:
- keep the pass, and say in DESIGN why it is sound;
- refuse the pair typed (`TiedVertexUnread`, in band), which moves verdicts;
- something the designers find.

**Witness:** `review_blend_k_rk_probes::{a_tilted_sketch_plane_moves_nothing, the_tilt_along_the_short_chord_leaves_every_rim_transverse}`. A rect `2 × f·K·ε` on a tilted sketch plane is extruded by `(ε, 0, K·ε)` at `K = 1.1`; its corners carry edges about `ε` long whose sense the band does not decide. On main the extrude builds and tier 3 passes. Refusing case 2 would refuse it. Refusing it as a coincidence (PR 8844's first build) refused it with 6+ `UnrecordedContact { EdgeEdgeOverlap }`, a wrong finding, since the census reads no overlap of positive length there.

**Next:** a design fork. It goes to designers (`docs/prompts/designer.md`), then to Ev as an `[ev]` PR.
