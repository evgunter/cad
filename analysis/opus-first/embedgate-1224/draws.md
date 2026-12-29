# EMBEDGATE: draws of the Opus-first dual review

| PR | letter | byte | arm | drawn (UTC) | protocol | frozen head |
|---|---|---|---|---|---|---|
| 10335 | H | 73 | OF | 2026-12-24 03:21Z | 1a8bbd36424 | c648546403 |
| 10353 | H | 108 | OO | 2026-12-24 03:33Z | 1a8bbd36424 | 58579b9c1d |
| 10376 | H | 181 | OF | 2026-12-24 04:24Z | 1a8bbd36424 | f84992465a; dispatched at 4e4ab8d9dc, with PR 10349 merged in |
| 10395 | H | 132 | OO | 2026-12-24 05:26Z | 1a8bbd36424 | a202aef91d |
| 10411 | H | 251 | OF | 2026-12-24 05:33Z | 1a8bbd36424 | f49d455de9 |
| 10438 | H | 133 | OF | 2026-12-24 06:40Z | 1a8bbd36424 | 9dd9ff839e2 (first drawn at 8bcd6333d9, then 1374f1ebfd; no reviewer saw either) |
| 10399 | H | 42 | OO | 2026-12-24 06:51Z | 1a8bbd36424 | 785ccac4e0 |
| 10452 | H | 191 | OF | 2026-12-24 07:15Z | 1a8bbd36424 | 9034cd1121; dispatched at 861ffab67f, with main merged in |
| 10464 | H | 38 | OO | 2026-12-24 07:50Z | 1a8bbd36424 | 374247ebc2 |
| 10466 | H | 57 | OF | 2026-12-24 07:57Z | 1a8bbd36424 | 7901fd53cc |
| 10468 | H | 45 | OF | 2026-12-24 08:02Z | 1a8bbd36424 | 217c8d4c80 |
| 10524 | H | 82 | OO | 2026-12-24 11:12Z | 1a8bbd36424 | e3995c3746 |
| 10576 | H | 238 | OO | 2026-12-24 14:41Z | 1a8bbd36424 | 2ef08883cb |
| 10518 | H | 123 | OF | 2026-12-24 15:17Z | 1a8bbd36424 | 5296bcd1ff |
| 10600 | H | 173 | OF | 2026-12-24 16:05Z | 1a8bbd36424 | e27668ba94 |
| 10663 | H | 230 | OO | 2026-12-24 16:33Z | 1a8bbd36424 | c18538663f |
| 10640 | H | 254 | OO | 2026-12-24 17:26Z | 1a8bbd36424 | 9e08830618 |
| 10609 | H | 123 | OF | 2026-12-24 18:14Z | 1a8bbd36424 | 8762ea843c |
| 10699 | H | 242 | OO | 2026-12-24 18:43Z | 1a8bbd36424 | dbe6bf1d30 |
| 10803 | H | 235 | OF | 2026-12-24 19:51Z | 1a8bbd36424 | a3ee83e051 |
| 12004 | H | 252 | OO | 2026-12-28 08:48Z | 1a8bbd36424 | 00070fe275 |
| 12006 | H | 132 | OO | 2026-12-28 09:03Z | 1a8bbd36424 | 56ae49ba8b |
| 10475 | H | 53 | OF | 2026-12-28 11:26Z | 1a8bbd36424 | 5c4a54b59a |

PR 10335 had a draw under the reviewer comparison too, but neither of its reviews had started when that concluded, so it was drawn again here.

PR 10335 was withdrawn unreviewed at 2026-12-24 04:20Z (a simpler reading replaces it), so its draw decides nothing and it has no row.

PR 10452 was taken out of the queue unreviewed at 2026-12-24 11:23Z (it waits for another fix). Its draw stands for its new head.

## Drawn, and recording no row

- **10803** (H, byte 235, OF): both reviews were cut off on 2026-12-24 at
  20:33Z and 20:36Z, when the account's usage limit was exhausted, Fable's
  with it, and finished on 2026-12-28. Rule 12 records no row for such a
  unit. The reviews and their blind coding are in `PR-10803/`; the draw
  stands.
