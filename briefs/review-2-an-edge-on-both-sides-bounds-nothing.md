# Second review: PR 11362, after its rule changed

Tier: **single, full**, on the delta. The first review
(`briefs/reports/review-pr-11362.md`; read it, there is no blinding between the two) found sound bodies
refused that main builds. The mend replaces the rule, so what was read then does not cover it. An
error one way refuses sound bodies; an error the other way passes a turned face in silence.

- Frozen head `60db10ae3f158e3e97f7943ae087ba16a49be385`; the main merged into it is `91434c7c61b`, and that
  is your base. The delta of the mend is `0252e8c8b01` and `60db10ae3f1`.
- Fix brief: `fix-an-edge-on-both-sides-bounds-nothing.md`. Code: `PolePasses`, `face_side`, `chains_side`,
  `one_outline` in `crates/topo/src/spline_trim.rs`, and `NoSide::of` in `validate.rs`.
- The lane says of itself: two corrected `topo` rows had not run at this head, `told` has no row yet, the
  body's table is "to come". It is finishing those beside you, on the same machine.

## Claims to falsify

1. **The table on `face_side` is right.** Derive it yourself before you read its argument: how the
   loops wind round the face and round the rest, under either bit, for `up` and `down` corners, with a tie at
   a pole, a pole inside the face, and several cycles. Mind a pass that leaves by the edge it came
   by, and an edge on both sides whose end is at a pole that a cycle passes too.
2. **`k = 2` is no worse than main.** The lane says that a turned face passes where all that it leaves of
   the sphere is too thin to hold a clear point. Build that: a ball with two corners at each pole
   whose rest is slivers of 1 to 1000 ε, turned. What does the head say, what does main say, and does
   another check name the body? How thin is too thin, in ε, and does it grow with the ball or with the
   number of edges? Where the head passes one that main refuses, that is a MAJOR.
3. **The lone cycle with a corner within ε of a pole** (the lane's own gap, by reading): build one, turned,
   by the public doors where you can. Does anything pass the whole of `validate_geometric`?
4. **What main builds builds here**, with its volume: k of 1, 2 and 3 at each pole, unequal numbers,
   with holes on and off the seam and none, notches and unions at the poles, on balls, and spheroids for
   what is said of them. The lane counts with the first reviewer's generator; write scenes of another kind.
5. **`one_outline` is asked where it should be**: whenever no pole is inside, whatever `k`. Is a sound face
   with `k ≥ 2` and several cycles ever refused by it? Is it ever skipped on a turned one that nothing else names?
6. **The guards that went** (`wound != owed`, both poles inside, their arms) are covered by the strip
   check and the points. Put each case back that they were for, and see what names it now.
7. **The spheroid row that changed** (`CurvedSenseInverted` where it was refused by kind): is the new answer
   right, and is it main's doing?

Mutants of your own: a tie counted as one corner; a pole inside taken as passed; `one_outline` skipped for
`k = 2`; `told` ignored. Style lane on the delta and on the PR body as it stands.

**The machine is shared with two other lanes**: a worktree and target directory of your own
(`/home/user/scalar-ball-review2-target`), `CARGO_INCREMENTAL=0`, every compile through
`local-scripts/with-build-slot.sh`, and the slot given back as soon as the build is done: run probes outside
it, two at a time at most. Report claims 1 to 4 as soon as they are settled if the rest will take long.
