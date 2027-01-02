---
id: a-conic-nearly-on-a-cone-is-refused-on-the-quartic-ladders-slack
kind: issue
title: A conic that nearly lies on a cone is refused on the quartic ladder's slack
status: closed
opened: 2027-01-02
priority: P1
cost: M
closed: 2027-01-02
---

**A conic that all but lies on a cone is refused on the quartic ladder's slack** (`ConicQuadricRead::ConeRootSlack`). Its second harmonic is tiny and definite, so the pose sends it to the ladder, whose slack is charged over the form and is past the band.

**PR 12446 made this meet more cones.** Main's longer length made that harmonic read zero, so the first-harmonic lane placed the roots. The review traced one pose: on a cone within 0.17 rad of flat at ε 1e-9, the length falls from 925 to 2.08, the harmonic reads 8.5e-8 where it read 1.9e-10 on main's length, and the slack is 1.0e-6 m.

**Measured**: a cone's own section, tilted by up to 1e-8 or 1e-6 rad and a hair off in size, radius 1 mm to 10 m, 1,200 draws a cell. Lost is answered on main's length and refused on the lesser, for any reason:

| slope | ε 1e-9: lost / gained | refused | least ε: lost / gained | refused |
|---|---|---|---|---|
| 1 | 0 / 0 | 584 → 584 | 0 / 0 | 411 → 411 |
| 2 | 13 / 14 | 567 → 566 | 9 / 4 | 660 → 665 |
| 6 | 21 / 88 | 606 → 539 | 55 / 53 | 647 → 649 |
| 20 | 74 / 192 | 562 → 444 | 171 / 108 | 580 → 643 |
| 60 | 62 / 239 | 652 → 475 | 271 / 211 | 544 → 604 |

With the in-band arcs answered (`oneround/cone-in-band-arc`), the losses at 1e-9 are 6, 13, 72 and 60 at slopes 2, 6, 20 and 60, all of them this slack, and at the least ε they are as in the table.

At the least ε every loss at slopes 2 to 60 is this slack. At 1e-9 about half of those at slopes 2 and 6 are an arc in the band (`an-arc-in-the-band-of-a-cone-is-refused-where-its-conics-turn-is-not`), and nearly all at 20 and 60 are this.

Two poses:

- slope 6, ε 1.37e-12, a circle: apex `[0.28578218642468123, 0.47957250106775784, -0.19661125342303976]`, axis `[0.29685557592909256, -0.31324287217513885, -0.9020840704010222]`, centre `[0.7078207945180102, 0.03423612712836521, -1.4791012462879538]`, normal `[0.2968557856933928, -0.3132425995879321, -0.902084096026392]`, u `[0.7362066547077875, -0.5265694522370247, 0.4251168939653759]`, radius `8.530181467138503`, arc `(-1.2625896039889928, 2.243623463180999)`, true roots 0.05415 and 3.08744.
- slope 20, ε 1e-9, an ellipse: apex `[-0.8654912295809511, 0.8715012516621601, 0.29011591479793974]`, axis `[0.8882496758809147, 0.21352837643836456, -0.40671629639473017]`, centre `[-0.8019885195432666, 0.8867668137467568, 0.2610389697239759]`, normal `[0.888249687734601, 0.2135279548952374, -0.40671649181910685]`, u `[-0.4586524652061061, 0.3630984490435342, -0.8110471209877645]`, semi-axes `1.4298392624996201` and `1.4298391195156939`, arc `(-2.122863431431232, 2.378445664265924)`, true roots 0.00514 and 3.13645.

The table runs again as `CAD_FUZZ_SEED=0xda08e45a476e735b` on `zz_level`, on `oneround/cone-lost-poses-never-merge` (`5e6cd21e335`), which prints more poses in full, slope 6 and 20 at both ε.

**Three more poses are not explained.** Each is a conic with two crossings that main finds, refused on `ConicQuadricRead::Odd` in the gap, at 4.0, 5.8 and 8.5 ε (poses 6, 8 and 14 of `zz_replay` there). They may be this cause or another.

**Where to start**: whether the roots can be solved as the first harmonic's, moved by the small second one, and each read at its own place, as the torus and the line against a cone are. The slack would then be a root's own residual and not a charge over the form.

**Done when** the table loses nothing to the slack at slopes 2 to 60, the poses above are rows, and the three are explained.

## Closed

The ladder asks nothing of how near a root lies along the conic. The table's refusals of 1,200 at slopes 6 and 20 fall from 531 and 442 to 416 and 339 at 1e-9, and from 649 and 643 to 108 and 116 at the least ε, with nothing lost and no answer wrong. Both poses above are rows (`curve_face::cone_root_rows::a_conic_all_but_on_a_cone_is_answered_at_its_crossings`).

The three poses on `Odd` are another cause, and have their own row: `three-conics-with-two-crossings-of-a-cone-are-refused-on-the-quartics-odd-part`.
