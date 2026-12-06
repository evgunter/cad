constructed-loop NOTE. Nothing pushed; head frozen at df0b47cde1, checkout clean, nothing running.

(a) Bit-for-bit dump, base cbbb0e2af8 vs head. A throwaway module (identical file on both trees, never committed, removed from both) validated each fixture through ConstructedProfile at the witness tol. For every validated segment it wrote start, end and SegmentKind with its director or radials, in Debug (f64 Debug round-trips exactly and keeps the sign of zero; Interval prints both bounds the same way). Fixtures:
- the 15 ARC_VERBS at f64, each at q−h, q and q+h;
- the 15 verbs at Interval point boxes;
- a rectangle, an oblique hop → tangent arc → hop chain, and a clockwise hop/bulge chain.
Result: 233 lines, byte-identical. That is 232 validated segments (142 lines with their director, 90 arcs with their radials) plus 1 refusal (Interval "fillet": Escalated, CanonicalOrderX), identical on both trees.
A first pass at ±1e-6·h boxes escalated unguided on 13 of 15 verbs (SegmentPair); those refusals were identical too but prove little, so I used point boxes. Not covered: Sym lanes, and guided validation.

(b) PR 8365 (origin/boxfinish/arc-turn @ 3330b4844c) against my head, by `git merge-tree --write-tree`: ONE content conflict, in crates/sweep/src/swept.rs's copied-carrier test row.
- 8365 changes `turn: Sign::Negative` to `turn: ArcSweep::Cw`; my head changes `radials: [start, end]` to `radials` (the pair is taken whole off ConstructedSegment::Arc).
- Resolution: `turn: ArcSweep::Cw, radials,`.
- path.rs, seg.rs, validate.rs, loft.rs and interval_lane.rs auto-merge.
- In a throwaway worktree with its own fresh target dir, the resolved merge passes `cargo check --workspace --all-targets --all-features` with zero errors or warnings, so nothing beyond the textual conflict. Worktree and target removed.
Holding.
