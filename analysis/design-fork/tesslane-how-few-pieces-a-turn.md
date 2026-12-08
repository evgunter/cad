# Design fork: how coarse a round thing gets when δ asks for nothing, and what says so (TESSLANE, `how-few-pieces-a-turn-the-angular-cap-can-allow`, after the angular cap, PR 8683)

- Protocol: `docs/DESIGN-FORK-PROTOCOL.md` at `ddd201f411f`.
- Bytes (`od -An -N2 -tu1 /dev/urandom`, drawn 2026-12-08T01:01Z): **220, 59**.
  - Arm byte 220 (not below 86): TWO designers. Label byte 59, odd: the Fable designer is **A**, the Opus designer is **B**.
- The problem statement: `tesslane-how-few-pieces-a-turn-problem.md` (no candidate cures; pasted whole into both prompts). The designers read a detached checkout of `tesslane/ev-pieces-a-turn` @ `b2b87420578` (main with the cap landed, plus the row's measured section).
- Why it is expected to go to Ev: Ev asked for it ("merging now and then looking to decrease N sounds good!", PR 8683, 2026-12-07), the row carries `design: true`, and the measurement leaves more than one viable answer.
- Pending when dispatched, to be forwarded to both designers alike when they land: the N = 5 `sweep` probe (47951951380) and the tour's counts at N = 4 and 3.
- Designers dispatched concurrently 2026-12-08T01:02Z as background subagents of the orchestrator's session, identical prompts (designer.md by path; the problem pasted whole; the checkout read-only): A = agent a6689669210ebffd4 (harness model `fable`), B = agent a3f907ad223b0dd6a (harness model `opus`). Versions per the session's model list: Fable 5.2, Opus 5.5.
