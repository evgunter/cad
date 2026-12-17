# EMBEDCORNER: sectors-at-a-vertex (implementer brief, trace then fix)

- **Branch:** `embedcorner/sectors-at-a-vertex`, from `origin/main` (`8bb750d9d5` or later).
- **Common terms:** `briefs/duet-common.md` is binding.
- **Review tier: DUAL, letter M.** A new first-order separator.

**Unit:** `work/embedcorner/two-plane-faces-at-a-vertex-alone-a-corner-sector-against-a-side-through-it-are-parted-by-no-separator.md` (P1, M). Read it whole.
- `rest_nested_strut::a_pinch_apex_meeting_one_vertex_builds_in_either_order` (`crates/sweep/tests/rest_nested_strut.rs`) builds on main and refuses on the gate `Uncertified { 17v3, 18v5, Vertex(35v1), Departure }`, splitting to the depth floor at `first_order`'s last return.
- `17v3` is a two-line corner's sector pair (two pieces, `Zero::Point(XLo, YLo, 35v1)`); `18v5` is one piece, `Zero::Through(YLo, Along { edges: [59v3] }, 35v1)`. The carrier arm, `pieces_parted`, `planes_through`, `cusp`, `notched`, `seamed` part nothing; the re-presentation against `{v}` is skipped because `near.edges` is empty.
- Unread, and the first thing to read: whether the two faces are coplanar at `35v1` (both carriers planes, each unsigned against the other's pieces). If so, a separator of two coplanar sectors at a shared vertex is owed; if not, the carrier arm's unsigned reads are to be traced.

**Read first:** EMBEDCHART's PR 9408 (`parted_at_its_vertex`, `notch_apart`) and PR 9461 (a vertex read on a separator by `ψ` at the presented corner over `|∇ψ|`, decided within ε; Ev's ruling on PR 9439): a plane through V alone may already exist in the shape you need. Do not build a second spelling of one logic; if the separator you need is a case of an existing one, extend that one.

**Witness** (gate-only): the test above, on main merged with `origin/embedgate/gate`, `--profile ci`. A `topo` body row of the shape is owed, so the separator is pinned on main.

**Guards to pin**: every guard your soundness argument rests on, each with a mutant and a red row. Coplanarity, if your argument uses it, is decided on the carriers, never by an angle.
