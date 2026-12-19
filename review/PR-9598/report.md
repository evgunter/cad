# Review of PR 9598 (U2a): a face against the split plane is in-plane by an `AllZero` or clear by a `SomeNonzero`

Frozen head `d8cdc14a234510a1dc25d97444c43cf477e904fc` (my checkout was that sha), base `c7a0fd77a3` (`oneround/ev-definite-sign`).
Isolation: I read no other review of this PR, no review branch and no PR comment. I read the unit row, the scoping spec (`oneround/dsu-rescope`, `scoping/definite-sign-2026-12-18.md` §3.2), the PR body, `claim.rs`, and no branch under `analysis/`.

## VERDICT: APPROVE-WITH-FIXES

The code does what the unit asks. Every claim I could attack by running something held, with these exceptions:

- one **MAJOR** on the tests: the unit's headline property (an `AllZero` holds the arcs *between* the sampled points) is pinned by no committed row, and a mutant that drops it survives the whole battery at three ε;
- a compile-fail doctest that fails for a different error than the one it names;
- two sentences of the PR body that plain bodies contradict, both at a band's exact boundary.

No wrong split answer was found.

## Findings

### MAJOR

**MAJOR-1. No row pins that a plane face's `AllZero` holds its arcs between the points known on them.** `crates/topo/src/splitting/parallel_face_rows.rs`, `a_plane_face_is_in_the_plane_only_where_its_arcs_are`; `crates/topo/src/face_reach.rs`, `face_region`. **sure. DEMONSTRATED (surviving mutant).**
The row tilts the lid about the diameter through its two vertices, so the arcs' crests are exactly the span middles `face_region` places as known points. A region whose cover is only the hull of its known points (vertices, span ends, span middles) therefore reads that row the same as the real cover. The mutant the unit row asked for is "`AllZero` from the vertices alone … (the range must hold the edge's cover)"; the body's mutant covers the first half and nothing covers the parenthesis.
Mutant `O1b`: in `face_region`, the cover handed to `Reach::of_face_region` replaced by `Cover::points(vertices + each edge at t0, mid, t1)`. Command, per ε in 1e-9, 1e-12, 1e-6: `CAD_TOLERANCE_EPS=<ε> cargo nextest run -p topo -E 'test(/splitting|face_reach|a_definite_sign/)' --no-fail-fast`. Output at each ε: `112 tests run: 111 passed, 1 failed`, the one failure being my own probe; all 111 committed rows pass.
The row below kills it (red under `O1b` at all three ε, green on the head). It turns the plane about an axis π/4 off the vertices' diameter, so the crest falls between the known points:

```rust
/// **A plane face is in the plane only where its arcs are between the
/// points known on them.** The lid against a plane through its centre
/// turned by `θ` about an axis a half quarter-turn off the diameter
/// through its two vertices: every point known on the lid (its vertices,
/// its arcs' ends and middles) stands `θ/√2` off the plane, and the
/// arcs' crests, between them, stand `θ` off.
///
/// - `θ = 1.3ε`: the known points within the band, the crests past it:
///   not in the plane;
/// - `θ = 1.3Kε`: the known points in the band, the crests past it: not
///   in the plane, and not clear (no known point is past the band).
///
/// Red where the range is read off the points known on the face rather
/// than its edges' covers.
#[test]
fn a_plane_face_is_in_the_plane_only_where_its_arcs_are_between_its_known_points() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let (body, cap) = crate::test_support_fixtures::cone_cap(0.01f64.atan(), 100.0, tol);
    let vertex = body.vertices().next().map(|(k, _)| k).unwrap();
    let star = Star::walk(&body, vertex, &SlitTips::default(), band).unwrap();
    let k = star
        .sectors
        .iter()
        .position(|s| s.face != cap)
        .expect("the rim vertex's star holds the lid");
    let SectorReach::Tangent(reach) = SectorReach::of(&body, &star, k, band).unwrap() else {
        panic!("the lid has a tangent plane at its rim")
    };
    let at = body.resolve_vertex_point(vertex, crate::live::Proven);
    let (eps, kk) = (band.zero(), band.escalate() / band.zero());
    let phi = std::f64::consts::FRAC_PI_4;
    for theta in [1.3 * eps, 1.3 * kk * eps] {
        let plane = crate::test_support_fixtures::split_plane(
            Point3::new(0.0, 0.0, at.z),
            Vec3::new(theta * phi.sin(), -theta * phi.cos(), 1.0),
            tol,
        );
        let got = face_alignment(&reach, &plane, band);
        assert!(
            got.is_err(),
            "crests {:e}ε off, known points {:e}ε off: in band: {got:?}",
            theta / eps,
            theta / eps * phi.cos()
        );
    }
}
```

