## For Ev

Read `gv-B-round5.md` as my position, with this addendum. My round-6 and round-7 addenda are superseded.

**Q1. I could not show the evidence I put forward, and without it I go back to written order alone (likely; a matter of taste, and this is my lean).**
- *What I claimed in round 7:* the at-rest check reads two faces of one solid on two records and skips them on one, so a bore left on two records could fail its own finish, in one member order only.
- *What I ran, on today's tree.* One solid whose cylinder surface is on two records: a drum with a notch, and in the notch a small piece of a second drum, joined by a bar, built through today's subtract, intersect and union.
  - Identical records, or axes 0.5ε or 0.7ε apart: it builds and passes its finish.
  - Axes in the undecided band, or radii 0.5ε or more apart, in ten poses: the union itself refuses before any finish (`Escalated` on a vertex against the other cylinder, `Escalated` on a rim, or `CurvedPierceUnsupported`). It reads the other operand's cylinder at vertices and edges its face does not reach.
  - So on today's tree I could not make a two-record solid whose axes stand in the band, and the check I named was never reached. Restating a built solid's second record breaks its edge certificates first, which stops the finish earlier.
- *What that means.* The reader is in the code (sure, by reading). That it ever refuses a body the preference would have built is not shown, and the poses where it would are refused earlier under either rule. My round-7 sentence that "no body builds under one rule and refuses under the other" is likely false is withdrawn: it is unproven either way.
- *The other side's point is right.* Where both records are worn elsewhere, or the preferred one does not hold, the preference splits a record too. If two records of one solid within ε are a hazard, that is the check's to handle under either rule, and a row of its own.
- *Your words* (PR 5780): the choice "is arbitrary", and "taking one carrier is simpler and fine". With no need shown, `[simple.uniform]`, one rule and no special case, decides it for me. The preference only reorders candidates, so it can be added later without making any body refuse.
- *In one line each.* Written order alone: one rule the author can see; a member's surface can end on two records when the other member is listed first. The preference: keeps that surface on one record where a record that splits nothing holds; a second decider, kept for a reason not shown to matter.

**T6, T2, T3.** The written-order variants: T6 as "(the first written that holds every face moved onto it: values rule a description out, and between two that hold the written order chooses)"; T3 with both amendments. If you rule for the preference, its variants are the right words.

**T4b.** Signed as the candidate, and the bullet's last sentence is deleted.

## For the orchestrator

- **The probe** (mine, same place, debug build, `Tol::witness()`): `split <dr> <dx> [dy]` builds the solid; `restate <x0> <y0> <x1> <y1>` restates the second record's axis and runs `test_support::validate_completed`. Built: `split 0 0`, `0 -0.5`, `0 0.2 0.67`, `30 100`. Refused at the last union: `1.0 1.5` (`Coincidence(Rim, Moot)`, 1.0ε, the piece's caps then on the drum's cap planes); `0.9 1.5` and `2.5 3.0` (`VertexOnCurvedFace`, 2.26ε and 5.22ε); `0.5 0.5`, `0.9 -1.5`, `2.5 -3.0`, `0.5 -0.5`, `0 0.453 1.43`, `0 0.906 2.859`, `0 1.51 4.765` (`CurvedPierceUnsupported`). `restate 0.2 0.67` to `0.453 1.43`: two `Pcurve` findings; to `0.906 2.859`: six findings, edge and pcurve certification, no census finding among the four printed.
- **Rows worth filing, neither this question's.** (1) What the at-rest sweep does with two records of one solid within ε, starting from this probe once such a body can be made. (2) The union's carrier-level reads on cylinders where the face is not (`VertexOnCurvedFace`, `CurvedPierceUnsupported`), the curved counterpart of the far-corner read reported in round 1.
- **PR 5780** holds Ev's "arbitrary" comment (2026-10-27); PR 6511's comment cites it as 5838.
