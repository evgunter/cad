# Review 9238 r1 (conic/chart-focal at ae351966a2): probes and their output

Reviewer scratch. Nothing here is wired into a suite.

- `probe-hooks.patch`: applied to the frozen head while the probes ran. It adds two read-only accessors in `geom` (`Ellipse::review_raw`, `ConicPoly::review_first`), mounts `review_9238.rs`, and adds a test-only thread-local in `focal_cone_vertex_envelope` (`REVIEW_PICK`) that selects one split (1 own, 2 mean) or the product form of `q`, `(1 − β)(1 + β)/(1 + β²)` (4). At 0 it is inert.
- `review_9238.rs`: the probes, mounted as `pcurve_cache::review_9238`. Each case is dumped with every double as its bits (`REVIEW_OUT`, `REVIEW_N`, `REVIEW_ONLY_SUSPECT`).
  - `zz_review_ladder`: the lane's ladder, minted and restated free.
  - `zz_review_fuzz`: production sections at every size and offset, the image minted and moved in each number.
  - `zz_review_near_parabola`: minted images of near-parabolic sections over short spans about the anchor.
  - `zz_review_generic`: carriers that are no section.
  - `zz_review_angle_slant_on_a_cone`, `zz_review_degree_two_slant_on_a_cone`: a cone `FocalSection` whose second channel is an angle, or a conic's polynomial of degree two, at `f64` and at `Interval`.
- `flat_cone_probe.rs.txt`: appended to `crates/geom-brep/tests/pcurve_cone_section.rs` while it ran.
- `oracle.py` (50 digits, 65 stations and a refinement) and `oracle_fine.py` (80 digits, 2001 stations): the true sup of `|Ŝ(P(t)) − C(t)|` over the span, the stored curve and the stored image read exactly from their bits. The unplaced image is certified as `chart_pcurve` hands it, so a row a period off the principal window refuses on its placement term; those refusals say nothing of the lemma.
- `identity.py`: the lemma's identity for any `A`, 20,000 draws at 50 digits.
- `judge2.py`, `judge3.py`: the tallies. `mutants.py`: the mutant runner and its list.
- `results/`: the oracle's lines per run, the mutant logs, the two channel-kind probes' output, the flat-cone readings, the needle-funnel row at head and base, the Morse sweep.
  - `wrong_certs_1e-12.txt`: two certificates whose true miss is past ε (unpinned seed).
  - `nearpar_300k_suspects_seed0x9238_1e-12.*`: `CAD_FUZZ_SEED=0x9238 REVIEW_N=300000 REVIEW_ONLY_SUSPECT=1 CAD_TOLERANCE_EPS=1e-12`, the certificates whose envelope with the product-form `q` stands past ε; 14 of them have a true miss past ε.

Run: `REVIEW_OUT=<dir> REVIEW_N=3000 CAD_TOLERANCE_EPS=1e-12 cargo nextest run --profile ci -p geom-brep --run-ignored ignored-only -E 'test(zz_review)'`, then `python3 oracle.py <dir>/fuzz_1e-12.txt > fuzz.res` and `python3 judge3.py fuzz.res`.