### MINOR

**MINOR-1. The first compile-fail doctest does not fail with the error it names.** `crates/topo/src/splitting/parallel_face.rs`, `ParallelFace`'s doc (the `compile_fail,E0451` block). **sure. Executed.**
With the `compile_fail` markers stripped, `cargo test --doc -p topo parallel_face` prints, for the first block: `error: cannot construct ParallelFace<f64> with struct literal syntax due to private fields … ...and other private fields normal, arm and plane_normal that were not provided`, an error with no code. On the base the struct had one field and the block did raise E0451; this diff added three fields and left the literal with one. The stable toolchain does not check a `compile_fail` block's error code, so the block passes; a toolchain that does check would red it. The second block raises E0308 as named.

**MINOR-2. A body answered on the base and refuses on the head, at a band's exact boundary.** PR body, "None needs Ev: no natural body answered on base and refuses on head"; `crates/topo/src/splitting/parallel_face.rs`, `face_alignment`. **sure. Executed.**
My probe (below) split four plain bodies in 3,080 poses on both trees at three ε. Ten poses went from an answer to a refusal:

| ε | body, pose | base | head |
|---|---|---|---|
| 1e-9 | box 2×3×4, plane through a top corner turned `5ε` per unit about an edge (2 poses) | whole on one side | `SliverSector`, `split_sector_coplanar`, margin `9.99999993922529e-9` |
| 1e-6 | cylinder r 1, plane through its cap at the rim or the seam turned `0.5ε` per unit (8 poses) | whole on one side | `SliverSector`, `split_sector_coplanar`, margin `1.000000000139778e-6` |

In each the face's far point stands at exactly `Kε` (5ε × 2) or exactly `ε` (0.5ε × 2) off the plane. The vertex classifier (`split_vertex_side`) reads that vertex clear or On, and the All door's range over the cover reads the same stand-off `6e-17` the other way, so the two disagree across the boundary. At `5.1ε`, `4.9ε`, `0.45ε` and `0.55ε` the trees agree. So the sentence is false as written, on a set of measure zero that round inputs land on; the class is two readings of one point's stand-off (the vertex's own, and `Cover::stand_off_range`'s `range_along(n) − origin·n`, which cancels) rather than the claims.

**MINOR-3. "Answers newly" is far wider than the strip.** PR body, class 2. **sure. Executed.**
Class 2 lists two poses of one strip, and the body says no split in the four suites newly answers outside the classes. On plain bodies 52 of 3,080 poses at ε 1e-9 (36 at 1e-12, 36 at 1e-6) refuse `split_sector_coplanar` on the base and answer on the head: a box or a filleted block cut by a plane turned `0.2ε` to `0.5ε` per unit off its top, a side, or the flat beside a fillet. Each answer is the right one (the body whole on one side, the face in the plane). This is the unit's aim and is good news; it is also the behaviour change a reader of the body would most want stated, and the body states it as one fixture.

**MINOR-4. An in-band plane face is not always refused under `split_sector_coplanar`.** `crates/topo/src/splitting/parallel_face.rs`, module docs ("Neither is in band, and refused under [`COPLANAR`]") and `face_alignment`'s `# Errors`; PR body ("neither is a refusal under `split_sector_coplanar`"). **sure for the plane face (executed), likely for the wall (read).**
The refusal returned is the All door's own diag, which names the far row or the floor row. The lid turned about an axis π/4 off its vertices with crests at `10.5ε` and `13ε` refuses with `predicate == Some("split_sector_coplanar_floor")`. A curved wall's refusal (`Unclear::refusal`) is a known point's in-band read, which names `split_sector_clear`, or the straddle row. A caller or a row that matches on `split_sector_coplanar` misses these. This case is also a class the body's class 4 does not describe: the face is clear at its crest (past `Kε`) and refuses because no known point is.

