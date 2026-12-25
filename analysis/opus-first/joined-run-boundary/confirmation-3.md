# B at `e3768aff4`, PR 10816, against its merge base `a87933804`

**CONFIRMED.** No finding. B1 and B2 are mended, and I could not break the local question at ε 1e-6, 1e-9 or 1.37e-12.

**The earlier poses, at the three ε**
- **B1:** all 18 dives near a side are stale and none is finished. So are the edge that comes up through the top from outside, and the older dives, pierces and "two runs, then down".
- **B2:** all 234 operations of the thin-plate family again. None is lost against main at any ε, and 12, 12 and 20 are gained (1e-9, 1e-6, 1.37e-12).
- **True records:** those that lift off, leave over a side, or pass under a plate's far arm are held, but for two poses that refuse in band.
- **Rows:** the eight rows in `planar_lane_rows.rs` on records, returning runs, bars and ridges are green at the three ε.

**What a local question could newly get wrong**
- **A side passed around the deciding place, and an edge that ends there.** I moved the depth at which the ridge passes the side, or ends over the face, from 0.5ε above the plane to 20ε beneath, at sines from 1e-7 to 0.1 (at 1e-6, from 1e-5). The answers follow the claim: held to 0.95ε beneath, in band from 1.5 to 9.95ε, stale from 10.05ε on, 10.5, 10.95 and 11.05 included. One case refuses in band beside that: 4ε of run, too short to tell. At 1.37e-12 the sine of 0.1 was not swept, since my fixture failed there.
- **Notches, two notches, thin walls, corners, and stretches up to the face's size.** Random edges against plane geometry: on the plane at one end or through it, up or down, sines up to 0.3, faces from tens of ε wide to 0.4 m.

| ε | poses | dives (stale / in band / held) | true rests over 10.5ε (held / in band / stale) |
|---|---|---|---|
| 1e-9 | 15,997 | 5,401 / not split out / 0 | 1,593 / 713 / 0 |
| 1e-6 | 15,997 | 5,215 / not split out / 0 | 928 / 785 / 0 |
| 1.37e-12 | 8,779 | 3,350 / not split out / 0 | 1,660 / 500 / 0 |

  No record was held whose run misses the face. The rest are stale with too short a run in the face, or refuse in band.
- **An edge that curves:** I could not pose one that leaves the plane, comes back and dives. My bars have plane walls, and an edge between two of them is straight. The new reading takes straight edges only. A straight ridge stated as a cubic takes the other path and answers in six poses (dives, a pierce, a lift-off, a side, the whole edge) as main does. So this case is not shown, but nothing in the pass reaches it.

**Bars at 1e-9 against main:** 11,260 operations (your set at seed 3 near 60, and my notch and slot families). 1,488 right on both, 548 gained, 0 lost, 0 wrong.

**What I ran:** builds of this head and of its merge base, each with only my probe files added. No full suites, slow set, `clippy`, or other batteries. At 1.37e-12 nearly half of the random poses failed in my own fixture, so that row is thinner. The probe is `rv7_dive.rs` on `splice/review2-10816-narrow-rows` (`46901cc10`).

Started 15:35 UTC, ended 16:00 UTC, 2026-12-25. Tokens, from my own transcript, summed a few minutes before the end: 12,378 output, 21,983 cache writes, 3,058,750 cache reads, 13 uncached input.
