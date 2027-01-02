---
id: three-conics-with-two-crossings-of-a-cone-are-refused-on-the-quartics-odd-part
kind: issue
title: Three conics that cross a cone twice are refused on the quartic's odd part in the band's gap
status: open
opened: 2027-01-02
priority: P3
cost: M
---

Three ellipses a few hundred to two thousand ε long, each with two crossings of a cone, are refused because the quartic's odd part reads in the band's gap (`ConicQuadricRead::Odd`), at 4.0, 5.8 and 8.5 ε. On main before PR 12446 a longer length divided the form, the same part read zero, and both crossings were found. They were first filed with the ladder's slack, and stay refused without it.

- pose 6, ε 1e-06: apex `[-0.380392222777987, 0.04610095744392528, -0.20932488118041426]`, axis `[0.4085231260811976, -0.8151377951715039, -0.4106814219559794]`, half-angle `1.5202057402880707`, centre `[-0.521623629438174, -0.00489636912074999, -0.2677571288744938]`, normal `[-0.21941623451839343, 0.7755495532128031, -0.59192854851003]`, u `[0.945294771587557, 0.01887584146335715, -0.32567084213708575]`, semi-axes `0.0005129324295373816` and `0.0004851954261628491`, arc `(-1.1745243115012156, 2.944232884546271)`;
- pose 8, ε 1e-09: apex `[0.8775219982489681, -0.11110967530259352, -0.4437144942418587]`, axis `[0.04065688026542308, -0.23303810383437149, 0.9716173425008241]`, half-angle `1.4739961923111995`, centre `[0.8754935217810119, -0.11223723680819525, -0.44367071770991284]`, normal `[-0.9337965133387987, 0.003974696763175653, 0.35778243872770443]`, u `[0.15746066580750587, -0.8933408718435547, 0.4208898019877111]`, semi-axes `2.5512872202578134e-06` and `6.000285366466777e-07`, arc `(-1.6013667130866034, 2.207127622716097)`;
- pose 14, ε 1e-09: apex `[-0.06607101241664104, -0.8974778591002215, -0.019258056323314454]`, axis `[0.498879110886676, 0.6906162526179593, -0.5236113294618887]`, half-angle `1.4273764360126966`, centre `[-0.06553557794573632, -0.8968979654235144, -0.01831602827201986]`, normal `[-0.20143111479536585, 0.9781719635390967, 0.05104033442645193]`, u `[0.2156129001164517, 0.09511004539442379, -0.9718359720490097]`, semi-axes `1.7062356802989163e-06` and `9.259895091314689e-07`, arc `(-1.177971867752777, 0.6598834663408368)`.

`zz_replay` on `oneround/cone-lost-poses-never-merge` (`5e6cd21e335`) runs them, as poses 6, 8 and 14 of its list.

**Not known**: whether the ladder needs the odd part's sign here at all. In the gap it may take neither arm, where the walk, which asks no quartic, could answer.

**Done when** each is answered rightly, or the refusal is shown to be one that the band owes, and the three are rows.