**MINOR-5. The new refusal reading has no rendering row.** `crates/topo/src/splitting/rules.rs`, `a_poisoned_sector_reading_adds_its_note_to_the_lever` ("every other reading ends in the lever alone"); `crates/editor-core/tests/refusal_concision_chains.rs` (rows `SliverSector/GrazeAgainstNeighbours`, `SliverSector/SmoothEdgeDisagrees`). **sure. Read; the render itself executed.**
Both hand-written tables list the sector readings and neither gained `ClearOnItsNeighboursSide`, nor `SmoothEdgeDisagrees` with `clear: None` (a second `Display` arm). The body says "editor-core's refusal roster follows"; it follows the rename only. The text does render sensibly (my probe: "…is undecided: a face beside an in-plane entry is clear of the plane, and no point known on it stands past the band across from the edges beside the entry. Recourse: move the split plane or the geometry"). This is the roster-not-told shape of `work/splice/held-gained-located-and-the-named-mints-test-was-not-told.md`.

### NOTE

**NOTE-1. Two new `JoinError::SectionInvariant` exits in `line_pairs` are not in the PR body.** `crates/topo/src/splitting/join.rs`, `line_pairs` ("a plane face the split crosses has no region", "a plane face read clear of the split plane has a normal parallel to its"). **likely. Read.** Neither is reached by a row. The first folds `Uncovered` and `NotAPoint` into an invariant; rule (a) reads the same region at every On vertex first, so it reads as unreachable, which is what an invariant is for. SILENT (below).

**NOTE-2. The All door's `Nonzero` arm is dead at both call sites.** `parallel_face.rs`, `face_alignment`; `join.rs`, `line_pairs`. **likely. Read, and the body's tallies agree** (`split_join_face_line_floor` and `split_sector_coplanar_floor` count only Zero and Refused). The star's vertex is On and a face with crossings holds points on the plane, so no face read here stands wholly past the band. The arm in `face_alignment` builds a `ClearFace` by hand, a third way to make one.