- **10452** (H, byte 191, OF): closed unreviewed on 2026-12-28. Main has
  covered what it was for since its draw. No review ran on it.
- **12006** (H, byte 132, OO): both reviews were stopped on 2026-12-28, less
  than an hour in, when PR 11070 was found to hold the same change. The draw
  stands if they are taken up again.
- **12034** (H, byte 56, **OO**): drawn 2026-12-28 14:28Z, frozen head
  623e2139b62, base `embedgate/gate` b8ae9aee7e3. Protocol 1a8bbd36424.
  Concurrent pair: R1 on the host session, R2 on the orchestrator's machine.
- **12038** (H, byte 212, **OO**): drawn 2026-12-28 15:05Z, frozen head
  6e1ab901887, base `main` 8553ed12b5b. Protocol 1a8bbd36424.
  Concurrent pair, both on the host session.
- **12045** (H, byte 170, **OO**): drawn 2026-12-28 18:19Z, frozen head
  52a7b6fbd12, base `main` ac81a5ccb30. Protocol 1a8bbd36424.
  Concurrent pair, both on the host session.
- **12063** (H, byte 168, **OO**): drawn 2026-12-28 20:25Z, frozen head
  466684f5a26, base `main` 5c16c3b0dc6. Protocol 1a8bbd36424.
  Concurrent pair, both on the host session.
- **12067** (H, byte 140, **OO**): drawn 2026-12-28 20:58Z, frozen head
  86d05cb9c5b, base `embedgate/gate` 54a3adb6e54. Protocol 1a8bbd36424.
  Concurrent pair, both on the orchestrator's machine.
- **12071** (H, byte 37, **OF**): drawn 2026-12-28 21:57Z, frozen head
  4ee0b60e78e, base `main` e1d721ded63. Protocol 1a8bbd36424.
  Concurrent pair: R1 on the host session, R2 on the orchestrator's
  machine.
- **12077** (H, byte 73, **OF**): drawn 2026-12-28 22:53Z, frozen head
  2404fc19ae2, base `main` 17b15543f9c. Protocol 1a8bbd36424.
  Concurrent pair: R1 on the host session, R2 on the orchestrator's
  machine.
- **12081** (H, byte 159, **OF**): drawn 2026-12-28 23:17Z, frozen head
  3b9b3c088f9, base `main` 81670a8232d. Protocol 1a8bbd36424.
  Pair on one frozen head: R1 on the host session, R2 on the orchestrator's
  machine as soon as a place there is free.
- **12089** (H, byte 77, **OF**): drawn 2026-12-28 23:57Z, frozen head
  6e9bab4ab7c, base `main` bfff8ab3167. Protocol 1a8bbd36424.
  Pair on one frozen head: R1 on the host session, R2 as soon as a place is
  free.
- **12098** (H, byte 142, **OO**): drawn 2026-12-29 01:30Z, frozen head
  a80bfb2a1fa, base `main` 4c336bbfb19. Protocol 1a8bbd36424.
  Concurrent pair: both on the host session.
- **12092** (H, byte 203, **OF**): drawn 2026-12-29 01:38Z, frozen head
  afc9bffb8ab, base `main` e0aeba9301d. Protocol 1a8bbd36424.
  Pair on one frozen head, each on the orchestrator's machine or the host
  session as places come free.
- **12086** (H, byte 238, **OO**): drawn 2026-12-29 01:59Z, frozen head
  bf14550f241, base `main` 9d6cc2903a0. Protocol 1a8bbd36424.
  Pair on one frozen head, each on the orchestrator's machine or the host
  session as places come free.
- **12099** (H, byte 49, **OF**): drawn 2026-12-29 02:01Z, frozen head
  47591f0819c, base `main` c8dd1fbfa51. Protocol 1a8bbd36424.
  Pair on one frozen head, each on the orchestrator's machine or the host
  session as places come free.
- **12106** (H, byte 243, **OF**): drawn 2026-12-29 02:40Z, frozen head
  a063734ec87, base `embedgate/gate` cba753801f6. Protocol 1a8bbd36424.
  Pair on one frozen head, each on the orchestrator's machine or the host
  session as places come free.
