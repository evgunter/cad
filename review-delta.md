**Verdict: mergeable once D1 to D3 are fixed or filed and their sentences put right. Both MAJORs are fixed; I found no new silent answer.**

Delta review of PR 10460 at `e8609419cb`: the fix pass since `4dfd31b648`. All of it was run on that head.

## Open: all loud, none a wrong answer

- **D1, MINOR, sure: m4 is half fixed.** A chart image certifies 0.9 ε off at any ratio, but the *edge* does not:
  `Wall::distances` (`elliptic_wall.rs:73`) still scales a miss across the short axis by the long one. A rim 0.9 ε off refuses at 3 : 1,
  0.3 ε at 30 : 1, 0.001 ε at 1000 : 1, as before. The PR says it certifies; its new row asks for images only, never an edge.
- **D2, MINOR, sure: valid flat ovals clear of each other refuse.** `elliptic_walls_locus` reads them undecided, and `locus.rs:455`
  keeps no `Pending`, so the faces' extents never settle it as they do for round walls. At ε 1e-9 a void refused at sampled gaps up to
  15 nm at 1.4 : 1, 30 nm at 3 : 1, 100 nm at 10 and 30 : 1, 1 µm at 100 : 1 and 10 µm at 1000 : 1. Round builds at 15 nm. No row.
- **D3, MINOR, sure: two oval arcs joined smoothly do not import.** All 16 S-curve bodies refuse ("a section lane against a plane
  alone"): `pair_section` turns the pair away before `tangent` asks the new arm. The importgate row (lines 17 to 19) now says that
  import builds it. Two tangent arcs extruded at a lean are this body, so the next unit's would not round-trip.
- **D4, NOTE, sure.** `tangent_locus`'s CONTRACT puts each carrier wholly on one side of the other and forbids a new arm that does not
  restate it. Ovals can touch along one ruling and cross along others; the arm returns the touch and drops the crossing. The
  Boolean's roster hides it today, so it belongs on that row.

Bodies for D2 and D3, each with its round twin, are in `review-delta/`.

## 1. The first findings

M1, M2, m1, m3, m5 fixed; m2 for a flat side (D3); m4 half (D1). My rows are green, and the first round's voids, bores and plugs answer as
their round twins. **Faults planted again, one at a time: P3 to P8, P10, P11, P14, P17 to P21, P23, P24, all 16 red**, P17 and P18 apart.
P12's site is gone. P15 and P16, planted at their two callers, stay green; both now read one `developable`, which has a row, and losing it only
refuses more. Seven more, against the fix pass itself, are all red.

## 2. The quiet sites

24 drawn at random (seed 10460) from my own wider list of 297; 20 were live surface sites, read in the code. **None answers wrongly for an oval wall.**
Among them: `verdict:511`, `join:2607`, `node:163`, `reduce:4222`, `census:7591`, `:9561`, `in_plane:211`, `chart_region:3201`, `one_record:1301`,
`replace_face:2669`, `strut:139`, `pair_section:2064`, `crossing:84`, `within_band:285`, `mesh/join:333`, `reach:1413`, `entities:2560`.
The grouping is enough to trust for this merge. "`None` that its caller refuses on" holds only while the Boolean's roster does, so the unit that
opens the roster owes that group one line per site.

## 3. The new geometry

- **Tangent ovals:** 118 bodies at each of ε 1e-6, 1e-9, 1.37e-12, by my own tangency oracle: inside and out, any place and turn, to
  1000 : 1. **No touch passed**, though the flattest refuse as unread. Whole carriers that touch where the faces do not all build.
- **Further meetings:** 96 plugs with a curved wall in bores to 12 : 1, against dense sampling. All 48 that go through refuse; all 48 that
  stay in finish. A wall that ends inside meets the bore at most twice more, so I did not reach a third.
- **`turned_to` cannot take ellipses that differ by more than it says**: whatever turn it picks, the pair encloses a true turn of the
  built one. Rims off by 20 and 1000 ε in size, turn or place all refuse; exact ones import.
- **`toward_foot`, `own_radial`:** a wrong foot only lengthens the miss. Rulings and moved rims 12 to 1e4 ε off, to 1000 : 1, never certify.
- **`touching_ruling` is not at this head**; I read `tangent` in `build.rs` instead.

## 4 and 5. New refusals, and what is taken as it is

97 well-formed slots, rounded boxes, waves, tubes and grids, round and oval: every round and flat one builds. The ovals that do not are D3.
I did not run main's binary beside it. Cones and splines at P2: agreed, it is old and rarer. The poking cavity at P1: agreed.

Not done: suites. **Not reviewed:** `chart_region::seam_gate`, `line_on_quadric_carrier`, `offset_axial::surface_residual`; Interval and Dual on the new arms.
