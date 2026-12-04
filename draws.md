# GERM model-compare draws (2026-11-22)

Protocol at origin/main: 083ca253dc1 (docs/MODEL-COMPARE-PROTOCOL.md).

## Outage note (rule 12)
Fable usage was exhausted from 2026-11-20 until 2026-11-22 00:40 UTC (the user, in chat). Every GERM unit dispatched in that window ran on Opus 5.5, with no draws, and records NO row: the P0 ellipse fix (PR 7183), sector side (PR 7174), section-class (PR 7171), U1 (PR 7179), U1b (PR 7184), U2 (PR 7209), U3a (PR 7226), U3b (PR 7299), the roster-red fix (PR 7217), and the far-frame re-pose (germ/plane-pose-far-frame, in flight; it stays on Opus as work in flight).

## Draws
| date | unit | letter | tier | arm | byte | model |
|---|---|---|---|---|---|---|
| 2026-11-22 | co-surface-direction-table-and-spiric-plane-door | H | single FULL | implementer | 86 | Opus |
| 2026-11-23 | main-red-axis-normal-snap-refuses-nist-ftc-09 | M | single FULL | implementer | 172 | Opus |
| 2026-11-23 | main-red-axis-normal-snap-refuses-nist-ftc-09 | M | single FULL | reviewer (head 453dbbcc11) | 9 | Fable |
| 2026-11-23 | co-surface-direction-table-and-spiric-plane-door | H | single FULL | reviewer (head f5d7ed9762) | 231 | Fable |
| 2026-11-23 | the-plane-arms-harmonic-amplitude-rounds-at-a-far-centred-conics-reach | M | single FULL | implementer | 98 | Opus |
| 2026-11-23 | the-plane-arms-harmonic-amplitude-rounds-at-a-far-centred-conics-reach | M | single FULL | reviewer (head 6669ee5617) | 34 | Opus |
| 2026-11-23 | a-spiric-plane-near-miss-shift-is-measured-in-the-ovals-plane-not-off-the-cutting-plane | M | single FULL | implementer | 1 | Fable |
| 2026-11-23 | U4a local windows (curve-surface-crossing-has-no-kind-pair-table) | H | dual | implementer | 12 | Opus |
| 2026-11-23 | a-spiric-plane-near-miss-shift-is-measured-in-the-ovals-plane-not-off-the-cutting-plane | M | single FULL | reviewer (head 16a2c76127) | 141 | Fable |
| 2026-11-23 | a-spiric-oval-wholly-inside-the-band-on-one-side-of-the-cutting-plane-reads-as-a-miss | M | single FULL | implementer | 32 | Opus |
| 2026-11-23 | U4a local windows (PR 7577) | H | dual | slot order (head 0293a7a264) | 41 | Fable=R1 Opus=R2 |
| 2026-11-23 | a-spiric-oval-wholly-inside-the-band-on-one-side-of-the-cutting-plane-reads-as-a-miss | M | single FULL | reviewer (head ee17f18819) | 176 | Opus |
| 2026-11-23 | turn-defect-speed-sup-bound-sits-one-ulp-under-an-interval-sample-at-the-ceiling | M | single FULL | implementer | 224 | Opus |
| 2026-11-23 | conic-constructions-from-computed-sizes-unaudited | H | single FULL | implementer | 227 | Fable |
| 2026-11-23 | turn-defect-speed-sup-bound-sits-one-ulp-under-an-interval-sample-at-the-ceiling | M | single FULL | reviewer (head 91b3e0bd0b) | 62 | Opus |
| 2026-11-23 | conic-constructions-from-computed-sizes-unaudited | H | single FULL | reviewer (head ab8dd4aca) | 185 | Fable |

## Fable outage (rule 12), from 2026-11-24 about 00:20 UTC

The reviewer of PR 7658 (`conic-constructions-from-computed-sizes-unaudited`, drawn Fable, byte 185) was stopped mid-review by the Fable usage limit. The limit resets 2026-11-29 14:00 UTC. The orchestrator has asked whether to proceed on Opus or pause. Until the user answers, nothing is dispatched in a Fable agent's place.

The user answered on 2026-11-25: carry on with Opus only, and hold any unusually tricky design work until the reset. Dual reviewers and designers may both be Opus. From then until the Fable reset (2026-11-29 14:00 UTC; the orchestrator resumed 2026-11-30 17:00 UTC), every GERM unit ran on Opus with no draws, and per the precedent above records NO row:
- U4b (PR 7809);
- U4c (PR 7818, in flight);
- the PR 7658 fix pass and its re-review;
- the `[sizes]` spec (PR 7819), S1 (PR 7822) and S2 (in flight);
- the bisector design fork (two Opus designers).

