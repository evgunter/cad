# Design fork: what PR 7926's approved rule leaves unsaid at seven sites

Row `work/oneround/the-one-record-rule-leaves-its-mechanics-at-seven-sites-unsaid.md` (ONEROUND).
Protocol `ddd201f411`. Drawn 2026-12-04T17:48Z by the ONEROUND orchestrator.

- arm byte: 178 (below 86 is three designers): **two designers**
- label byte: 188: **Opus is A; Fable is B**

## Put to Ev

Two `[ev]` PRs, 8220 (the Boolean acts at its door) and 8221 (import keeps by the rule), opened 2026-12-04; one row in `docs/DESIGN-FORK-LOG.md` for both, on PR 8220's branch.

## Tokens and time, as the harness reports them

| | A | B |
|---|---|---|
| first report | 183,678 tokens, 463 s, 39 tool uses | 310,649 tokens, 913 s, 55 tool uses |
| round 1 | 204,531 cumulative, 110 s, 2 tool uses | 354,753 cumulative, 350 s, 7 tool uses |
| round 2 | 223,922 cumulative, 113 s, 3 tool uses | 155,521 as reported for the invocation, 505 s, 21 tool uses |
| round 3 | 241,931 cumulative, 94 s, 3 tool uses | 188,103 as reported, 197 s, 7 tool uses |
| round 4 | 271,245 cumulative, 73 s, 5 tool uses | 216,415 as reported, 133 s, 8 tool uses |
| round 5 | 279,316 cumulative, 22 s, 1 tool use | 229,219 as reported, 222 s, 11 tool uses |
| round 6 | 286,568 cumulative, 40 s, 3 tool uses | 239,286 as reported, 303 s, 16 tool uses |
| round 7 | 301,570 cumulative, 99 s, 6 tool uses | 257,487 as reported, 147 s, 3 tool uses |

B's figure dropped between round 1 and round 2 (354,753 to 155,521): the harness's per-agent figure is not a running total across that boundary, so B's total over the fork is not recoverable from these and is recorded as missing, not summed. A's figures rise monotonically and read as cumulative.

Method note for the row: in rounds 1, 3 and 5 designer A answered in under two minutes with one to three tool uses, taking some claims about the tree from the other report or from the ask; rounds 2, 4 and 6 asked both to check on the tree. Recorded here, not judged.

## Round 7 (2026-12-04, after Ev's answers)

Ev decided PR 8220 and PR 8221's first decision at 19:29Z and 19:32Z, and at 19:40Z asked of the open case: "exports should definitely re-import, but are we sure that this should export if there's some question as to whether it should import?" Both designers were handed Ev's words and the same ask (`round7-ask.md` in the orchestrator's working directory; not handed each other's reply). They met: the body is valid and exports as it is; import keeps both records of an undecided one-locus pair whose faces share no edge; Ev's sentence becomes DESIGN text qualified to "within ε, at the tolerance the body was built at"; export refusing and the build refusing are both rejected. A also named, unrecommended and unsure, import asking the one-surface question only of records whose faces meet. The PR's body was rewritten around the agreed recommendation at 20:07Z and the orchestrator replied to Ev's question there in a comment (20:07Z); Ev has not yet answered. The mapping stays here until Ev decides the case.