**NOTE-3. The known-point fence licenses a whole function by one reason.** `scripts/gates/known_point_fence.py` (not this PR's). **sure. Executed.** A second `Reach::of_face_region` call inside `face_region` under `#[expect(clippy::disallowed_methods, reason = "review plant")]` passes the fence (`problems=0`), because the gate looks for any `known-point:` reason back to the `fn` header. Only the scope count reds (`face_reach.rs: 2 … pinned at 1`), and that pin is the line this diff adds by hand. A caller-fed point with a `known-point:` reason passes the fence too, by design. Not a defect of this unit; the claim "a new unfenced placement reds" rests on the count and on clippy, not on the fence.

**NOTE-4. Rule (b)'s licence is not a metered decision.** `rules.rs`, `wall_graze` (`clear.on(side.opposite()).is_none()`). **likely. Read.** Class 1's refusals come from a branch, not a named predicate, so the meter sees them only as the downstream decreases the body reports. The body found them per test; a future move of this branch would not show in a tally.

**NOTE-5. What CI did not run.** See C11. `step-import` depends on `topo` and its split and was in no job's scope.

## Per claim

- **C1 (only the classed decisions move): stands with two corrections (executed by an independent probe; the tallies read only).** I did not re-run the meter. On 3,080 poses of a box, a cylinder, a cone and a filleted block per ε, both trees: 62 / 44 / 60 poses moved at ε 1e-9 / 1e-12 / 1e-6. All are the body's classes 2 and 3 in kind, but for MINOR-2 (ten knife-edge poses answered → refused) and MINOR-3 (class 2 is 36 to 52 poses, not one fixture). No pose refuses `ClearOnItsNeighboursSide`; no pose moved from one answer to another answer.
- **C2 (in the plane only where every point is within the band): stands (executed), its pin missing (MAJOR-1).** The lid at four azimuths × nine tilts × two ε: no pose with a crest past ε reads `InPlane`, including crests between the known points. `InPlane` is built at one site, the `All::Zero` arm.
- **C3 (clear only where a known point is past the band): stands (executed for the side, read for the sites).** Mutant `O3` (the two slots of `clear_of` swapped) is red at three ε. Every `Clear` is built by `clear_of` or from `AllNonzero::at`; the verdict reads only whether a side holds a claim, so the first-found choice cannot change it.
- **C4 (rule (b) refuses rather than guesses): stands (executed).** Mutants `M2` (no licence) and `O2` (a claim on either side licenses) are red at three ε. The reordering keeps `GrazeAgainstNeighbours` and `SmoothEdgeDisagrees` ahead of the licence, as on the base. Class 1 is a fair re-pin: the old rows pass on the base as join errors (I ran them there), the new ones pass on the head in CI, and a typed reduce refusal is the better outcome of the two. The "neither grazed" case pins `wall_graze`'s table on both arms; its readings are synthetic (plane faces read as walls), which the body says.
- **C5 (the line pairing): stands (executed for the mutant, read for the region).** `M3` red at three ε. `line_pairs` reads `face_region(&red.body, face, …)`, the reduced body's own face. No join outcome moved in the plain-body probe outside the classes.
- **C6 (the re-posed direction): correct (read; mutant executed).** Each component is `pq − rs` through `Real::difference_dot` with zero padding; I checked the three components against `a × b`. `M4` is red at three ε with the message the body quotes (`pose 0: crossings 7 and 8, 5.999997999855436e-11 apart along the line, keyed -1.5412578223232554e-10 apart`). The oracle computes the exact `(p − q)·d` of the stored numbers (`two_sum` for the difference, expansions for `d`), as it says; the row tests `face_line` with `Line::height` on posed points, not `line_pairs` on a face. On scope: the exposure predates the unit (the base's spread gate let `|d|` under `√(4u/K)` through at ε 1e-12), and the unit widens it by dropping the gate, so the fix has a reason to ride here; it would also have stood as its own unit. The "no marker" deviation is right by the gate's rule: a marker over `face_line` reds `ORPHAN` (executed).
- **C7 (`face_region` places only the face's own points): stands (read; the lid's points executed).** It takes `(body, face, band)` and no point. The eight points known on the lid all lie on its circle (`r − 1 = 0`, `dz = 0`). `curve.carrier()` with `curve.params()` is the reader's pair. See NOTE-3 on the fence.
- **C8 (the types): stands (read), one doctest falsified in part (MINOR-1).** One construction site for `ParallelFace`, one call of `goes_with_its_material`. `WallReading: Clone` lets no claim outlive its reading: a claim owns its `Arc<Reach>` and its carrier. One sentence per item is under "Items" below.
- **C9 (mutants): 8 planted, 7 red, 1 survives.** Re-planted: `M1` vertices-only region, `M2`, `M3`, `M4`, each red at three ε on the rows the body names. My own: `O1` (no edge points known) red; `O1b` (cover is the hull of the known points) **survives**; `O2`, `O3` red.
- **C10 (standing rules): confirmed (read).** No file of `geom-core` is in the diff; `difference_dot` is a method of `Real` outside `running`; `ParallelFace::material_side` decides a rise at the claim's band and reads no rounding bound.
- **C11 (the run): found, green, scoped.** Below.

### Items (C8)

- `face_reach::face_region` (`pub(crate)`): the face's cover hulled with its boundary vertices and its certified edges' carriers at span ends and middle. Holds.
- `SplitReduceError::FaceRegionUnread` (`pub`): a boundary point of the face is not finite. Holds; its doc's first clause ("a face whose region knows no point") says more than that.
- `SectorReading::ClearOnItsNeighboursSide` (`pub`): a clear face holds no claim across from its entry's neighbours. Holds. Its `arm()` is `SignCertain(None)` while its text says "undecided".
- `TangencyReadings::clear: Option<MarginDiag>` (`pub`): the clear face's tilt where one was read. Holds.
- `ParallelFace` (`pub`): every point of a plane face's region within the band of the split plane. Holds; **the name says parallel and the proof says in the plane** (the variant that carries it is `InPlane`).
- `TangentAtVertex` (`pub`): a wall's normal at the vertex parallel to the plane's at the face's reach. Holds; **"Only `face_alignment` makes one" is not so**: `wall_alignment` (`pub(super)`) mints it for any carrier, and the rules tests mint it for plane faces.
- `ClearFace`, `clear_of`, `Unclear`, `wall_alignment` (`pub(super)`): as documented.

## Spec deviations

Reported in the PR body: the strip at ±0.05ε refuses at `enters_material`; the k = ±5 strip is not a new refusal; no `bare-rounding` marker; the apex arm's Oblique reading asks the Some door; `TangencyReadings.clear` is an `Option`; `FaceReachUnread` → `FaceRegionUnread`; `wall_alignment` is `pub(super)`; the sweep row renamed; `crossing_reach` stays; the re-posed direction.

SILENT:
- the first doctest's error is no longer E0451 (MINOR-1);
- two new `SectionInvariant` exits and a structural-nonzero check on `d` in `line_pairs` (NOTE-1);
- an in-band plane face can refuse under `split_sector_coplanar_floor`, and a wall under `split_sector_clear` (MINOR-4);
- a fourth copy of the bent slab (Style S3);
- `ParallelFace::material_side` is a second home of the F3 sense read and its sign-to-side map (Style S1). The body says what it reads, not that it is a copy.

## Style

Questions exercised: Q1 (prose sweep and a constants sweep over `splitting/` and `face_reach.rs`), Q2 (the pattern over the five touched source files, and by reading), Q3 (by mutants), Q4 (grep for the removed names and the renamed rows, in code and in `work/`), Q5 (the module docs of `parallel_face.rs` and `rules.rs` against their contents), Q6 (each deviation), Q7, Q8 in part (`parallel_face.rs` end to end; `rules.rs`'s header and changed functions; `join.rs` only where it changed, so its 2,400 lines were not read whole).

- **S1 (Q1).** `parallel_face.rs`, `ParallelFace::material_side`, beside `geom-brep/src/enters.rs`, `ParallelNormal::sense` and `sense_margin`. The new method is `departure_arm` + `rise` + `decide_nonzero_reported("enters_material", …)` + a sign-to-side map: `sense_margin` and `sense` again, with `sense`'s `Positive → Exits` and `material_side`'s `Exits → Below` folded into one hand-written `Positive → Below`. The predicate's name is now a string literal in a second crate. `rules.rs`'s header opens "every sign derived from `enters_material`, nothing sign-copied". **sure** that it is a copy; **likely** that it will drift.
- **S2 (Q1).** `join.rs`, `line_pairs`, beside `parallel_face.rs`, `face_alignment`'s plane arm. Both read a plane face against the split plane by the All door and then the Some door over the known points, under two sets of row names, one through `clear_of` and one through an inline `find_map`. One helper would serve both; the two already differ in what they return on the `Nonzero` arm. **likely**.
- **S3 (Q1; the fix mints the defect).** `join.rs`, `line_claim_rows::BEND` and `top_pairs`. The bent slab (`BEND = 0.01`, the same five-point profile) now stands in four files. `tests/a_definite_sign_over_a_face_…rs:26` says "The same bent slab stands in three files" and lists them; this diff edits that file and adds the fourth without touching the sentence. **sure**.
- **S4 (Q1, Q6).** `face_reach.rs`, `face_region`. "The face-pair-door lane builds the same helper. Whichever lands second deletes its copy" is a planned duplicate with no file under `work/` scheduling the deletion; it lives in the scoping note and the PR body. **likely** (I did not read the other lane, as instructed).
- **S5 (Q4, doc rot).** `rules.rs` module docs, rule (a): "The parallelism gate's verdict is that read's input (`geom_brep::ParallelNormal::sense`), so it has no `Tangent`". A plane face's sense no longer goes through `ParallelNormal::sense`. The code is right and the sentence is stale. **sure**.
- **S6 (Q4, doc rot).** `work/splitdoor/a-face-hinged-on-the-plane-along-a-side-refuses-on-consecutive-on-sectors.md:12` still cites the row by its old name, `…_refuses_the_split`; the diff renames it to `…_splits_in_the_plane`. **sure**. I would look for other `work/` rows that quote test names this diff renamed; I found only this one.
- **S7 (Q5).** `parallel_face.rs`, `TangentAtVertex` and the module docs: "Only `face_alignment` makes one", "no plane face's". See Items. **sure**.
- **S8 (Q5).** `parallel_face.rs`, the name `ParallelFace` and the file's name, for a claim that is now "in the plane". `FaceAlignment::InPlane(ParallelFace)` reads as two words for one thing. **likely**.
- **S9 (Q3).** `parallel_face.rs`, the second doctest (E0308). It fails because two distinct struct types are distinct; it can go red only if `TangentAtVertex` becomes an alias of `ParallelFace`. It does not show that `goes_with_its_material` refuses a wall's value (a private fn a doctest cannot name). **likely**.
- **S10 (Q3).** `rules.rs`, `too_short_to_read`: `(m.abs() - 1.0).abs() <= 1e-15 || m.abs() <= 1e-15`. The assertion was widened to accept either margin for every label, so the 45° faces would now pass with a margin of 0 and the square face with 1. Each label knows which it expects. **sure**.
- **S11 (Q3).** `rules.rs`, `a_grazed_walls_reading_refuses_by_how_it_stands`, "both grazed, over two reaches": the brick's plane faces are read through `wall_alignment` as `Graze::Wall(TangentAtVertex)`, a reading production cannot make of a plane face. The table is pinned, on inputs outside the type's stated domain. **likely**.
- **S12 (Q2).** `face_reach.rs`, the `cover-reader: refuses` comment inside `face_region`: four lines arguing why a looser cover is safe, over one call. It is true as far as I can tell, and it is the kind of argument MAJOR-1's mutant shows no row holds. **unsure** whether it is doing work a row should.
- **S13 (Q7).** `parallel_face.rs`, `FaceReach { plane: bool }` with `face_alignment` branching on it at the top. A two-variant reach (plane face, curved wall) would let the type say which alignment a reach can produce, and would close S7. **likely**.
- **S14 (Q7).** `parallel_face.rs`, `Unclear::refusal`: the straddle row now pairs a known point's stand-off decided Zero (metres) with a tilt's sine margin decided Positive. `straddle` reads as two readings of one quantity; these are two quantities. **unsure**.
- **S15 (Q7).** `parallel_face.rs`, three `unreachable!` arms and `join.rs`, one, each resting on "a face's region holds its cover and at least one known point" and "a plane's stand-off is signed". The first is a fact about `face_region`'s output that `Arc<Reach>` does not carry; a `FaceRegion` newtype would. **likely**.
- **S16 (Q7, cost).** `face_region` lists each vertex once per boundary member and again as each edge's two ends (the lid: eight known points, three distinct), `clear_of` reads every one through the Some door, and each read scans the list again (`listed`). `SectorReach::of` computes the face's cover twice (`face_extent`, `face_region`) and `line_pairs` a third time. The body's "extra reads" are mostly this. **sure** of the duplication, **unsure** it matters.
- **S17 (Q5).** `mod.rs`, `SectorReading::ClearOnItsNeighboursSide::arm` returns `RefusedArm::SignCertain(None)` and the rendered sentence begins "…is undecided". **unsure** which is meant.
- **S18 (Q2).** `join.rs`, `face_line`'s doc: nine lines of error analysis (`u/|d|`, `ε/|d|`, `√(4u/K)`) over six lines of code. The numbers are a measurement with no guard but the one row, which pins eight poses at one sine. **likely** fine; flagged for its length per the lane.
- **S19 (Q6).** The deviation "the strip at ±0.05ε still refuses" is scheduled (the open row gained a paragraph naming the body). "No `bare-rounding` marker" is an improvement by the gate's rule. The apex arm's change is forced by the type. No disclosed deviation is unscheduled but S4.

## Rubric

- **Idiom and structure: 4.** The claims are held by the verdict types, one construction site each, and the doors are called rather than re-derived; marked down for the copies in S1 to S3 and the `plane: bool` flag.
- **Test quality: 3.** Seven of eight mutants die and the kills fail for the reasons named; but the headline property has no pin (MAJOR-1), rule (b)'s licence is held in `topo` by one synthetic unit test, a widened assertion (S10) and a doctest with the wrong code.
- **Doc and comment honesty: 3.** The module docs were rewritten with care and mostly match; four sentences are false or stale on the frozen head (MINOR-4, S5, S7, the "three files" of S3), and the PR body's "no natural body" and class 2 do not survive a plain-body probe.

## C11: the hosted run

Run `50440691915`, event `pull_request`, PR 9598 into `oneround/ev-definite-sign`, head `d8cdc14a23`. The gate ran: `gate ok` succeeded, with `lint (fmt, clippy, gates)`, `test (kernel)`, `test (app)`, `slow set`, `corrupt input`, `mesh budget meter`, `closure tests`, `change filter` and `merge ref` all green. Skipped by the change filter: demos (both), interval, python suite, tools, sym instrument, step export fixtures, viewer.

`test (kernel)`, step by step: scope check (`-p sweep -p topo -p test-utils -p gate-features` resolves as `--workspace`); build (14 min); the opt-level-0 and mono-anchor checks; default-ε tests, `8528 passed, 2167 skipped` (1897 by the profile's default filter), then a second pass of 14; ε 1e-6 and 1e-12 over `package(topo)` and the three edited sweep suites, `5377 passed` each; doc-tests for the four packages, both `parallel_face` compile-fail blocks `ok`; the slow-set name check. `test (app)` ran `editor-core` with `refusal_concision_chains`. The `slow set` job ran 4 tests, all green.

No red. Of main's known reds, `review_copy_out_1::three_dual_interval_bodies…` passed here (0.365 s), and `enclosure_mints` is in `geom-core`, which no job built.

Not run by the gate: `step-import` (which depends on `topo` and reaches the split; the body's own tallies show its cells moving), `geom`, `geom-brep`, `geom-core`, the demos. I ran `cargo nextest run -p step-import --no-fail-fast` on the head: 519 tests run, 519 passed, 1 skipped, no failure (286 s). I did not run clippy in `demos/tour` or `demos/wild`: no file under `demos/` names any public item this diff changes (`git grep` for `SplitReduceError`, `TangencyReadings`, `SectorReading`, `FaceReachUnread`, `ParallelFace`: no hit outside `topo`, `sweep/tests` and `editor-core/tests`).

## What I executed

- **Plain-body probe** (a suite added to `sweep/tests`, not committed): box 2×3×4, cylinder r 1 h 3, cone r 1 h 2, filleted block 4×2×1 r 0.5; 44 planes through or near a face, an edge, a seam, an apex or a tangent line; each exact, offset by ±0.5ε, ±3ε, ±30ε, and turned by ±{0.05, 0.2, 0.5, 2, 5, 20, 200}ε per unit about two axes; both normal senses. 3,080 splits per ε, at ε 1e-9, 1e-12 and 1e-6, on base and head: 18,480 splits. Outcomes compared by variant and predicate.
- **Detail probe**: 34 further poses about the two knife edges, both trees, ε 1e-9 and 1e-6.
- **Door probe** (`face_alignment` on the lid): 4 azimuths × 9 tilts, ε 1e-9 and 1e-6; the region's known points printed.
- **Mutants**: 8, each over the 112 `topo` rows matching `splitting|face_reach|a_definite_sign` (111 committed and my probe) at ε 1e-9, 1e-12, 1e-6: 24 runs. Unmutated baseline: 112 passed.
- **Doctests**: both blocks as committed (pass), and with the markers stripped to read the compiler's errors.
- **Gates** in a separate worktree of the head: `bare-rounding-allowlist`, `known-point-fence`, `system-libm-calls` clean (OK), then with a marker over `face_line` (ORPHAN), and with a second placement in `face_region` unreasoned and reasoned (fence OK both times, the scope count red both times).
- **Base rows**: the cylinder and cone rows of class 1 on the base (3 passed).
- **Render** of `ClearOnItsNeighboursSide` through the split on the long cylinder.
- **step-import** suite on the head, default ε.

Read only: the meter's tallies and per-test classing (not re-run); `line_pairs`' two invariant exits; the `apex_reading` arm; the sweep rows' edits; `join.rs` outside the diff.

The useful rows to lift: the one under MAJOR-1; and two rows for the rendering tables of MINOR-5 (`("clear on its neighbours' side", SectorReading::ClearOnItsNeighboursSide, &lever)` and the `clear: None` form of `SmoothEdgeDisagrees` in `a_poisoned_sector_reading_adds_its_note_to_the_lever`, and a `SliverSector/ClearOnItsNeighboursSide` row in `refusal_concision_chains.rs`).
