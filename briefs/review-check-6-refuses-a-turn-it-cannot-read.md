# Review: tier 3's check 6 refuses a planar loop whose turn it cannot read

Common brief: `briefs/reviewer-common.md`. Verification follows `docs/prompts/ci-and-merging.md`: run what can tell you something. The frozen head and the PR are in your prompt. Row: `work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin.md`, unit 3, second half. Implementer's brief: `briefs/check-6-refuses-a-turn-it-cannot-read.md`. Text: `docs/DESIGN.md` `[topology.tiers]` ("What it cannot read, it refuses as undecided"), `[topology.operators]` ("Which way a loop turns"). The reader is `crates/topo/src/loop_winding/turn.rs` (PR 10435, on main, already reviewed: not in question here, but for what this PR adds to it).

**In one line.** Check 6 refused only a planar loop whose turn was read and wrong. Now a turn that is not read refuses too, unless the loop is a slit whose touches the at-rest gate asks a record for; so does an edge with no enclosure, and a loop that runs every edge both ways. A dual reads the turn on the values it holds.

## Claims to falsify

1. **No sound body starts to refuse.** This is the one that matters most. The author counted the fast suites, the slow ones and the demos; look outside them. Bodies with thin but sound faces (a face 2.5 to 10ε wide, straight, curved, forked, with a thin tail, with pockets), faces with many edges, large bodies at ε 1e-12, faces with a spiric or a rational spline edge from an operation that ships, imported STEP files. The reader's search is known to miss some clear points (`work/scalar/the-search-for-a-loops-point-misses-pockets-and-moves-with-the-first-edge.md`): can a shipped operation build a face that it misses and that passes on main? Compare base and head on the same bodies.
2. **The slit's exemption lets nothing else through** (`is_slit`). It takes an edge that overlaps another edge of the loop along *any* length in a touch that tier 3 handed on. Find a loop that is not a slit and passes by it: edges that overlap in part and then part, three collinear edges, a thin region beside a slit, a slit whose touch the census hands on for another reason. And is the gate certain to ask a record of every touch that it leans on? Follow one with no record to the gate's refusal.
3. **A curved slit**: what happens to one on main and here.
4. **A dual answers as its `f64` does**, for every carrier, and what it reads is no reading of a tangent. `turn_at_base` is sealed: is its door as narrow as `roles_at_base`'s, and does a dual of a dual, or an interval's dual, go through it right?
5. **The three new findings are in the right class** (`standing`), and each sentence tells a person with the part on the screen what is wrong and what helps. A loop that crosses itself is told as a defect: is it one in every body that gets here? `LoopTurnUncertified` says "not yet": which operation makes such an edge?
6. **`LoopEnclosesNothing` refuses no legal body**: what about a ring that is one strut run out and back, at a scalar and in a state where tier 2 has passed it?
7. **Everything that matched on `LoopRoleInverted`** treats the new findings as it should: the finish, STEP import's verdict, the document's refusal lists, Python's names, the viewer. A `_` arm that swallows one is a finding.
8. **The tetrahedron's row** still pins what it did, now that it is measured with no gate.
9. **The rows pin it.** Mutants: each arm passing in silence; `is_slit` always yes, always no, and by one edge; the dual left unread; the unread turns pushed before the touches are found.

The rest is yours: the style lane, and whatever the diff shows you that this list does not.
