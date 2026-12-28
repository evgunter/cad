---
id: a-piece-about-epsilon-thick-that-kisses-another-from-outside-reads-as-sharing
kind: issue
title: A flat piece about ε thick that kisses another from outside reads as sharing material with it
status: open
opened: 2026-12-26
priority: P2
---

Two flat pieces, each an arc and its chord in one plane, touch from outside at a
point of their arcs. They share no material. `face_interiors_meet`
(`crates/topo/src/census.rs`) answers `Ok(true)` with `Facing::Same`, in both
orders.

**Direction.** Every wrong answer found is this one: a pair apart, read as
shared. None is a shared pair read as clear.

**Which pairs.** 8 of 1,948 drawn pairs, and 22 of 7,330 of a longer draw, at
ε 1e-9 (PR 10788, the review's census probe). In all of them one piece is
between 0.66ε and 1.59ε thick, from its chord to its arc. Main gives the same
8 as that PR does.

**What is not known.** The cause: no reading was traced. That the piece's chord
lies in the band all along its own arc is a guess at it. Nor is it settled
whether so thin a piece should build, or should read as anything but unread.

**The 8**, axes in ε, angles in radians. A piece is the arc `middle ± half` of
its ellipse and the chord, the parameter from the major axis. Both ellipses pass
through one point, the first with its outward normal at `touch` along `+v` and
the second with its own along `−v`, for any unit `v` in the plane.

| first | touch | arc | second | touch | arc | thickness, ε |
|---|---|---|---|---|---|---|
| `10736.3 × 3.57316` | 1.571064990792884 | 1.571064990792884 ± 0.6388859110527539 | `115.402 × 115.402` | 1.6908420435335225 | 1.5782956929439 ± 1.0600282379197385 | 0.71 |
| `1.86603e+07 × 3.41458` | 4.712356475208376 | 4.712356475208376 ± 0.6315673682439301 | `4.09071e+07 × 4.09071e+07` | 5.777785898159133 | 5.777653067947223 ± 0.7466981193716695 | 0.66 |
| `2.14957e+06 × 3.11366` | 1.6979122201140961 | 1.6873053681947772 ± 0.6633438162791527 | `2.31598e+08 × 1.33553e+08` | 1.5544752950586203 | 1.5544752950586203 ± 1.6674684663281405 | 0.67 |
| `1.29739e+07 × 3.54763` | 5.117323661911705 | 5.1173145097016715 ± 0.7059844173352943 | `1749.34 × 272.908` | 1.5708250879835166 | 1.5708250879835166 ± 0.8100256456468719 | 0.92 |
| `13.2398 × 5` | 4.840707691736039 | 4.840707691736039 ± 0.6286556253828002 | `1e+09 × 1e+09` | -0.00014449879746464536 | -0.00014450499495210882 ± 0.8345360356599945 | 0.96 |
| `38.7374 × 5` | 1.5695270017110858 | 1.169527001711086 ± 0.6657552424560096 | `1e+09 × 1e+09` | 4.654993708659157 | 4.654993708659157 ± 0.7348812729729056 | 1.16 |
| `41.9438 × 5` | 4.714917730737489 | 5.114917730737489 ± 0.6887528308774838 | `1e+09 × 1e+09` | 3.9237027629530377 | 3.9237027629530377 ± 1.3360914116104554 | 1.24 |
| `20.5974 × 5` | 4.534588140575479 | 4.628221030094655 ± 0.6192274683637669 | `1e+09 × 1e+09` | -0.0034189197302050547 | -0.0034189197302050547 ± 1.6136470822491136 | 0.93 |

**Done when** the 8 read as sharing nothing or are refused, in both orders, and
a row holds them.
