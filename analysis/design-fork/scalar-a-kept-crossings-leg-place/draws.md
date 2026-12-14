# Design fork: a kept crossing's place along a region leg (SCALAR)

- Row: `work/scalar/a-kept-crossings-place-along-a-leg-is-read-at-the-candidate-alone.md` (P1; filed on PR 9176's branch, its finding 5).
- Protocol: `docs/DESIGN-FORK-PROTOCOL.md` at `01b2fbcb3f4`.
- Draws, 2026-12-14T02:44:45Z, two `/dev/urandom` bytes: **3, 224**.
  - First byte 3 < 86: **three designers**.
  - Second byte 224 (not 255), 224 mod 3 = 2: **Fable 5.2 is C**; Opus 5.5 are A and B.
- **Dispatched**, about 02:48Z, concurrently, as local general-purpose agents, with the same statement (`problem.md`, beside this file) and `docs/prompts/designer.md` by path:
  - A: Opus 5.5 (model `opus`), agent `ace6a39109b73d563`;
  - B: Opus 5.5 (model `opus`), agent `ab03b6536d98f3e8d`;
  - C: Fable 5.2 (model `fable`), agent `af4804322acea6575`.
  Each writes to its own directory under `~/.local/share/cad-work/scalar-fork-leg-r1/` and is forbidden the others' directories, `analysis/`, and the lane's item file (which sketches fixes).
- Correction: the dispatch was at about 02:45Z (the clock read 02:46:18Z just after), not 02:48Z.
- **First reports.**
  - C delivered (agent's own write): 161,475 tokens, 24 tool uses, 249 s.
  - A delivered: 248,257 tokens, 45 tool uses, 625 s. The harness refused A's file write ("subagents should return findings as text"), so the orchestrator saved A's report, as returned, to `A/report.md`.
  - B: pending.
  - B delivered: 295,028 tokens, 60 tool uses, 893 s. The harness refused B's file write too; the orchestrator saved B's report, as returned.
- **First reports, compared** (copies in `round-1/`).
  - All three recommend one final state. `CoMeeting` carries a searched crossing's point with its reach. The region path decides the start, the end and the order of crossings on that span, with the reach as DL5.2's allowance (`Crossings::closest` reading spans, as `first_count_as` does). The section side moves onto the same reach, which lets shallow and `Interval` crossings reach the leg. No ratified text changes. All three also name `landings`' window-middle arm as the same class.
  - **Split, one point: the fault class of a straddle.** A: blocked (`CrossingUnread`) past the band on both sides, a graze within the band. B: `InBand`, by `RayFault`'s rule (a reading a tighter ε could decide otherwise is never `Blocked`; a band bracket scales with ε). C: `CrossingUnread`, PR 9176's spelling, flagged as open (steep two-scalar brackets do not narrow with ε; shallow ones do).
  - Further: B says the measured case is no wrong answer (the bracket's other scalar fails `admit_stored`, so it is not a crossing the door could store). That does not change the final state.
- **Round 1** (sent at about 03:00Z by message to each agent, resuming it): each designer was shown the other two first reports and asked what moved it, whether its own earlier argument is answered, and to settle the straddle's class on `RayFault`'s rule. The replies are in `round-2/`.
  - C replied: 182,721 tokens, 2 tool uses, 79 s, as the harness reports the resumed run. **Moved to in band** for every straddle, steep or shallow, on `RayFault`'s doc ("never `Blocked`" for a reading a tighter ε could decide; `Blocked` is "met on definite decisions alone"; `InBand` already names "an enclosure reaching past the band's edge"). Accepts B's measured case as no wrong answer. Nothing needs Ev. Leftover: one bound exactly at an end and the other to one side is a straddle (C) or a graze (A, B as first written); it changes no verdict.
  - A replied: 293,836 tokens, 9 tool uses, 219 s, as the harness reports the resumed run. **Moved to in band**, steep or shallow, on the same doc and DESIGN `[failure.taxonomy]` row 1 ("a straddling `Enclosure` is generally curable"). Dropped its one-end graze: a graze needs both ends at `Zero`, otherwise it is the straddle (`k_stats::straddle`), which meets C on the leftover point. Verified B's measured-case correction (`admit_stored` reads `on_residual` at the candidate). Nothing needs Ev.
  - B: pending.
