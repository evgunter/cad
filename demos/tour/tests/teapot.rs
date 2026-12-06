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
        let (r, ev) = evaluated(Tol::witness());
        wall_probes(&ev, &r);
    }

    #[test]
    fn wall_3_stops_where_it_does_with_the_spout_first() {
        wall3_reversed_probe(Tol::witness());
    }

    /// The spout's union, where it builds, holds what a union owes its
    /// operands: no smaller than either, short of their sum by the root
    /// set into the belly.
    #[test]
    fn the_spout_union_measures_between_its_operands() {
        let Some([joined, cup, spout]) = spout_union_volumes(Tol::witness()) else {
            return;
        };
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
    //! run from the seam is read across it, from the whole carrier: on
    //! four seams the arc alone reads the wall's far stations up to an
    //! eighth farther than the carrier does.

    use demo_tour::teapot::*;
    use pncad::geom::Curve3;
    use pncad::geom_core::{Point3, Tol};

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

    /// Each run tier 3 keeps from a seam whose span is short of its
    /// carrier's domain is never past the run its stations show sampled
    /// against the whole carrier, and not under 98 hundredths of it; the
    /// population holds 32 such runs, 8 of them where the arc alone
    /// reads more than a twentieth past the carrier.
    #[test]
    fn the_spout_unions_seams_run_from_their_whole_carriers() {
        let tol = Tol::witness();
        let t0 = std::time::Instant::now();
        let body = spout_union_body(tol).expect("the spout's union builds at the default eps");
        eprintln!("[review] spout_union_body {:?}", t0.elapsed());
        let t1 = std::time::Instant::now();
        let geometric = pncad::topo::geometric(&body, tol).expect("tier 3 holds the spout's union");
        eprintln!("[review] geometric {:?}", t1.elapsed());
        let t2 = std::time::Instant::now();
        let listed = geometric.edge_runs_beside_their_stations();
        eprintln!("[review] door {:?}, {} runs", t2.elapsed(), listed.len());
        let t3 = std::time::Instant::now();
        let (mut short, mut over) = (0, 0);
        for run in listed {
            let Curve3::Nurbs(spline) = &run.carrier else {
                continue;
            };
            let domain = spline.domain();
            if run.span == domain {
                continue;
            }
            short += 1;
            let whole = sampled_run(&run.carrier, domain, &run.stations);
            let arc = sampled_run(&run.carrier, run.span, &run.stations);
            if arc > 1.05 * whole {
                over += 1;
            }
            let kept = run.kept.length();
            eprintln!(
                "[review] span {:?} of {domain:?}: kept {kept:.6e} whole {whole:.6e} arc {arc:.6e} kept/whole {:.4} arc/whole {:.4} stations {}",
                run.span, kept / whole, arc / whole, run.stations.len()
            );
            assert!(
                (0.98 * whole..=whole).contains(&kept),
                "a seam over {:?} of {domain:?}: kept {kept}, sampled {whole}, the arc alone {arc}",
                run.span
            );
        }
        eprintln!("[review] sampling loop {:?}", t3.elapsed());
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
