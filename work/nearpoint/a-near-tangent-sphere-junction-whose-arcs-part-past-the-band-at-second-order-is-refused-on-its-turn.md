---
id: a-near-tangent-sphere-junction-whose-arcs-part-past-the-band-at-second-order-is-refused-on-its-turn
kind: issue
title: a sphere loop's junction whose two arcs leave along one ray within the band and part past it at second order is refused on its first-order turn; reading the turn at second order would decide it
status: open
opened: 2026-12-12
priority: P3
cost: M
---



Filed by ONEROUND's sphere-cusp unit (`oneround/sphere-cusp`), on the
orchestrator's ruling: the case stays a typed refusal there and is filed
here.

## What

`geom_brep::props::curved::require_cusps_free` reads each junction of a
sphere loop on two premises at the band:

- `props_sphere_loop_cusp`, DESIGN `[topology.census]`'s number for the
  two arcs (their largest distance over the shorter, beyond what they
  share, read from below);
- `props_sphere_loop_turn`, the first-order angle between the two arcs
  leaving the junction, levered at the shorter arc's reach.

A junction whose census number is definite but whose first-order turn is
in band, or Zero, refuses on the turn. The two arcs leave along one ray
within the band and part past it at second order. The turning that reads
the side is ±π there, and its sign is set by which way they part, which
the first-order angle does not say. The face is legal by the census.

## The body (the sphere-cusp unit's star-polygon fuzz, case 58)

Seed `0xD1`, band (1e-9, 1e-8), unit sphere at the origin. A needle-thin
star polygon of seven small-circle arcs at the north pole (aspect about
1e-6). Each arc runs forward from `t0 = 0` over the span given, about
its axis from its reference direction:

| arc | centre | axis | reference | radius | span |
|---|---|---|---|---|---|
| 0 | (0.008033992369203793, -0.005929252765329384, 9.971148155903677e-5) | (0.8045626141902203, -0.5937838730534888, 0.009985587063218627) | (-0.007420989902096558, 0.0067607643594603355, 0.999949609217459) | 0.9999501432500907 | 1.28335945560191446e-3 |
| 1 | (-0.0327819791042857, 0.024190462925557793, 0.0016625983735424296) | (0.8039724476247547, -0.5932669783470766, -0.04077494160866859) | (0.03266047144377983, -0.02441213056927663, 0.9991683249013344) | 0.9991683537403002 | 6.83574219629573261e-4 |
| 2 | (0.05256397156854997, -0.03879687990955643, 0.0042865438270204255) | (-0.8028502672952418, 0.5925748088686144, -0.06547170532591956) | (-0.053232410439998816, 0.03812775548776658, 0.997853989689981) | 0.9978544265293626 | 1.19724404240832390e-3 |
| 3 | (0.03770383356441455, -0.027823850654656195, 0.002200587516355629) | (-0.8037409729456415, 0.5931271884611302, -0.04691041160114377) | (-0.03759000584263169, 0.028065040366344423, 0.9988990664576609) | 0.9988990998513699 | 8.88848592960098338e-5 |
| 4 | (0.03537833518572536, -0.02610682442311985, 0.0019369436190858089) | (-0.8038569833345149, 0.5931922182047888, -0.0440107101239629) | (-0.0352045146946687, 0.02641415074373278, 0.9990309979102752) | 0.9990310582596736 | 3.25506453596745759e-4 |
| 5 | (0.07939252420016808, -0.05857868344413435, 0.009831284021798016) | (-0.8007083810595976, 0.5907916804219228, -0.09915280553347507) | (-0.07938267967455177, 0.059414855933385795, 0.9950719898892253) | 0.9950722138626725 | 1.05641735793000964e-4 |
| 6 | (0.02588034015538083, -0.019094137697926564, 0.001035447077166252) | (-0.804276466334427, 0.5933834525818027, -0.03217831416819449) | (-0.025430065578252583, 0.019732328725294956, 0.999481839238594) | 0.9994821407850991 | 2.52657556417667953e-4 |

The census numbers at its junctions, each from 4,097 samples per arc
against the other arc, as multiples of the band's escalation `Kε`:

| junction | 0→1 | 1→2 | 2→3 | 3→4 | 4→5 | 5→6 | 6→0 |
|---|---|---|---|---|---|---|---|
| number / Kε | 68300.6 | 3.18 | 8878.7 | 8878.7 | 10512.1 | 10512.1 | 3.34 |

At junctions 1→2 and 6→0 the number is definite, but the first-order turn
times the shorter reach is in band.

## What reads it

`chart_singularity::locate` on base read the south pole's side; the north
pole is on the boundary at that band. Base read it through
`sphere_pole_left`'s rounding-level cusp (`Cusp::Rounding`), which took the
turn's sign against the tangents' rounding. That is the reading the unit
deleted.

On the unit's head, `locate` returns `Side(Banded)` on
`props_sphere_loop_turn`: a typed refusal with `LOOP_SIDE`'s ending.
Props' `sphere_loop` refuses it the same way: the escalation of
`props_sphere_loop_turn`.

## Owed

The turn read at second order where the census number is definite:
which side of one arc the other's farthest point lies on, decided at the
band, giving the turn's sign as ±π.

This is a new reading, weighed by no one yet. In the unit's fuzz it
reached 1 body of 1,500 random star polygons, needle tips only.
