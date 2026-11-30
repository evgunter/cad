## For Ev

Read `gv-B-round5.md` as my position, with this addendum replacing its Q1, its T2, T3 and T6 variants, and its T4b. My round-6 addendum is superseded by this one.

**Q1. The preference first, then written order (likely).** I would hold this against both others. Two tests.
- *A reader exists* (read in the tree, not run). The at-rest check that every finished body passes looks at pairs of faces of one solid that share no edge, and it skips a pair on one record and reads a pair on two (`census::sweep_same_solid_tangent_lines`). For two parallel cylinders it can refuse where their axes stand in the undecided band (`geom_brep::tangent_locus`, `CensusEscalated`). A bore whose two segments end on two records within ε of each other is such a pair. So with the peg listed first, written order alone can turn a body that builds into one that fails its own finish, and the preference cannot. "No body builds under one rule and refuses under the other", which I called sure, is likely false at that gate.
- *Your own words.* The ruling PR 6511 cites is on PR 5780, not 5838: "the principle here is basically 'well it's arbitrary and here are a bunch of bad ways to choose' and not 'yeah we definitely need to keep the first one' … i do think taking one carrier is simpler and fine". On PR 4323 you objected to hiding an arbitrariness "we originally noticed by observing order dependence", and added "it may be that we can't avoid arbitrariness, but then there's no good reason to hide it either". Where the preference fires, the choice is not arbitrary and the result is the same in both orders. Where it does not fire, written order decides, in the open.
- *What stays true:* the preference is kept for a reason you were not given on PR 6511. If you still prefer written order alone, it is sound for every body except those the first test names.

**T6.** The preference variant, signed: "(the first, by a fixed rule that reads keys and then the written order, that holds every face moved onto it: values only rule a description out, and between two that hold the rule chooses)". The other variant is the right wording if you rule for written order alone.

**T2, T3.** The second variants. I sign both T3 amendments, which were mine: "and a member's own records in its face order" after the members' list order, and "between two that hold, the act's order chooses".

**T4b, amended.** Two things in the merged candidate are wrong.
- "Reads each pair over its two faces first" is the reading over a ball of both faces that the rule replaces.
- It runs two different cases together. A *pair* no record holds is the ordinary case of two faces on different surfaces, and must not refuse. A *set* no record holds refuses (T1). "Apart" for a pair then means every candidate is ruled out by a definite reading. Today an apart pair goes to the distinct-carrier lane and an in-band pair is left for the stage that meets it; that is right and stays.
> Its glue door reads each pair of faces by `[topo.one-record.kept]`: each face that would move, with the faces that move with it, is read against the candidate record, over that face. A pair no record holds is not one carrier: where every candidate is ruled out by a definite reading it goes to the distinct-carrier lane, and where one is ruled out only by an undecided reading the stage that meets the pair refuses it, with the coincidence decision's own lever. The pairs a record holds chain into sets of faces, and the door picks each set's kept record by the same rule; a set no record holds refuses the operation.

- *The last sentence:* it goes whole. Sets share no face, so no token meets a face an earlier token moved. Ending it at "…the record it was left on" keeps a true sentence about a case that no longer occurs; I would not hold out over it.

## For the orchestrator

- **The census reader, and a wider defect to probe.** Any glue that leaves one solid's surface on two records within ε exposes that pair to the same sweep, today as well, since PR 6511 lets an unread face keep its record. The preference removes the exposure where a record that splits nothing holds; it does not remove it where both records are worn elsewhere. Worth a run: a bore of two angular segments, a peg whose cylinder is offset 1.5ε with radius 1.0ε larger, peg first. Planes are not exposed: the sweep takes plane×cylinder and cylinder×cylinder pairs only (`tangent_locus_kinds`).
- **Read this round, read-only:** Ev's comments on PRs 5780 and 4323. Nothing was run.
