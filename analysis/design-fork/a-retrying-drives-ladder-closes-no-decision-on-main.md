# Design fork: the identities the retry fixture lost at PR 7686

- program: boxfinish; row `work/boxfinish/a-retrying-drives-ladder-closes-no-decision-on-main.md` ("Mechanism", 2026-12-05)
- protocol: `ddd201f411f` (`git log -1 --format=%h origin/main -- docs/DESIGN-FORK-PROTOCOL.md`)
- drawn 2026-12-05T21:47Z, two `/dev/urandom` bytes: **205** (86 or more: two designers), **145** (odd: Fable is A)
- A: Fable 5.2 (claude-fable-5-2). B: Opus 5.5 (claude-opus-5-5).
- one statement of the problem for both: `probe/briefs/designer-retry-identities.md` on `boxfinish/briefs` (commit recorded below at dispatch)
- whether this fork goes to Ev is not known at dispatch: it is recorded here either way, and is a row of the log only if an `[ev]` PR opens.

## Dispatch

- both dispatched concurrently at 2026-12-05T21:49Z with one brief (`probe/briefs/designer-retry-identities.md` at `5d835967727e` on `boxfinish/briefs`) and identical first prompts (each carries the same one-line pointer correction: the signed-radius designers' rounds are on `boxfinish/fork-radius-reports`)
- A: `session_013QoYWVBHBRSnckKMHt8rsU`, configured `claude-fable-5-2`
- B: `session_013QoYWXoFwWZjtRXAb5x9Sc`, configured `claude-opus-5-5`
- held back from both: the measuring lane's own proposed fixes (in the orchestrator's scratch only); the row's "Mechanism" section carries the measurements without them
- the model each session was served is read from `get_session` when its report is in
