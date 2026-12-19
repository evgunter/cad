(ONEROUND orchestrator) You are a DESIGNER. Read `docs/prompts/designer.md` in full first: it is binding, and it says what your report holds (≤150 lines). Another designer has the same statement, and neither of you sees the other's report until both are in. Write your report to `~/.local/share/cad-work/reach-lengths-fork-<your letter>/report.md` in your own container, then send it to me as one message (the whole report, not a path). Your letter is in the line after this paragraph. Do not read any branch under `analysis/`. GitHub is `gh api` REST only.

YOUR LETTER: B

THE PROBLEM. What does the admission floor owe a carrier that stores a length past the run's rounding reach, when the piece it serves lies inside the session box?

The setting.
- **The approved text.** `[ev]` PR 9580 (branch `oneround/ev-admission-floor`) restates the admission floor as a distance budget at the session box's diagonal D: today 32 unit roundoffs, `ADMISSION_FLOOR = 32·u·D` ≈ 1.23e-11 m for the default box. That puts the least admitted ε at 1.37e-12 for K = 10. Read the PR's diff of `crates/geom-core/README.md` "Float rounding" whole, above all the new **Stored lengths** bullet:
  - the rounding reach is `R = D·(K−1)·ε / ADMISSION_FLOOR`: about 2.53e6 m at the default ε (1e-9), and 3.47e3 m at the least ε;
  - where the session box is asked of a piece, every length its carrier stores (a radius; a stored point's distance from the box's centre, whether a centre, an apex or a point of an axis) is asked against the reach;
  - a carrier storing a longer one is refused, typed as past the run's reach, unless it is held about a point of the piece it serves.
- **Ev's answer on PR 9580** ("this plan sounds good!", 2026-12-18) approved that plan, with one thing named: the class of bodies the reach refuses is counted before the unit lands. Read the PR's body and every comment, oldest first (`gh api repos/evgunter/cad/pulls/9580 --jq .body`, `gh api "repos/evgunter/cad/issues/9580/comments?per_page=100"`). Comments with no parenthesised role tag are Ev's. Ev's standing word (PR 8299): changes need not be asked about "unless they'd refuse geometry someone is likely to write naturally".
- **The count, as the implementer reports it** (unchecked). Three classes newly refuse inside the box:
  - **N1, a cone whose apex is past the reach.** A revolve whose profile wall is nearly parallel to the axis has its apex at about r·L/δ.
    - At the default ε: sweep `revolve_axis_gaps::a_kink_in_a_pocket_has_the_outer_loops_reading`, a 1×3 m revolved polygon whose pocket wall is 150ε off parallel, apex about 4.0e6 m out.
    - At the least ε: topo `a_seamless_frustum_band_does_not_hold_its_apex` (radius 1 m, tapered 1 mm over 10 m, apex 10 km out). Any draft below about 0.008° at r = 0.5 m is refused there.
  - **N2, a plane or line whose stored origin is past the reach.** Topo's tier-3 slab rows (`an_inside_out_slab_just_past_the_band_is_refused` and two siblings): a slab in the box whose planes are anchored 5.3 km from the centre, refused at the least ε. A plane's origin is any point on it, and a file can name one far off.
  - **N3, a circle, sphere, cylinder or torus whose radius (or centre) is past the reach.**
    - At the least ε, a 50 mm mirror of radius 5 km (sag 62.5 nm, about 46ε) is refused.
    - At the default ε, a 1 m chord arc with a 50 nm sag (R = 2.5e6 m) is refused; such arcs come mostly from near-flat imported curves.
    - At 1e-6 the class never arises in the box. Only one suite row (a far-centred arc on the join) holds it, and that row was re-posed to stay in reach.
- **The cost of holding a carrier about a point of its piece**, as the implementer scoped it (unchecked):
  - **Planes and lines:** the representation stays, and only the origin moves to a point of the piece. That shifts the (u, v) or t parameter, so it must happen where the carrier is minted, before pcurves: import's face and edge assembly, the sketch planes of extrude and revolve, and the Boolean's new carriers. About M.
  - **A cone held as (axis point at the piece, radius there, slope)**, with the apex derived and never stored: STEP's own CONICAL_SURFACE form, which import converts to the apex today. Cones are matched at about 850 source sites, and about 1,500 lines in about 200 files name the apex, most reading it as a point (apex rulings, apex vertices, mesh fans, the section closed forms). About L to XL.
  - **Circles, spheres, cylinders and tori:** a local form (a point, a frame, a curvature) at about 3,200 source sites in about 700 files. It serves readers along the piece, but not the closed forms that read the centre as a point (sphere–torus gap, coaxial tube, cone–sphere and the pair sections). About XL.
- **What main does today** with these bodies: it admits them. PR 9580 also makes every rounding site bare (no site charges the floor), so read what a reading of such a carrier does on main and on the PR's branch before saying what is sound.

Say:
- what the floor owes each class: what the reach guards (which readings go wrong, and how far, at a length past it), and whether a refusal, a re-posing, a holding about a point of the piece, or something else meets it;
- what the floor unit lands with now, and what follows it, so that no natural body refuses and no reading is decided on the wrong side of the band in between;
- which bodies would answer differently under your answer, at the default ε and at the least ε, and whether any valid body still refuses;
- which ratified sentence, if any, would have to change: the Stored-lengths bullet is approved text;
- whether the question is the one asked (designer.md §1).

A measurement that decides between final states is worth running: for instance, the error of a reading of an N1, N2 or N3 carrier near its piece, at `f64` against `Interval`, on the PR's branch. A whole build is not owed.

WHERE TO LOOK.
- PR 9580's branch `oneround/ev-admission-floor`: `crates/geom-core/README.md`; `geom_brep::session_box::stored_past_reach`; `geom::StoredLengths`; the family tests `crates/geom-core/tests/admission_families.rs`; `analysis/oneround/admission-floor/BODY.md` (the implementer's account and counts).
- The rows named above, and `crates/step-import`'s CONICAL_SURFACE reader.
- On main: `ADMISSION_FLOOR`, `SHORT_CHAIN_ULPS` and their readers.