- **12100** (H, byte 66, **OO**): drawn 2026-12-29 02:47Z, frozen head
  c2631d2a699, base `main` 549f255621d. Protocol 1a8bbd36424.
  Pair on one frozen head, each on the orchestrator's machine or the host
  session as places come free.
- **12116** (H, byte 111, **OF**): drawn 2026-12-29 05:13Z, frozen head
  7bdf3262f62, base `main` 2af3eb494f3. Protocol 1a8bbd36424.
  Pair on one frozen head, each on the orchestrator's machine or the host
  session as places come free.
- **12119** (H, byte 216, **OO**): drawn 2026-12-29 05:24Z, frozen head
  221313d2800, base `main` ea95f06cdc6. Protocol 1a8bbd36424.
  Pair on one frozen head, each on the orchestrator's machine or the host
  session as places come free.
- **12086**, note 2026-12-29 05:35Z: no reviewer had started on bf14550f241;
  the head frozen for both is 655a24d7dbc, base `main` a0396423040.
- **12121** (H, byte 0, **OO**): drawn 2026-12-29 05:37Z, frozen head
  2df3ef32def, base `main` 8b010fc84ea. Protocol 1a8bbd36424.
  Pair on one frozen head, each on the orchestrator's machine or the host
  session as places come free.
- PR 12121: both reviews in, coded blind (byte 175, A = R2, B = R1): 10 findings, 4 both, 4 R2 only, 2 R1 only, no MAJOR; demonstrated R2 4 of 8, R1 3 of 6; 2 contradictions, one partial.
- **12164** (H, byte 196, **OO**): drawn 2026-12-29 08:59Z, frozen head
  f199cf7465e, base `main` 021bb188294. Protocol 1a8bbd36424.
  Pair on one frozen head, each on the orchestrator's machine or the host
  session as places come free.
- PR 12086: both reviews in, coded blind (byte 108, A = R1, B = R2): 10 findings, 1 both, 5 R1 only, 4 R2 only, no MAJOR; demonstrated R1 5 of 6, R2 2 of 5; 2 contradictions, one partial.
- **12159** (H, byte 86, **OO**): drawn 2026-12-29 10:21Z, frozen head
  d2ad1544046, base `embedgate/gate` a4e61df7f2b. Protocol 1a8bbd36424.
  Pair on one frozen head, each on the orchestrator's machine or the host
  session as places come free.
- **12167** (H, byte 114, **OO**): drawn 2026-12-29 10:43Z, frozen head
  7efa0bffe80, base `embedgate/gate` a4e61df7f2b. Protocol 1a8bbd36424.
  Pair on one frozen head, each on the orchestrator's machine or the host
  session as places come free.
- PR 12164: both reviews in, coded blind (byte 32, A = R1, B = R2): 13 findings, 3 both, 6 R1 only, 4 R2 only, no MAJOR; demonstrated R1 5 of 8, R2 3 of 6; no contradiction, one apparent difference in a measurement.
- **12202** (H, byte 150, **OO**): drawn 2026-12-29 12:32Z, frozen head 914aa46261d, base `main` 8f7041e281d. Protocol 1a309b8744c. Pair on one frozen head, each on the orchestrator's machine or the host session as places come free.
- PR 12159: both reviews in, coded blind (byte 5, A = R2, B = R1): 10 findings, 5 both, 1 R2 only, 4 R1 only; one MAJOR, R1 only (demonstrated); demonstrated R1 8 of 9, R2 5 of 6; no flat contradiction.
- PR 12167: both reviews in, coded blind (byte 107, A = R2, B = R1): 8 findings, 2 both, 3 R2 only, 3 R1 only, no MAJOR; demonstrated R1 1 of 5, R2 4 of 5; no contradiction.
- **12193** (H, byte 171, **OF**): drawn 2026-12-29 13:10Z, frozen head dc442f3be56, base `main` 5214e997c2. Protocol 1a309b8744c. Pair on one frozen head, both on the orchestrator's machine.
