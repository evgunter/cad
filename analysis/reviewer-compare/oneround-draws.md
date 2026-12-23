# ONEROUND's draws

Protocol `a1a39cc344`. Even is Opus, odd is Fable. Each unit's letter and tier were logged in `work/oneround/log.md` before its byte was drawn.

| drawn | unit | PR | letter, tier | byte | arm |
|---|---|---|---|---|---|
| 2026-12-22 23:30Z | the main reds | 9825 | M, single, FULL | 242 | Opus |
| 2026-12-23 00:54Z | the spline tube check | 9842 | M, single, FULL | 77 | Fable |
| 2026-12-23 05:41Z | the dual's role | 9907 | M, single, FULL | 128 | Opus |
| 2026-12-23 09:49Z | the gathered tie (LEVER's) | 10017 | M, single, FULL | 94 | Opus |

Finishing as drawn before this protocol, no row: PRs 9767, 9607, 9599, 9580, 9031.

## Figures kept for the rows

**PR 9842.** Review: served version Fable 5.2 (`last_served_model`, read 2026-12-23 02:52Z); dispatched 00:54:31Z, reported 02:51:29Z; output 96,566 tokens (41,451 thinking), cache write 358,870, cache read 24,164,061, uncached input 1,943; a container restart mid-suite cost it one re-run of the integration binary. Implementation: Opus 5.5; 20:07:39Z to 00:54:01Z (base merge and filing included); output 155,379 (60,774 thinking), cache write 445,032, cache read 60,673,744, uncached input 2,832. Fix-pass figures are the session's totals less these.

**PR 9907.** Review: served version Opus 5.6 (`last_served_model`, read 2026-12-23 06:25Z); dispatched 05:42:35Z, reported 06:24:18Z; output 61,385 tokens, cache write 348,319, cache read 8,354,676, uncached input 3,576. Implementation: Opus 5.6; dispatched 2026-12-22 21:09:28Z, PR and report 05:41:09Z; output 112,278 (22,732 thinking), cache write 622,862, cache read 25,466,226, uncached input 4,105, read at 06:22:19Z, so its planted runs and the matching of main's reds during the review are in it. Fix-pass figures are the session's totals less these (a seed replay on main is in them too).

**PR 9825.** Review and delta read: served version Opus 5.6 (read 2026-12-23 06:18Z); first review dispatched 2026-12-22 23:30:40Z; delta read dispatched 05:31Z, reported 06:18:04Z.

**PR 10017.** Implementation: Opus 5.6 (`last_served_model`, read 2026-12-23 09:49Z); session created 2026-12-22 21:09:31Z, PR and report 2026-12-23 09:48:20Z (step 1's report and its approval, 21:28Z, and container restarts are in it); output 178,154 tokens, cache write 812,328, cache read 33,847,959, uncached input 6,659. Frozen head `fd55b6dd67`. Review dispatched 2026-12-23 09:50:03Z. Fix-pass figures are the session's totals less these.
