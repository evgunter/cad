# LEVER — the plan

An orchestrator holds the track on `lever/orchestrator` (none does yet).
Live state is `work/lever/log.md`'s tail and the item files beside this
plan.

Branch prefix **`lever/`**; away-channel tag `(LEVER orchestrator)`.
Branches cut before 2026-12-22 keep their `oneround/` names.

## Charter

A definite answer over a face or an edge is a claim that something
proves, and a lever is read from the geometry it is used over. The rule
is approved; this track makes the code read it, and shrinks the gates
that pin what does not (`scripts/gates/lever-doors.sh`, the `unsourced`
doors).

ONEROUND opened this track on 2026-12-22 by splitting along its question
(Ev, in chat). It keeps f64 rounding. Its narrative up to that day, this
track's included, is `work/oneround/log.md`: search it by PR number.

## What Ev has approved, and where the text is

The text lands with the code, on **`oneround/ev-definite-sign`, PR
7948's branch**, which is this track's integration branch: units branch
from it and merge into it. It reached main's merge at `b0a400f7a6`.

- **PR 7948**: what a definite sign over an extent is.
- **PR 8214**: the three claims by name, `AllZero`, `AllNonzero`, `SomeNonzero`.
- **PR 8239**: the claims as types in `geom_brep::claim`, minted by two doors.
- **PR 9594**: an arm read as where geometry stands is a claim over the extent; one that only lets a formula divide is a licence held at the quotient's budget. (It answers the scoping's Q2.)
- **PR 9596**: a point decided to lie in a face is known on it, and a refusal says in band or unread.
- **PR 7619** (into main, open on purpose, not `[ev]`): a dihedral along a line edge is levered from the edge's line. It merges with the code of `a-dihedral-along-a-line-edge-is-levered-from-the-edges-line`. Its text predates PR 7948's; the unit merges the two and checks they agree.
- **Ev's standing word (PR 8299):** a class of valid bodies that newly refuses comes to Ev only if it would refuse geometry someone is likely to write naturally.

Landed on the branch: the claim types (PR 9004) and the split's plane
half (PR 9598).

## In flight, run by ONEROUND's orchestrator until this track has its own

| unit | PR, branch | lane | state |
|---|---|---|---|
| the face-pair door (H, dual) | PR 9767, `oneround/face-pair-door` | `session_01EdpJs5JDdy7X3HUV3iyoWy` | fix pass, on `briefs/face-pair-fix-list.md`. Then a delta read by both reviewers, `session_01EdpJs7cdEhuwMjaLgX84mr` and `session_01EdpJs5vBraNwsDcgNXAmbE`. Its reviews were drawn before the current protocol, so it records no row. |
| the spline tube check (M, single) | `oneround/spline-tube-check` | `session_01EdpJs6FhcGb4ACvZGRu8mE` | the audit, which waits for an answer before anything is built (`briefs/spline-tube-check.md`) |
| a gathered cone's tie (M, single) | `oneround/gathered-tie`, off main | `session_01EdpJs8hgN2REk8XygegfSW` | a step-1 report, which waits for an answer (`briefs/gathered-tie.md`) |

The briefs are on `oneround/briefs`, with `briefs/common-implementer.md`,
which a new brief can name.

**Taking over:** message ONEROUND's orchestrator,
`session_01EdpJs4dRmhgaKbdqQzfNmw`. It tells each lane where to report,
says what has moved since this page, and stops acting on these units.

## Order

1. **The hinge**, now: `a-dihedral-along-a-line-edge-is-levered-from-the-edges-line` (P1, H). Its two waits merged on 2026-12-20. Re-scope it on today's `edge_wedge` first, since PR 9514 rewrote the walk it edits.
2. **Two design questions, at once.** Nobody has started either, and four parked P1 rows wait on them.
   - **Corners.** Two directions out of one point, on curved edges: what the lever proves when the far distance from below is no point's stand-off, and which reading a pinch, a cone corner and an overlap corner owe. Rows: `a-curved-edges-definite-sign-…`, `sector-bounds-pack-…`, `the-bound-side-reading-…`, `two-both-bounds-doors-…`. It needs the signed line form that the claim types left out. README "Open", item 1 (what a dihedral along a curved edge holds each face against) is beside it and may be the same question.
   - **A curved wall against the split plane.** Which extent rule (a) reads a curved face over, and what a wall's tangency at a vertex claims. Row: `parallel-face-is-one-type-…`; the unit it gates is the split's other half (U2b).
3. **A section's class** (README "Open", item 2): what it holds its reach against, and which points of it are known. It gates `decide_across`'s callers and step-import's `faces_run`. Not urgent before 2.
4. **The offset doors** (`the-offset-doors-pose-words-claim-more-than-their-arms-prove`), specified by PR 9594.
5. **The ladders' words** (`the-datum-level-verdicts-say-holds-and-differs`): the carrier half lands with the face-pair door; the identity half follows it. PR 9536 of the CIW series is on main, and 9537 and 9538 are open.
6. **The levers' umbrellas**, `unsourced-levers-await-a-source` and `lever-doors-pinned-sites-await-a-geometry-read`: each names sites that a unit above converts. Re-count what is left after 2.

`a-definite-sign-over-a-face-is-levered-past-its-displacement-arm` is the
umbrella over 1 to 5. The parked rows name it, but what holds them is the
design in 2: re-park them on the questions' own rows when those are
filed. The scoping behind this order is
`scoping/definite-sign-2026-12-18.md` on `oneround/dsu-rescope`; its
"waits on" column is out of date where a line above says otherwise.

## Shared with ONEROUND

- `crates/geom-core/README.md`'s "Float rounding". ONEROUND's PR 9580 (the admission floor) and PR 9588 (a chart corner's readings) edit it too. Whichever lands second merges the text.
- `crates/geom-brep/src/extent.rs`. PR 9580 reads a carrier's stored extent there.
- **Nothing at `f64` holds, combines or decides a rounding bound** (Ev, PR 8299). It binds units here as well. No door is added to `geom_core::running`.
- A unit that changes a shared reader runs the slow set of the crates that read it before it merges. The PR gate does not, and five slow-set reds reached main that way.
- **Read Ev's answers from state, not from a time window:** at each check-in, take Ev's newest comment on every open PR of the track, and check that the body or a later comment answers it.
