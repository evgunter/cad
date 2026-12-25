---
id: the-default-ladder-has-no-wider-ring-to-try
kind: issue
title: The drive's default retry ladder has no wider ring to try, so an identity over a typed sine and cosine freezes at 256 bits where 384 prove it in the same time
status: closed
opened: 2026-12-25
closed: 2026-12-25
priority: P1
cost: M
pr: 11227
branch: boxfinish/the-default-ladder-has-no-wider-ring-to-try
---

Found on main `99853dd0702` at ε 1e-9. The document: two flush
blocks a metre high, `[0.3, 2.3] × [0.7, 1.7]` and `[0.675, 1.8] × [0.7, 1.7]`,
each profile turned about the origin with its sine `0.29552020666133955` and
cosine `0.955336489125606` typed as numbers and each coordinate written
`x·cos − y·sin` and `x·sin + y·cos`. The outer block's far side, `x = 2.3`, is
boxed at ±1e-3 m, and the two are united.

**What happens.** One leaf does not certify. The first reading open is
`EdgePairPose::StandsApart`, from -8.2e-6 to 1.0e-5 m where it is zero at every
member, then `SpanRead::On` and `MeetRead::Same`. At ±1e-5 the drive takes two
leaves, at ±1e-4 sixteen.

**A wider ring proves it.** With one more attempt after the kept atoms,
`SymRetry::bits` at 384, 512 or 1024, one leaf certifies, in 2.8 s where the
default takes 3.4 s to refuse. The same pair turned by an angle that the document
holds certifies at 256 bits, and so do the four corners under the typed numbers.
With 0.6 and 0.8 typed the far side refuses the same way, and certifies at 1024.

**It is worth far more than that document.** BOXFINISH's certification draws,
1,600 random splits and booleans of prisms over a box
(`boxfinish/probe-section-line-leaf-draws`, never merge), on main `7f737785e56`
with the drive's ladder and one ring attempt after it:

| ring attempt | certify | operations that succeed over the box | processor time |
|---|---|---|---|
| none | 1,350 | 1,378 | 402 s |
| 384 bits | 1,388 | 1,413 | 456 s |
| 1024 bits | 1,462 | 1,478 | 606 s |

None of the first line's is lost in either. Part of the time is for operations
that were refused early before and now run to their end. All 13 draws of
`a-corner-straight-at-every-member-reads-as-wide-as-the-box-at-sector-reflex`
certify at 384, and of the 58 whose first open reading is that one, operations
that fail among them, 27 do at 384 and 44 at 1024 or 2048.

**What is asked for**: a ring attempt at 384 bits or more in
`editor_core::drive::DEFAULT_SYM_RETRY`. A retry is asked only where every
attempt before it declined, so it loses no discharge.

**What it costs is to be measured first.**
`work/sym/coefficient-ring-width-is-not-monotone-in-reach.md` has a retry at 512
bits on three documents of planes and cylinders at about no cost. On documents of
arcs it has only the cap itself raised, which is dear.

**Done** when the document above certifies in one leaf at the drive's defaults,
or the ladder's doc says what the attempt costs and why it is not offered.

## Closed (2026-12-25)

`DEFAULT_SYM_RETRY` asks one attempt at 1024 bits after the kept atoms. The
document above certifies in one leaf at the drive's defaults
(`a_flush_union_turned_by_a_typed_sine_certifies_over_its_far_side`), and 1,462 of
the 1,600 draws certify where 1,350 did, none lost.

**Its price is bounded in two ways.** A rung is asked only where the coefficient
bound stopped its work on the first attempt, and takes every form that the bound
did not stop. The attempt's terms are a sixteenth of the session's, so its dearest
product costs what the first attempt's does. The prices are in the constant's own
doc. 512 bits leaves 46 of the 112 draws gained, and 2048 gains no more.
