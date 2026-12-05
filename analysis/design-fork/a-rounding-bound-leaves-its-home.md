# Design fork: a rounding bound after it leaves its home

Row `work/oneround/a-rounding-bound-leaves-its-home-as-a-bare-scalar.md` (ONEROUND; P1, H, `design: true`), filed by the review of `oneround/rounded-fields` (PR 8247, merged 2026-12-05): the home's doors hand a bound back as a bare scalar, callers combine it by hand, and `Rounded`'s fields are public.
Protocol `ddd201f411`. Drawn 2026-12-05T07:33Z by the ONEROUND orchestrator.

- arm byte: 164 (below 86 is three designers): **two designers**
- label byte: 7 (even is Opus A, odd is Fable A): **Fable is A; Opus is B**

## Agents

Both dispatched concurrently as subagents of the orchestrator's session, on one problem statement (`problem.md` in the directory of this name), with no candidate answers: the row's closing paragraph names a remedy, and the statement says it is the reviewer's hypothesis and no part of the question. Tree read: `origin/main` at `1dc615c7b9`.

- A: Fable 5.2 (the Agent tool's `fable` model)
- B: Opus 5.5 (the Agent tool's `opus` model)

Agent ids (this session's subagents): A `a9a7f89dbfcc4d90d` (writes `first-1.md`), B `aa7b892905962966e` (writes `first-2.md`). Dispatched together at 07:34Z on 2026-12-05 (the time of the commit that recorded them).

## First reports (both files written at 07:40Z by their mtimes; neither saw the other's)

- A (`A-first.md`, 91 lines; 209,238 tokens, 44 tool uses, 379 s as the harness reports): build no typed bound; nothing at `f64` holds a rounding bound; close the row unbuilt, fold its sites into the re-posing row, retire `rounded-bound-reads.sh` and the `door` reason, two sentences added to "Float rounding"; a fallback under it (a chain shown to need rounding is evaluated at `Interval` from its `f64` inputs). likely. Framing rejected: y. Ratified text challenged: y (two sentences added; the agent-written half of the gate sentence).
- B (`B-first.md`, 76 lines; 170,770 tokens, 40 tool uses, 374 s): retire `Rounded` as a production type outside `geom-core`, no bound algebra; each site re-posed, decided as a pose first, or left to `Interval`; the same gate and reason deleted; one sentence added to "Float rounding". likely. Framing rejected: y. Ratified text challenged: y (one clarifying sentence).

**They agree on the final state at the first report.** Both reject the premise on the same provenance (Ev's comments on PR 6329; DESIGN `[simple.conditioned]`), which I read myself: comments 6572541554, 6572722991, 6579727718, 6579978830. Differences that are not the final state: the sentence's wording (A states it of a bound, B of the module `running` and of code outside `geom-core`); an interim (B: private fields now are cheap; A: they buy nothing on a type owed deletion); and whether a charge may go before its site is re-posed (A: no, that is wrong; B: such a site decides on an ill-conditioned formula at `f64` and `Interval` makes it loud). No reconciliation round: the last is put to Ev as a decision of its own.
