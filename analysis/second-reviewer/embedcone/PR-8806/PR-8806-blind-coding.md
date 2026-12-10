# PR 8806 — blind correspondence coding (rule 6), reports A and B

Coder: subagent configured `opus` (Opus 5.5), dispatched 2026-12-10, shown only `A.md` and `B.md` and the protocol. Blind byte 125 → A = R2, B = R1 (the coder was not told).

Verdicts: A APPROVE-WITH-FIXES (executed: ~12 probe branches, 1e-12 and 1e-6 runs, mesh oracle); B APPROVE-WITH-FIXES (executed: 3 probe branches, side and volume/area oracles, gate log). No MAJOR in either.

BILATERAL:
- X1 conic-carrier guard of `ruled_run` unpinned on the cone — MINOR/MINOR, test-gap, DEM/DEM.
- X2 tour walk deferred with nothing scheduled — A style / B MINOR, claim, INSP/INSP.
- X3 `Form::Row` on focal rows opens more than the census covers — NOTE/NOTE, claim, INSP/INSP (weak match).
- X4 no body-level pin reaches the arm — A claims text / B NOTE, test-gap, DEM/INSP (weak match).
- X5 the PR's probe/mutant runs predate the head — A aside in MINOR 2 / B NOTE, claim (weak match).
- X6 `focal_rows` fixtures near-copy `presentation_rows`' — style/style.
- X7 `chart_regular`'s doc overclaims — style/style, doc.
- X8 old names cited in open rows — style/style, doc.
- X9 stale `work/embed/…` path — style/style, doc.

UNILATERAL, A only: A-M2 MINOR false 1e-12 pin on the split-cone row (test-gap, DEM); A-N3 NOTE 1e-12 verdict moves unreported (claim, DEM); A-N5 NOTE every cone body a narrowing frustum (test-gap, DEM); style: `pinned_red` contains / `STUCK_AT_ONCE` (test-gap), `alone_run` doc, a docstring's false 1e-12 claim (DEM), wrap width.
UNILATERAL, B only: B-M2 MINOR absolute side/rectangle unpinned (test-gap, INSP); B-N6 NOTE wound read arc gets a reading, no presentation (code, DEM); style: `is_enclosed_only` doc, `Pieces` doc, `Form::Row` lists, silent `if let` twin (test-gap), `ruled_run` doc, flap in the slow set (test-gap), surface condition in a kind membership (contract-API).

Tally (rule 6 (a)–(d)): NONE — no MAJOR raised. Unilateral MINORs recorded one each way: A-M2 (DEM), B-M2 (INSP).
