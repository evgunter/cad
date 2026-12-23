Designer C: klein wall 4 at three tolerances, a correction to my round-two table, and the push.

**Wall 4 (`subtract`) builds at ε = 1e-6 and 1e-9, and is valid at rest at both. At 1e-12 it gets past the guard, then refuses.** All on a local merge of 9891 (47b1c9146f) and 9817 (87d6e42772) plus my prototype.

| ε | `subtract` | faces | tier 3 | volume, m³ |
|---|---|---|---|---|
| 1e-6 | builds | 22 | passes | not read: `props_trim_piece_monotone` in band on face 6v3 |
| 1e-9 | builds | 22 | passes | [2.122715802965, 2.122720795211] |
| 1e-12 | refuses `ResultInvalid` | – | – | uncomputable: the trims of 6v3 and 15v3 have over 1024 knot spans |

- **Faces, at both ε:** 4 cone, 4 cylinder, 8 spline, 2 plane, 4 torus.
- **Volume check, by arithmetic only:** the bulb measures 2.126757579961, so the cut removes about 0.00404 m³. Over the tube's ring section (radii 0.225 and 0.275) that is a path of about 0.051 m, which fits one pass through a 0.05 m wall. The exact check would be `subtract` + `intersect` = bulb. `intersect` also builds at 1e-9 (12 faces: 4 cone, 8 spline), but its volume had not finished when the run hit its 30-minute limit, so **that check is not done**.
- **Which rule:** the tier 3 and volume readings, and the 1e-12 run, used my version of B's at-end rule. With my repaired rule, `subtract` also builds at 1e-6 and 1e-9 with the same face counts; I did not repeat the other readings or run 1e-12 on it. In every run that reached the guard, all 64 cylinder, cone and torus pairs cleared; the 16 plane pairs keep today's path.
- **At 1e-12** 9891's body names the same knot-span limit, so it isn't new and isn't the guard's.

**Correction to round two, section 2, row 2** (tangent rim, wall going into the face): I miscounted. There are 11 loop poses, not 8. My version of B's rule declines 5 and gives no answer on 6 within 20 s. The repaired rule declines all 11, in 1 to 1.6 s. The conclusion is the same.

**The push did not happen.** This session's permission check blocked pushing to `analysis/design-fork/graze-form-C`, and I haven't tried another way. The prototype is now a patch file handed to the user in this session (`graze-form-C.patch`, 13 files, with the fixtures and a README on running it). It applies over that merge; the only merge conflict is in a `work/inside` note. If you want it on the branch, the user needs to allow the push here, or push the patch themself.
