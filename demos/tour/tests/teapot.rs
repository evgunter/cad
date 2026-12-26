//! `demo_tour::teapot`'s tests.

mod wall_probes_run_here {
    //! The scene's wall pair, driven by the TEST SUITE.
    //!
    //! [`wall_probes`] is where the two unions are attempted for real;
    //! until this test existed its only caller was [`stops`], whose
    //! only caller is the tour's render walk. So the frontier the
    //! scene pins was exercised when somebody RENDERED the tour and
    //! never under `cd demos/tour && cargo test --release` — the
    //! command the spec-level local acceptance runs and the one CI's
    //! "demos tour suite" row names. A union could start succeeding,
    //! or start refusing for a different reason, with the suite green.
    //!
    //! There is nothing here to assert that the probes do not already
    //! assert: `demo_tour::walls::wall` panics on BOTH off-nominal
    //! outcomes — a different refusal, and no refusal at all. Running
    //! it IS the check, which is why the missing caller was the whole
    //! defect.
    //!
    //! What it costs is the document and one evaluation of it —
    //! [`evaluated`], the same pair `stops` opens with — and not the
    //! stop list, whose census, mass properties and tessellations are
    //! about the bodies rather than about the frontier.

    use demo_tour::teapot::*;
    use pncad::geom_core::Tol;

    #[test]
    fn every_teapot_wall_is_attempted_by_the_suite() {
        let tol = Tol::witness();
        let (r, ev) = evaluated(tol);
        wall_probes(&ev, &r, tol);
    }

    #[test]
    fn wall_3_stops_where_it_does_with_the_spout_first() {
        wall3_reversed_probe(Tol::witness());
    }

    /// The spout's union holds what a union owes its operands: no
    /// smaller than either, short of their sum by the root set into the
    /// belly.
    #[test]
    fn the_spout_union_measures_between_its_operands() {
        let [joined, cup, spout] = spout_union_volumes(Tol::witness());
        assert!(
            joined > cup.max(spout),
            "V(∪) = {joined} vs cup {cup}, spout {spout}"
        );
        assert!(
            joined < cup + spout,
            "V(∪) = {joined} vs cup {cup} + spout {spout}"
        );
    }
}

mod spout_union_runs {
    //! **The spout's seams are read from their whole carriers.** The
    //! union cuts the spout's loft walls at the belly, so each seam
    //! between two walls keeps an arc of its spline and the rest of the
    //! curve runs on inside the belly, where the walls met before the
    //! cut. A wall's boundary runs on beside that continuation, and its
    //! run from the seam is read across it, from the whole carrier.

    use demo_tour::teapot::*;
    use pncad::geom::Curve3;
    use pncad::geom_core::{Point3, Tol};
    use pncad::topo::{WedgeReach, edge_faces};

    /// The farthest of `stations` from the points of `carrier` at 4001
    /// even steps over `(t0, t1)`: never under the stations' distance
    /// from that piece of the curve, and within the steps' sag of it.
    fn sampled_run(carrier: &Curve3<f64>, (t0, t1): (f64, f64), stations: &[Point3<f64>]) -> f64 {
        let points: Vec<Point3<f64>> = (0..=4000)
            .map(|i| carrier.eval(t0 + (t1 - t0) * f64::from(i) / 4000.0))
            .collect();
        stations
            .iter()
            .map(|&s| {
                points
                    .iter()
                    .map(|&q| (s - q).norm())
                    .fold(f64::INFINITY, f64::min)
            })
            .fold(0.0, f64::max)
    }

    /// Each wall's run from a seam whose span is not its carrier's
    /// domain is never past the run its stations show sampled against
    /// the whole carrier, and not under 98 hundredths of it. The
    /// population is asserted whole: 32 such runs, 8 of them where the
    /// arc alone reads more than a twentieth past the carrier, so a seam
    /// that joins or leaves it (a span one ulp short of its domain among
    /// them) turns the row red.
    #[test]
    fn the_spout_unions_seams_run_from_their_whole_carriers() {
        let tol = Tol::witness();
        let body = spout_union_body(tol).expect("the spout's union builds at the default eps");
        let geometric = pncad::topo::geometric(&body, tol).expect("tier 3 holds the spout's union");
        let (mut short, mut over) = (0, 0);
        let body = geometric.body();
        let wedges = WedgeReach::for_runs(body);
        for (edge, record) in body.edges() {
            let curve = body.get_curve_geom(record.curve).expect("the edge's curve");
            let curve = curve.certified().expect("no null edge at rest");
            let (carrier, span) = (curve.carrier(), curve.params());
            let Curve3::Nurbs(spline) = carrier else {
                continue;
            };
            let domain = spline.domain();
            if span == domain {
                continue;
            }
            let faces = edge_faces(body, edge);
            for (face, run) in faces
                .into_iter()
                .zip(wedges.runs_from_edge(faces, carrier, span))
            {
                short += 1;
                let stations = wedges.stations_of(face);
                let whole = sampled_run(carrier, domain, &stations);
                let arc = sampled_run(carrier, span, &stations);
                if arc > 1.05 * whole {
                    over += 1;
                }
                let run = run.length();
                assert!(
                    (0.98 * whole..=whole).contains(&run),
                    "a seam over {span:?} of {domain:?}: run {run}, sampled {whole}, the arc \
                     alone {arc}"
                );
            }
        }
        assert_eq!(
            (short, over),
            (32, 8),
            "seams short of their domain, and over-read by the arc"
        );
    }
}

mod spout_belly_section_probe {
    //! **The NURBS × implicit arm on the pair wall 3 meets on**: the
    //! belly's sphere against each of the spout's NURBS walls, classified
    //! through the value's door with the march door. A measurement, not
    //! a gate: the join reads this pair's section, and wall 3 stops past
    //! it at the inside/outside test. Run with
    //! `cd demos/tour && cargo test --release --test all -- --ignored
    //! spout_belly_section_probe --nocapture`.

    use demo_tour::teapot::*;
    use pncad::geom::Surface;
    use pncad::geom_brep::{SsiLane, pair_section};
    use pncad::geom_core::{Band, Tol};

    #[test]
    #[ignore = "a measurement: prints the classification of the teapot's wall-3 pair and its cost"]
    fn spout_belly_section_probe() {
        let tol = Tol::witness();
        let (r, ev) = evaluated(tol);
        let (spheres, walls) = spout_belly_carriers(&ev, &r, tol);
        let band = Band::linear(tol).expect("the run's tolerance forms a band");
        println!(
            "{} sphere carrier(s), {} spout wall(s)",
            spheres.len(),
            walls.len()
        );
        for s in &spheres {
            for w in &walls {
                let Surface::Nurbs(n) = w else { continue };
                let spans = |k: &pncad::geom_core::spline::Knots<f64>| k.runs().count() - 1;
                let (ku, kv) = (n.knot_values_u(), n.knot_values_v());
                let (p, q) = (ku.degree(), kv.degree());
                let start = std::time::Instant::now();
                let read = pair_section(s, w, None, Some(SsiLane::marched()), band);
                println!(
                    "wall of degree ({p}, {q}) over {}×{} knot spans: composite cells {}, \
                     composite degree ({}, {}); read in {:?}: {:?}",
                    spans(ku),
                    spans(kv),
                    spans(ku) * spans(kv),
                    2 * p,
                    2 * q,
                    start.elapsed(),
                    read.map(|r| match r {
                        pncad::geom_brep::SectionRead::Built(s) => format!("{:?}", s.components()),
                        pncad::geom_brep::SectionRead::Elsewhere(e) => format!("elsewhere {e:?}"),
                    })
                );
            }
        }
    }
}
