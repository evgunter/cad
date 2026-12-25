# Short check of PR 10812's fix pass

Head `60ba0cbfe5`, over the head reviewed, `1bf580fabc`. What PR 10460's
branch carries is left out. **Verdict: nothing in the code blocks. One
condition on the accepted cost is not met, by a few nanometres: see 2.**

## 1. The four MINORs and the surviving fault: all closed

| | How it was asked |
|---|---|
| 1. A slide boxed about zero | builds to ± 1e-10 m at `Sym<Interval>`, as the base did. The product put back turns the new row red |
| 2. The round twins | on circular walls, and asserted to be. `slot_round` less a slab builds |
| 3. TESSLANE's row | says what I measured; the obround meshes from 1e-4 down |
| 4. A shallow vector's words | `SliverRim` and `SliverJoin` say "extrude more steeply" on every shallow body asked |
| The importer's fault | every extruded conic stored elliptic: 6 rows red |

## 2. The cost of reading an equal-axes ellipse as a circle

About 3 000 bodies at each ε, 12 shapes that hold arcs, leaned from 0.1 to
3e4 ε and one in five upright, exported and imported on both heads.

| From, to | 1e-6 | 1e-9 | 1.37e-12 |
|---|---|---|---|
| imported, now ambiguous (rise at most 9.7 ε) | 28 | 169 | 163 |
| **imported, now refused past 10 ε** | 0 | **9** | **11** |
| not built yet, now ambiguous | 0 | 99 | 126 |
| refused, now imports | 1 | 143 | 603 |

- **Bodies past 10 ε do newly refuse.** The bored rounded rectangle (radii 1
  and 0.05), leaned so that its large arcs rise by about 11.5 to 18.5 ε:
  `TierInvalid`, `CensusUnsupported`, "the meeting reading of two edges did
  not settle". It is this rule's doing: with one semi-axis of each equal pair
  moved by one ulp in the file, the same bodies import. The lane's probe
  steps from 5 to 20 ε and passes over it. One more, at 1.37e-12: an arc of
  radius 144 m rising 68 ε, `Adoption`.
- All typed, and still nanometres of lean. IMPORTGATE's table says that from
  4 ε on such a body imports; it wants this window.
- "None at 1e-6" holds of that probe's sizes. The 28 are arcs of radius
  89 m and more.
- **No body is answered wrongly**: every import held its closed-form volume.
- **Every upright body imports**, 0 refused.
- 120 upright depths at each ε, against PR 10460's `e8609419cb`: body,
  volume, STEP text, re-import and shell are the same to the bit, and splits
  end alike.
- Files with round sections read circular. Main reads no extruded surface,
  so there is no reading of main's to compare.

## 3. The delta

Read once: `1bf580fabc..156a747c3` and `8d2f68d74..60ba0cbfe5`.

- **A conflict with main to resolve with care**, in `sliver_text`
  (`sweep/src/swept.rs`). Main (`12c46170c`) now ends a search that ran out
  of work in the kernel's limit and not in the geometry. That arm has to come
  before this lane's `lever`, or a kernel limit tells the user to extrude
  more steeply (sure).
- `merge ref` is red for that and three more conflicts (`on_built.rs`, a gate
  count, an EXCH row), so no gate has run on this head.
- `RigidMotion::leaned_along_u` and `_v`, the `Lean` reading asked only by a
  refusal, and the reworded docs: nothing found.

Not run: what the first report lists, and the fast suites.
