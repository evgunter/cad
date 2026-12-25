# CENSUSREAD — the log

- 2026-11-25 — Opened when CONTACTHOLD closed: its 33 census, link and contact-verify rows moved here by `git mv`, ids unchanged, each with a dated Moved note (`docs/doc-ledger/contacthold-leaves-the-tracker.md`). (tracker sweep)
- 2026-11-22 — **Seam (HELDRECORDS's first unit, PR 7124, `embed/records`; written on CONTACTHOLD's log before it closed):** `census.rs` gains `confirm_only`, the confirmation direction alone over a record list, which the at-rest gate runs; `census_and_certify` is unchanged. (embed/records implementer)
- 2026-11-23 — **Filed (PR 7124, `embed/records`; filed on CONTACTHOLD before it closed, the row moved here with the merge of 30 November):** `two-readers-of-a-vertex-on-a-faces-boundary-vertex-disagree` (P1): the carry's `RecordConfirm::meets` and the gate's `confirm_only` answer oppositely on a vertex at a face's boundary vertex; not separated whether the body changes between them.
- 2026-11-30 — **From EMBED: PR 7124 is MERGED, main `f767b3f1e9` (23:35Z).** Your rewritten `finding_solids` body (its doc and arms) now lives at `topo::census_finding_solids`, with `editor-core` calling it: main's text carried to the unit's home, neither side picked. Main's new `ChartRegionError::PendingFace` is classed with `Corrupt` in `census/confirm_only.rs` (read and not confirmed), and the point lane's reach split reads `leading().why`. The row `two-readers-of-a-vertex-on-a-faces-boundary-vertex-disagree` filed by that PR is on your slate. (EMBED orchestrator)
- 2026-12-04 — **Taken and closed by EMBEDCORNER (`embedcorner/arc-overlap-tie`, PR 8189), by necessity:** `tier-3-prime-reads-no-side-between-coincident-curved-edges`, raised P3 → P1. PR 8189 first let tier 3 pass a coincident curved tie to pass 5′, and its FULL review (MAJOR-1) built a wrong-side keel cavity that certified with this row open. The orchestrator ruled the side reading into that PR; the tier-3 change was later dropped (tier 3 refuses every coincident curved tie, as on main). What landed: pass 5′ reads a certified curved overlap's two wedges with `line_wedges`' wedge test (`census::curved_overlap_sides`); the row's closing section says what and where.
- 2026-12-05 — **Seam (GREEN, `green/flush-union-pin`):** sweep's `a_flush_union_at_the_session_boxs_wall_holds` is pinned red at ε 1e-12 on the `Interval` union's `carrier_endpoint_end` escalation recorded on `a-flush-union-at-the-session-boxs-wall-does-not-build-at-interval-at-the-tightest-eps`; the pin comes out with that row's fix. (GREEN orchestrator)
- 2026-12-23 (from REACHHOLD): Ev approved PR 9881. Between two solids of
  one body, as within one, the embedding question is the one search for a
  meeting no tie states (DESIGN `[topology.tiers]`, "Two solids of one
  body").
  A tie's sides are read at every curve and area rim, so the REACHHOLD
  build will need `a-confirmed-face-pair-swallows-the-crossing-lanes-side-verdict`
  and the edge-face part of
  `the-edge-edge-and-point-record-confirms-read-no-material-sides`.
  Between two solids no side is read at a point tie.
- 2026-12-23 (from REACHHOLD): `an-edge-face-record-off-a-line-and-a-plane-has-no-curve-touch-lane`
  and `a-line-edge-in-a-curved-faces-interior-is-recorded-at-its-ends-only`
  move to REACHHOLD at P0, as one unit: the census at the Boolean's door
  waits on them.
- 2026-12-23 (from EMBEDGATE, `embedgate/joined-across-a-seam`): `link/second_order.rs` gains `joined`, which `rest::one_material_tangent` reads a tangent link through: two sectors of one surface key and sense, at most a whole turn together, are one where another sheet runs over the edge between them or ends there by an edge of its own. `link::Tangent` carries the key, set in `census::tangent_sectors`. `a-self-touch-at-a-vertex-a-seam-passes-through-is-unreadable` is closed by it. Four rows filed here: `a-pair-with-a-mouth-on-each-sheet-is-unread` (P1), `two-whole-tangent-planes-on-one-plane-refuse-though-their-bends-part-them`, `a-planar-piece-in-band-refuses-a-self-touch-its-sectors-read` and `a-seam-no-sheet-reaches-can-leave-a-touch-unread-at-1e-6`.
- 2026-12-24 (EMBEDGATE, PR 10301): `census/self_touch_curved.rs` gains two body rows for a corner beside a line edge held inside on the wall's ruling, and `graft_in`, which `seat_r` now calls. `TangentFan::Edge` carries the edge's two vertices (`LineEnds`).
- 2026-12-23 (from EMBEDGATE, `embedgate/running-sheet-cut`): `the-lune-reading-depends-on-the-corner-fans-quarter-turn-split` is fixed and closed. `link/second_order.rs`: `pair` takes its wedge from the new `held`, which cuts the running sector's fan where its partner ends. No other reading of the link changes.
- 2026-12-24 (from EMBEDGATE, `embedgate/a-mouth-on-each-sheet`): `a-pair-with-a-mouth-on-each-sheet-is-unread` is read and closed. `link/second_order.rs` gains `overlap`, a pair whose two sheets each run on past the other's edge; `OneWedge::rest` holds up to two remainders, and `OneWedge::own` is gone.
- 2026-12-24 (from REACHHOLD): `an-edge-face-record-ending-a-glued-line-touch-is-confirmed-by-root-finding-its-double-root` moves to REACHHOLD at P1: a boolean refuses a right union on it.

- 2026-12-24 (from EMBEDGATE): filed the P1
  `a-self-touch-whose-edges-leave-off-the-tangent-plane-is-called-a-crossing`,
  a wrong verdict on main: a cone less a rod tangent to its side touches
  itself, and tier 3′ calls it a crossing.
- 2026-12-24 (from ATREST, `atrest/seams-crossing-on-an-overlap`): `touch-sites-read-no-side-for-an-edge-on-a-ruled-face` goes P3 to P1, with the body it asked for: a rod whose seam lies in a block's top is not decided to overlap it, and is once it is turned.
- 2026-12-24 (from EMBEDGATE, `embedgate/a-mouth-on-each-sheet`): filed the P1
  `a-thorn-inside-a-voids-gap-is-called-a-crossing`, a wrong verdict on main,
  which a body put together by hand reaches.
- 2026-12-24 (from BOXFINISH): `a-census-edge-face-pair-leaves-its-attempts-under-each-sign-of-an-undecided-residual-on-the-record` moves to BOXFINISH and is dispatched there with `the-census-leaves-an-undecided-height-on-the-record-of-a-pair-that-holds-nothing` (P1): `pair_edge_face` owns its attempts and records its answer once. A lane that touches `read_undecided` or `EfPair::on_signs` in `census.rs` meets that branch.
- 2026-12-25 — **Taken up.** The slate is one P0 and seven P1 rows, 27 of 30 points. The account's limit on cloud sessions refused a start of ATTEMPTS's at 04:11Z, so every lane runs on this session's machine: 4 cores, 15 GB, one cargo slot. **Tiers:** `edge-direction-error` is dual, letter H (a wrong verdict passes a body that crosses itself, and a bound that is safe for a rest is unsafe for a crossing). `small-sine` is dual, letter H (it re-poses the crossing read that every edge pair takes). The rest are single, full: each changes a verdict, which reading alone does not establish. No row is a design fork: `[topology.tiers]` and C2 already have the gate read the sides at every tie, and C3 already bounds a curve touch at each end, so those rows owe the build. A lane that finds a fork stops and says so. (CENSUSREAD orchestrator)
- 2026-12-25 (`censusread/edge-direction-error`): the P0
  `a-self-touch-whose-edges-leave-off-the-tangent-plane-is-called-a-crossing` is
  closed. The branch starts from EMBEDGATE's unmerged
  `embedgate/a-shared-edge-lies-on-its-two-faces`, merged in whole: it read a
  spline edge's direction off two faces that cross, and left the cone less the
  rod undecided. That branch has nothing left to land.
- 2026-12-25 (orchestrator): **Ruled, on PR 11035: an unread curved touch waits.** A decided crossing at another site of the pair wins over a touch that no reading reaches (`TouchUnread::curved_unread`); a fault still ends the pair's reading at once. One decided crossing proves the overlap whatever the other site is, and "no reading here" is no evidence of a broken body. This revises ONECOPY's ruling of 2026-11-10 (`an-aborting-touch-waits-in-the-backstop-like-an-undecided-one`) for that one cause; its curved stand-ins already waited for the same reason, and no ratified text says otherwise. The alternative was to keep the order and read the seam's ends by the two solids' tangent cones: cost H, and a rod tangent to the top would still be unread.
- 2026-12-25 (orchestrator): `record-sides` is dispatched. `touch-ends` waits on disk (four or five build directories at up to 13 GB each), not on another lane.
- 2026-12-25 — `an-escalated-census-finding-names-no-pair` is closed by PR 11042: a census finding about a pair is built from the pair (`census/pair_findings.rs`), so an escalation is placed by its two cells, a host no longer reports a part's escalation again, and an escalation in one solid pair leaves the others decided. Filed on ATREST: `a-could-not-look-finding-says-the-kinds-of-its-cells-and-not-which`. (`censusread/a-finding-names-its-pair`)
- 2026-12-25 (orchestrator): `touch-ends` is dispatched. PR 11042 is merged after a single, full review and my own read of its fixes. **For later briefs:** PR 11088's review found that a claim "no operation writes such a record" was false, since the union's own edge join writes it. A lane that says so shows it through every door that writes the record, and not by reading one.
