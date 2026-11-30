## For Ev

**Decision (likely).** Every act that leaves several surface records on one follows one rule: a union of any number of members (two included), the merge's run, and the half revolve.
- Each face that would move, together with the faces joined to it by an edge across which both wear one record, is read against a candidate record, over that face.
- The kept record is the first candidate, in written order, that every such face reads Zero against.
- An undecided reading passes a candidate over. If none holds, the act refuses, the same in every order.
- An n-ary union decides this at its door, before the fold. A fold step carries the decision and reads no carrier.

The defect this fixes: a fold step moves a face onto a record that no verdict ever compared it with. Step k leaves member G on F's record; step k+1 moves H onto F's record on the G–H verdict alone. Two in-band verdicts compose into one nobody read.

**Worked bodies (run on this branch, today's code).**
- **Three slabs with flush tops:** C short and tilted 0.5ε per unit, A level, B level and 100 long. Of four member orders, two build, one ends in a refusal the README calls a kernel defect, and one panics (debug build). Under the rule, A's record holds C and B, so every order builds the same body.
- **A short tilted slab beside a level one L long:** one top face at L = 1, a refusal at L = 15, two top faces at L = 100. Under the rule: one top face at every L.

**Run and not run.** Run on today's code: the slabs, a plate with blocks at ±0.4 and ±0.9 of the band, a three-box chain, three walls through the merge, the slab pair, and one solid with its cylinder on two records. The rule itself is not built: every "builds under the rule" above is worked by hand.

**What you approved that changes.**
- **DESIGN `[coincidence.booleans]`:** "(chosen by a fixed rule that reads keys, never values)", approved on PR 6511 ("this looks good!"). The reason you were given: keeping the first-written operand's record built a peg in a two-segment bore in one operand order and refused it in the other. Under the rule, a record that does not hold is passed over, so the peg builds in both orders. T6 replaces the parenthesis.
- **Your words on PR 5780:** "well it's arbitrary and here are a bunch of bad ways to choose … taking one carrier is simpler and fine". The new rule keeps the choice simple, and values only rule a record out.
- **Ratified text that also changes (all agent-written):**
  - DM4's fold paragraph: approved in passing on PR 4323; your own words there asked for order independence.
  - The pair door's "ball of both faces" extent.
  - `[topo.one-record]`'s census of keys.

**Q1, the candidate order: written order alone.**
- A census preferring a record that is also worn outside the act would keep a member's surface on one record when another member is listed first. No reader is shown to need that.
- It only reorders candidates, so it can be added later without making any body refuse.

**The whole-record clause** (a retired record's other faces read against the kept record, moving if Zero): **a row of its own, not this question.**
- **No need is shown.** The at-rest check that reads two faces of one solid on two records exists in the code. A run could not reach it: every pose with axes in the band was refused earlier by the union itself.
- **It would newly refuse a class that builds today:** a far face of a retired record standing in band of the kept one.
- **It reopens the moved set you ruled on in PR 6511.**
- **Stated as a known gap:** a glue can leave one solid's surface on two records within ε, today as under either rule.

**PR 7140** (unmeasured unless marked run).
- *Refuses today (run), would build:* the plate with blocks at ±0.9, the three-box chain, three bricks 0.6ε apart, three walls merged at 0.7ε per unit, the slab pair at L = 15.
- *Changes shape:*
  - the slab pair at L = 100 (run), from two top faces to one;
  - glues where today's census keeps the second-listed record and the first-listed also holds.
- *Builds today, might refuse:*
  - a set face whose discarded part stands more than the band off the kept record (the door reads whole member faces);
  - a face within a hair of ε, where the door's bound is looser than the write gate.

**Unchecked:**
- curved carriers;
- a given tangency, which moves no face and so meets no write gate;
- the half revolve's closure;
- how a later-listed member's record reaches the first step that needs it;
- whether the step's own output merge reads records the door did not decide.

**Texts.** I sign T1 (with the edge-closure clause and no apart clause), T2 and T3 (written-order variants, both T3 amendments), T4 (replacing the token clause's last sentence), T4b (the compact candidate, bullet's last sentence deleted), T5 (before the turn sentence), and T6.

**Confidence.**
- The defect is the record, not the extent: sure.
- The rule, decided at the door: likely.
- The pair door is bound by it: likely.
- Written order alone: likely, and close.
- The whole-record clause as its own row: likely.
- The texts: likely.

## For the orchestrator

**Rows to file:**
1. The whole-record exposure: one solid's surface on two records within ε, and the at-rest sweep `census::sweep_same_solid_tangent_lines`, starting from the run's probe.
2. The union's carrier-level reads where the face is not: `bool_vertex_face_side` past the joining face, `VertexOnCurvedFace`, `CurvedPierceUnsupported`.
3. The `overlap::place` debug panic.
4. `MemberLineage`'s "a superset is harmless" doc.
5. The half revolve's `moved_closure` read.

**Provenance note:** the "which one is arbitrary" ruling cited on PR 6511 is on PR 5780, not 5838.
