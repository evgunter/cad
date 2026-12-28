---
id: merge-six-readings-that-ask-a-length
kind: issue
title: Merge 6: the gate's readings that still ask a run or a tie's arm, against main's PR 8634, and how each is settled
status: open
opened: 2026-12-24
priority: P1
cost: H
---

## What this is

Main's PR 8634 (`309ecd214cd`, with PR 8537) takes every length out of a cell
pair's certificate. The gate has readings of its own that still ask one. This
is the list, read function by function off three texts of
`crates/topo/src/injective.rs`: main at `9275293ec2`, main at `309ecd214cd`,
and the gate at `466d36a09b`. Nothing was compiled or run for it. "Run" is tier
3's kept run (`extent_of`), "arm" a tie's.

Main's PR 10175 will also take `arm`, `parting`, `parting_along` and
`TiedVertexRead::Normal` out. The merge starts when PRs 10175, 10264 and 10576
are on main.

## The gate's own readings that ask a run or an arm

| function | asks | from PR |
|---|---|---|
| `tangent_edges` | the ray's sine × the run, to pick which edges owe a fact | 10025 |
| `held_to_facts` | hands that run on; no length of its own | 10165 |
| `tie_parts` | the parting along ∇ψ as a sagitta at the arm, past the band; reached from `held_from_apex` too | 10165 |
| `unread_tangency` | the run, for `tangent_edges` | 10025 |
| `departure_of` | `extent_of`, to ask `unread_tangency` | 10025 |
| `first_order`, the `tangent_at` branch | `parts([t.sine], …, extent)`, beside `held_to_facts` | 10025, 10165 |
| `signed` | `parts([rate], …, extent)` | the gate's first merge of main |
| `slope_conceded`, `may_concede` | the rate × the arm, for a cylinder's horn | 10284 |
| `vertex_run`, and `edge_runs`/`vertex_runs` filled through a record's names | the kept runs | 9720, 8650 |
| `keep_runs_at`, `keep_record_ties` (`rest_facts.rs`) | mint runs at tied vertices, meetings and slits | 8650, 8781, 9851 |

- **Main's own, the same on the gate, so 8634's are taken:** `parts`,
  `lipschitz`, `opens_within_band`, `opens_at_vertex`, `second_order_edge`,
  `closing_crease`, `between_splines`, `end_parted`, `sides_parted`,
  `seam_parted`, `pieces_parted`, `cut_apart`, `notch_apart`,
  `parted_at_its_vertex`, `read_apart`, `graphs_part`, `pencil`.
- **Changed on both sides, so merged by hand:** `first_order`, `departure_of`,
  `lens_leaves`, `lens_parts`, `lens_bends`, `sign_on`, `tied_apart`,
  `tied_at_a_limit`, `arc_pencil`, `cusp`, `shared_normal`, `strip`, `Facts::of`.
  The gate changed `extent_of` too, and 8634 has none.
- **Already with no length:** `tangent_at`, `HornRay::opens`, `leaves_rim`,
  `bends_onto_face`.

## The readings that ask a tie's `arm` or `parting`

| reading | asks | for what | whose |
|---|---|---|---|
| `tie_parts` | both | does the tie put the edge on the side the proof found | gate, 10165 |
| `may_concede`, `slope_conceded` | `arm` | the rate at the vertex is not off the face past the band; `Local` or `Structural` | gate, 10284 |
| `lens_leaves`, `lens_parts`, `lens_bends` | `arm` | the same rate, and the bend's sagitta past the band | main's; the gate's cylinder horn reaches them |
| `sides_parted` | `arm` | the opening, the level and the bends' sagitta | main's |
| `tied_at_vertex` | `arm` | the side's reach | main's |
| `arc_pencil` | both, through `parting_along` | which side a node's lune opens to | main's; the gate changed one line |

`lens_bends`, `sides_parted` and `tied_at_vertex` ask neither since 8634. These
ask the direction `parting_dir` alone, which stays: `horn_beside`, `horn_ray`,
`LensVertex::parting`, `leaves_rim`, `present_vertex_corner`, `tie_plane`,
`tied_read`, `lean`.

## How the four open ones are settled

By the program's orchestrator, 2026-12-24. The merge's body names each as a
place to read.

1. **At a tied vertex a certificate comes before a name.** 8634 returns
   `TangentContact` at once, since no later arm of main's could part the pair.
   The gate has three: `unread_tangency`, `grown_to_arc` and
   `parted_in_a_smaller`. `TangentContact` is returned only once they have had
   their turn, or for a pair none of them can take. Where a fact of tier 3's is
   missing, `TangencyUnread` names it.
2. **`tangent_edges` is levered at the edge's own extent**, read off the edge
   and not off tier 3's kept run. It picks who owes a fact and proves nothing,
   and a shorter extent makes more rays owe one, so it errs toward refusing. Its
   doc says so. Owed: a row for a ray off tangent by a rounding that must owe
   the fact.
3. **`tie_parts` is read by a sign and a depth, with no length and no
   `parting`.** `s`, the face's own edge that `e` is tied to, lies on the face's
   surface `ψ = 0`, so the tie's parting along ∇ψ is `ψ`'s second derivative
   along `e` at the vertex: the number whose sign the proof has decided.
   - **At one vertex:** the strict sign of `parting_dir` along ∇ψ is the proof's
     side, and `e`'s own depth off `ψ` at `v` is within ε. The depth is read off
     `e` (`Psi::second`), since a direction has no size. Where the part along ∇ψ
     is small, tier 3 has read `e` against the face itself (`edge_in_corner`).
   - **At two vertices a record ties: it refuses**, typed as a missing fact and
     not as a budget
     (`work/embedgate/does-tier-3-prime-refuse-a-ties-edge-lying-in-a-face-across-two-vertices.md`).
     What that loses is counted by body, over topo's fast set and the slow
     embedding files. A valid body that builds today and is lost stops the work.
   - **`held_from_apex`** concedes the axis's offset as well. The two are added
     and the sum held within ε, unless no point takes both, which the function
     then says and why.
   - **The doc says** that the sign and the proof can differ only by the angle
     between the tie's two rays, and that a difference refuses.
   - **Rows**, each turned off the axes, at three ε. Refused: the right sign with
     a crossing 1.1 ε deep; a sign not decided; `e` curving within the face's
     plane inside its corner, at one vertex and at two; an apex offset and a
     depth of 0.6 ε each. Newly accepted: a normal part whose sagitta at the arm
     is in the band, held to a measured distance between the two faces.
4. **The cylinder's horn**: `slope_conceded` goes. `may_concede` says
   `Structural` only where the rate is decided off the face, and `Local`
   otherwise, since a wrong `Local` costs splits and a wrong `Structural` an
   answer.

The minting in `rest_facts.rs` stays for the merge, and goes with main's row on
runs that no certificate reads.