Units drawn before the outage that it interrupted:
- **U4a (PR 7577).** The implementer was Opus (byte 12), with slot order Fable=R1, Opus=R2 (byte 41). Both first-round reviews ran before the outage. R1's confirmation of the fix pass was an Opus stand-in. The row records the first-round pair as drawn and notes the stand-in.
- **conic-constructions (PR 7658).** The implementer was Fable (byte 227). The drawn Fable reviewer (byte 185) was cut off before reporting, and the review was redone on Opus. The fix pass was by an Opus lane. The row records the implementer arm, and the reviewer arm is excluded (substituted).

Opus also hit its weekly limit from 2026-11-27 01:14 to 2026-11-29 14:00 UTC; in-flight lanes stopped and resumed 2026-11-30.

## Draws resume (Fable back), 2026-12-01

| date | unit | letter | tier | arm | byte | model |
|---|---|---|---|---|---|---|
| 2026-12-01 | S3a cylinder-sphere-radius-witness | L | dual | implementer | 149 | Fable |
| 2026-12-01 | S6 fillet-headroom-pass | M | single FULL | implementer | 113 | Fable |
| 2026-12-01 | S6 fillet-headroom-pass (PR 7999) | M | single FULL | reviewer (head 9d2dc73c63) | 54 | Opus |
| 2026-12-01 | S3a cylinder-sphere-radius-witness (PR 7998) | L | dual | slot order (head 32d8091df9) | 204 | Opus=R1 Fable=R2 |
| 2026-12-02 | S3b torus-holds-ring-torus | H | dual | implementer | 242 | Opus |
| 2026-12-02 | S4 cone-half-angle-type | M | single FULL | implementer | 77 | Fable |
| 2026-12-02 | U4d spline arms through cross | H | dual | implementer | 131 | Fable |
| 2026-12-02 | S3b torus-holds-ring-torus (PR 8015) | H | dual | slot order (head 47353d2f43) | 124 | Opus=R1 Fable=R2 |
| 2026-12-02 | S4 cone-half-angle-type (PR 8014) | M | single FULL | reviewer (head 3ddb7f8e45) | 237 | Fable |

## Second Fable outage (rule 12), from 2026-12-02 about 14:02 UTC

The Fable usage limit was hit at about 14:02 UTC. It resets 2026-12-06 at 14:00 UTC. The user's standing answer from the first outage (2026-11-25) is applied: carry on with Opus only, and hold any unusually tricky design work. No draws are taken during the outage. The units in flight are affected as follows:

- **S3b (PR 8015).**
  - The implementer is Opus and is unaffected.
  - R1 (Opus) confirmed the fix head.
  - R2 (Fable, slot byte 124) was cut off mid-confirmation; a base run was green before it stopped. Its confirmation is redone by an Opus stand-in.
  - The row records the first-round pair as drawn and notes the stand-in, as for U4a.
- **S4 (PR 8014).**
  - The implementer (Fable, byte 77) was stopped mid fix pass, with nothing pushed after `e85c52e838`. The fix pass is redone in a fresh Opus session.
  - The row records the implementation arm, and the fix-pass half is excluded under rules 3 and 8.
  - The reviewer (Fable, byte 237) delivered its review before the outage. Its confirmation is an Opus stand-in, noted.
- **U4d (PR 8019).**
  - The implementer (Fable, byte 131) was stopped mid-build, with nothing pushed after `b803b89ea4` (10:23 UTC).
  - The build continues in a fresh Opus session from that head.
  - The implementer arm is unfair from the switch on. The row records what was built on Fable up to `b803b89ea4` and excludes the rest.
  - Its dual review was dispatched during the outage (2026-12-02 19:55 UTC) to two Opus reviewers with no draw, so the reviewer half is not a pairing either. Its row (PR-8019) counts toward neither question.

Units dispatched during this outage, which ran on Opus with no draws and record NO row (rule 12):
- S3c `spindle holds its sheet` (PR 8043): the implementer was dispatched 2026-12-02 16:14 UTC, and its single FULL review 20:50 UTC, both Opus. It merged 2026-12-03 01:32 UTC.
- S5 (branch `germ/sizes-s5`, dual tier): dispatched 2026-12-03 01:33 UTC on Opus. It is in flight and stays on Opus as work in flight.
- S5 (PR 8072): merged 2026-12-03 21:06 UTC; Opus throughout, dual review by two Opus reviewers, no draw. No row.
- S7 `retire-rechecks` (branch `germ/sizes-s7`, dual tier): dispatched 2026-12-03 21:07 UTC on Opus during the outage. The account-wide limit stopped that session at 21:33 UTC with nothing pushed, and it resumed on 2026-12-04 after usage returned. An agent was dispatched during the outage, so it records no row (rule 12). Its review pair is drawn for independence only, with no row.

The outage ended early: usage returned 2026-12-04 (reported about 17:39 UTC). Draws resume with the first new unit dispatched after that.
- S7 review (PR 8230): dual review, R1 Fable and R2 Opus, byte 139. No row (rule 12: the lane was dispatched during the outage).
