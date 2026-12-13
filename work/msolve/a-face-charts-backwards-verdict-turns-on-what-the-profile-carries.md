---
id: a-face-charts-backwards-verdict-turns-on-what-the-profile-carries
kind: issue
title: A face chart's backwards verdict on an empty profile is decided over another arm than once it carries a loop
status: open
opened: 2026-12-13
priority: P3
refs: [8981]
---


Found by the FULL review of PR 8981 (ux/viewport), which lands an empty
profile on a face from the viewer's profile-on-a-face form and lets the
author draw loops into it afterwards. Judged by reading; no probe was run.

**What happens.** A face chart's pole verdict refuses
`FaceChartBackwards` where the face's turn lies within the band about the
half-turn pole, and that band is `k·band.zero()/arm` wide in angle
(`mate::value` test
`a_selected_charts_pole_band_is_levered_at_the_session_boxs_reach`: it
refuses at seven zero-thresholds over the arm and selects at fourteen).
The arm is `Arm::of(reach + Σ|slides|, face distance)` (`mate::solve::arm_of`),
and `reach` is what the profile carries (`eval::wire::wire_profile` passes
`eval::anchor::loops_reach`, which reads an empty profile as `0`). So the
same face, orientation and slides get a band whose width depends on the
loops:

- **Off the origin** (`FaceChart::decided`): an empty profile is decided
  over `Σ|slides| + f`, the shortest arm it will ever have. A loop of reach
  `r` widens it to `r + Σ|slides| + f`, narrowing the band, so drawing a
  loop can un-refuse an orientation the empty profile was told was
  backwards. With the test's numbers (`f = 5`, no slides), a face tilted
  `1.4·band.zero()` off `−z` refuses empty (`7` zero-thresholds over `5`)
  and places with a loop of reach `5` (`14` over `10`).
- **Through the origin, no slides**: the arm decides nothing, so
  `FaceChart::mint` falls to `FaceChart::select`, over the session box's
  reach (`selection_reach`), the longest arm there is. A loop's carriage
  (`MintedChart::carries`) is decided over its own shorter reach, so
  drawing a loop can newly refuse an orientation the empty profile took.

Both stay within the rounding band about the half-turn pole: only a face
whose normal is within a few zero-thresholds over the arm of the frame's
`−z` falls in the sliver. A face exactly anti-parallel refuses either way.

**Owed.** A ruling on which arm an empty profile's verdict is decided
over. Deciding it over the selection's reach in both cases (as a traced
profile's `FaceChart::select` already does in `eval::wire::trace::drawn_in`)
would make the verdict only ever tighten as loops are drawn, never
loosen; deciding nothing for a profile that carries nothing would leave
every verdict to the first loop.

**Done when** the face in the first bullet either refuses or places
whether the profile is empty or carries the loop, or a ruling says why
the two may differ and the `FaceChart::decided` doc says so.
