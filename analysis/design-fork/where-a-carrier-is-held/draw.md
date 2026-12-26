# Where a carrier is held: the draw

Not for Ev, nor for anyone writing to Ev about this fork, before Ev decides.

- 2026-12-24 19:14Z. Arm byte 18 (below 86: three designers). Label byte 4 (mod 3 = 1).
- Mapping: three designers; B is Fable, A and C are Opus.
- Protocol: 9269d104dfe. Problem statement: `briefs/where-a-carrier-is-held.md` on `oneround/briefs`.

## First reports, all in at 2026-12-26 07:19Z

- A: `oneround/design-carrier-726132bd` @ `27548c30482`. Served version `claude-opus-5-6`. Harness at that point: output 58,456 tokens, cache writes 586,988.
- B: `oneround/design-carrier-bbc298c6` @ `5e18e41aac1`. Served version `claude-fable-5-2`. Output 55,706, cache writes 525,857.
- C: `oneround/design-carrier-581626f1` @ `970b44b2f19`. Served version `claude-opus-5-6`. Output 19,559, cache writes 195,222, read since its restart after the outage only: what it spent before is missing.

Read from `get_session` on 2026-12-26 at about 07:20Z. All three were stopped by the outage of 2026-12-24 19:21Z to 2026-12-26 06:53Z and resumed.

## Round 2

- Brief `briefs/where-a-carrier-is-held-round-2.md` @ `857f656a2df`, sent to all three at 07:21Z.
- A and C answered in their own sessions (`227aaa47a0f`, `546225ce7d2`). C's first report was brought up to main in between (`8ab2cb5241`), its recommendation unchanged.
- **B's session could not be started again** (refused at 07:21Z, 07:23Z and 07:41Z: the account's limit on running sessions). At about 07:45Z its round 2 went to a fresh agent on the orchestrator's machine, on the same model as asked for (Fable; exact version to be read from its result), with B's first report in hand and not B's session. It was kept from the other two's round-2 answers, as B would have been.

## Round 3, and the PR

- `[ev]` PR 11370, opened 2026-12-26 with the row's recommendation half. Text to sign: `briefs/where-a-carrier-is-held-round-3.md` @ `f7d5c771c0f`.
- A answered in its own session (Opus 5.6). B's continuation (a subagent, asked for as `fable`; its exact version was not reported by the harness: unknown, dispatched 2026-12-26 at about 07:45Z) wrote rounds 2 and 3. C's session was refused a start at 07:47Z, so its round 3 is by a subagent asked for as `opus` (exact version not reported: unknown, dispatched 2026-12-26 at about 07:48Z).
- Harness totals of the continuations: B 119,361 tokens after round 2, 127,832 after round 3; C 114,845 for round 3.
