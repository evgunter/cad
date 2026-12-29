//! The bodies of `rows.rs`, compiled once per scalar.

mod at_f64;
mod at_interval;

/// **The wholeness ask on a cap whose whole boundary is the rim it
/// shares**, read by the asks beside a shared cell alone
/// ([`crate::clearance::AsksOf`], no walk), at `f64`.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod cap_rows {
    use crate::clearance::{AsksOf as _, CellBudget, EngineRefusal};
    use geom::Frame;
    use geom_core::{Band, Point3, Tol, Vec3};

    /// The sphere cap `h` deep below its rim
    /// ([`crate::test_support_fixtures::sphere_cap_framed`], its sphere
    /// charted by `frame`) and the cap's face.
    fn cap(h: f64, frame: Frame<f64>) -> (crate::Body<f64>, crate::FaceKey) {
        crate::test_support_fixtures::sphere_cap_framed(h - 1.0, frame, Tol::witness())
    }

    /// The asks of a cap ([`cap`]) and its rim's disc, asked disc
    /// first and cap first: the cap's two vertices and two edges all lie
    /// on the rim the disc shares, so the cap has no part beside the
    /// disc and only the wholeness ask reads it.
    fn asks_on(
        (body, cap): (crate::Body<f64>, crate::FaceKey),
        h: f64,
    ) -> [Option<EngineRefusal>; 2] {
        let disc = body
            .faces()
            .map(|(k, _)| k)
            .find(|&k| k != cap)
            .expect("the rim's disc");
        [[disc, cap], [cap, disc]].map(|faces| {
            body.asks_of(faces, Band::linear(Tol::witness()).unwrap())
                .unwrap_or_else(|e| panic!("the cap {h} deep: no window: {e:?}"))
        })
    }

    /// The asks of the cap `h` deep, its sphere charted by `frame`
    /// ([`asks_on`]).
    fn asks_in(h: f64, frame: Frame<f64>) -> [Option<EngineRefusal>; 2] {
        asks_on(cap(h, frame), h)
    }

    /// [`asks_in`], or `None` where the cap's body is not built at this
    /// ε (its pcurves do not mint: R1's chart a microradian off the pole,
    /// at ε `1e-6`). Only the build is caught: a panic in an ask fails
    /// the row.
    fn asks_if_built(h: f64, frame: Frame<f64>) -> Option<[Option<EngineRefusal>; 2]> {
        let built = std::panic::catch_unwind(|| cap(h, frame)).ok()?;
        Some(asks_on(built, h))
    }

    /// **The most cells a clearing cap may read before its witness**, a
    /// guard against gridding the window (a count that grows with the
    /// window, not with the face), not against the order on the face,
    /// which [`cells_at_1_1`] guards:
    /// the worst either delta-2 reviewer built (823, R1's fresh charts at
    /// ε `1e-9`; R2's read 146 to 305), with a margin, and 124 under a
    /// quarter of the search's budget (`WITNESS_CELLS / 4`, 1024), the
    /// budget at which the scan asserts the same verdicts. This tree's
    /// seventeen charts read at most 228 at `1e-9` and 305 at 1e-12.
    const CELLS_BEFORE_A_WITNESS: u32 = 900;

    /// **The most cells the cap 1.1 bands deep on `chart` may read before
    /// its witness at the run's ε**, or `None` where it is not barred.
    /// What keeps the count there is reading the cells on the face by
    /// their stations' floors; read unordered among themselves (each at its
    /// parent's key), the search reads more. The head and the unordered
    /// search read, at ε `1e-6`, `1e-9` and the least ε:
    /// - `pole`: 78, 118, 156 against 159, 199, 178 (gaps 81, 81, 22);
    /// - `tilt`: 80, 127, 145 against 88, 187, 164 (gaps 8, 60, 19);
    /// - `tilted1`: 93, 154, 170 against 113, 189, 202 (gaps 20, 35, 32).
    ///
    /// The bar is the head's count plus half the gap, wherever the gap is
    /// 10 or more; `tilt` at `1e-6` (a gap of 8) is not barred, and a run at
    /// an ε row the table lacks fails. The count is a function of the tree and ε alone: the search
    /// reads its cells in an order fixed by their keys, widths and list
    /// positions, all `f64`s computed the same way each time, on one
    /// thread, with no timing or randomness in it, so two runs read the
    /// same count (as measured, every chart and depth, twice).
    ///
    /// **A bar is refreshed by measuring, never by hand.** A bar that goes
    /// red on a change that should not move the search's order is answered
    /// by measuring the table again, both columns at the three ε, and
    /// never by raising a bar alone. The head's column is
    /// [`the_cells_bars_table_reads_the_head`], run at each ε
    /// (`CAD_TOLERANCE_EPS=1e-6`, `1e-9` and the least ε, `--run-ignored all`):
    /// it is red, naming the new counts, wherever the head no longer reads
    /// the table. The unordered column is the same row run with the
    /// on-face key kept at its parent's (`floor` read as `key` in
    /// `a_point_clear_of`'s key), the mutant the bars are set against.
    fn cells_at_1_1(chart: &str) -> Option<u32> {
        let row = test_utils::eps_row(Tol::witness().eps());
        if !CELLS_AT_1_1.iter().any(|&(c, _, _, _)| c == chart) {
            return None;
        }
        let &(_, _, head, unordered) = CELLS_AT_1_1
            .iter()
            .find(|&&(c, e, _, _)| c == chart && e == row)
            .unwrap_or_else(|| panic!("{chart} is measured at no ε row {row}"));
        (unordered - head >= 10).then(|| head + (unordered - head) / 2)
    }

    /// [`cells_at_1_1`]'s table: `(chart, ε, the head's count, the
    /// unordered search's count)`, cells before the witness of the cap
    /// 1.1 bands deep.
    const CELLS_AT_1_1: &[(&str, &str, u32, u32)] = &[
        ("pole", "1e-6", 78, 159),
        ("pole", "1e-9", 118, 199),
        ("pole", "least", 156, 178),
        ("tilt", "1e-6", 80, 88),
        ("tilt", "1e-9", 127, 187),
        ("tilt", "least", 145, 164),
        ("tilted1", "1e-6", 93, 113),
        ("tilted1", "1e-9", 154, 189),
        ("tilted1", "least", 170, 202),
    ];

    /// **The cells bars' table reads the head** (ignored: the tool that
    /// refreshes [`cells_at_1_1`]'s table): the cap 1.1 bands deep on
    /// `pole`, `tilt` and `tilted1` reads, at the run's ε, the head's
    /// count the table holds. Red, naming the counts it read, where it
    /// does not: re-measure both columns then, as [`cells_at_1_1`] says.
    #[test]
    #[ignore = "measures the cells bars' table; run at ε 1e-6, 1e-9 and the least ε to refresh it"]
    fn the_cells_bars_table_reads_the_head() {
        use crate::clearance::witness_stats;
        let eps = Tol::witness().eps();
        let mut read = Vec::new();
        for (chart, frame) in scan_charts(band())
            .into_iter()
            .filter(|(n, _)| ["pole", "tilt", "tilted1"].contains(&n.as_str()))
        {
            witness_stats::take();
            asks_in(1.1 * band(), frame);
            let most = witness_stats::take()
                .iter()
                .filter(|s| s.stop == "found")
                .map(|s| s.read)
                .max()
                .unwrap_or(0);
            let held = CELLS_AT_1_1
                .iter()
                .find(|&&(c, e, _, _)| c == chart && e == test_utils::eps_row(eps))
                .map(|&(_, _, head, _)| head);
            read.push((chart, most, held));
        }
        assert!(
            read.iter().all(|(_, most, held)| *held == Some(*most)),
            "at ε {eps:e} the head reads (chart, cells, the table's): {read:?}"
        );
    }

    /// The band the asks read at, the cap's depth unit.
    fn band() -> f64 {
        Band::linear(Tol::witness()).unwrap().escalate()
    }

    /// **The charts the cap scan reads**, for a cap `h` deep (one chart is
    /// posed by the cap's rim): R1's seven (about `+z`, `−z`, across the
    /// seam, about `(1, 2, 3)` and `(0.3, −1, 0.2)`, a microradian off the
    /// pole, and about the rim's own point), among them R2's two pinned
    /// ones (the pole and the seam), and R2's ten tilted frames from a
    /// fixed seed: seventeen charts.
    fn scan_charts(h: f64) -> Vec<(String, Frame<f64>)> {
        let z = h - 1.0;
        let r = (1.0 - z * z).sqrt();
        let mut out: Vec<(String, Frame<f64>)> = vec![
            (
                "pole".into(),
                Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ),
            (
                "antipole".into(),
                Frame::new(Point3::origin(), -Vec3::unit_z(), Vec3::unit_x()),
            ),
            (
                "seam".into(),
                Frame::new(Point3::origin(), Vec3::unit_y(), -Vec3::unit_z()),
            ),
            (
                "tilt".into(),
                Frame::new(
                    Point3::origin(),
                    Vec3::new(1.0, 2.0, 3.0),
                    Vec3::new(3.0, 0.0, -1.0),
                ),
            ),
            (
                "tilt2".into(),
                Frame::new(
                    Point3::origin(),
                    Vec3::new(0.3, -1.0, 0.2),
                    Vec3::new(1.0, 0.3, 0.0),
                ),
            ),
            (
                "nearpole".into(),
                Frame::new(
                    Point3::origin(),
                    Vec3::new(1e-6, 0.0, 1.0),
                    Vec3::new(0.0, 1.0, 0.0),
                ),
            ),
            (
                "rimpole".into(),
                Frame::new(
                    Point3::origin(),
                    Vec3::new(r, 0.0, z),
                    Vec3::new(0.0, 1.0, 0.0),
                ),
            ),
        ];
        let mut x = 0.371_f64;
        let mut next = || {
            x = (x * 7.913 + 0.137).fract();
            2.0 * x - 1.0
        };
        for k in 0..10 {
            let axis = Vec3::new(next(), next(), next() + 0.05);
            let r = Vec3::new(next() + 0.02, next(), next());
            out.push((format!("tilted{k}"), Frame::new(Point3::origin(), axis, r)));
        }
        out
    }

    /// A refusal the shallow caps give: the wholeness search spent its
    /// budget with cells still live (the rim's cells, whose feet on the
    /// disc straddle its trim, are bounded only by their width).
    fn spent(r: &Option<EngineRefusal>) -> bool {
        matches!(
            r,
            Some(EngineRefusal::Budget {
                stop: CellBudget::WitnessCells { .. },
                ..
            })
        )
    }

    /// **A cap past the band clears and one within it refuses, on three
    /// charts** (the fast form of the cap scan): at the sphere's chart
    /// pole, about `(1, 2, 3)` from `(3, 0, −1)`, and the tilted frame
    /// `tilted1` that refused deepest before the search was ordered by its
    /// floor, at 0.5 to a thousand bands, disc first and cap first. Every
    /// cap 1.1 bands deep or more clears, reading no more than
    /// [`CELLS_BEFORE_A_WITNESS`] cells before its witness, and each at
    /// 1.1 no more than its bar ([`cells_at_1_1`]); at 0.9 or less
    /// each order refuses as the search's budget spent with cells live
    /// ([`CellBudget::WitnessCells`]). Red where a count, or a chart,
    /// decides a cap with a point past the band.
    #[test]
    fn a_cap_past_the_band_clears_and_one_within_it_refuses_on_three_charts() {
        for (chart, frame) in scan_charts(band())
            .into_iter()
            .filter(|(n, _)| ["pole", "tilt", "tilted1"].contains(&n.as_str()))
        {
            for k in [0.5, 0.9, 1.1, 1.5, 2.0, 3.0, 1e3] {
                crate::clearance::witness_stats::take();
                let read = asks_in(k * band(), frame);
                if k >= 1.1 {
                    assert!(
                        read.iter().all(Option::is_none),
                        "the cap {k} bands deep, chart {chart}: {read:?}"
                    );
                    let most = crate::clearance::witness_stats::take()
                        .iter()
                        .filter(|s| s.stop == "found")
                        .map(|s| s.read)
                        .max()
                        .unwrap_or(0);
                    assert!(
                        most <= CELLS_BEFORE_A_WITNESS,
                        "the cap {k} bands deep, chart {chart}: {most} cells before its witness"
                    );
                    if k == 1.1
                        && let Some(bar) = cells_at_1_1(&chart)
                    {
                        assert!(
                            most <= bar,
                            "the cap 1.1 bands deep, chart {chart}: {most} cells before its \
                             witness, over {bar}"
                        );
                    }
                } else {
                    assert!(
                        read.iter().all(spent),
                        "the cap {k} bands deep, chart {chart}: {read:?}"
                    );
                }
            }
        }
    }

    /// **The cap scan** (its slow form): every chart [`scan_charts`]
    /// gives (R2's twelve, R1's seven, seventeen in all), at 0.5 to 3000
    /// bands, disc first and cap first, at the run's ε. On each chart:
    /// no cap clears below one that refuses; every cap 1.1 bands deep or
    /// more clears, and every cap at 0.9 or less refuses as the budget
    /// spent ([`CellBudget::WitnessCells`]); and the verdicts are the
    /// same at a quarter of the search's budget; and no clearing cap reads
    /// more than [`CELLS_BEFORE_A_WITNESS`] cells before its witness. It
    /// prints the 1.02 and 1.05 bands' table (not asserted: a cap there
    /// may refuse at the band's scale, as on the reviewers' fresh charts).
    #[test]
    fn the_cap_scan_clears_past_the_band_on_every_chart_free_of_the_count() {
        use crate::clearance::witness_stats;
        let depths = [
            0.5, 0.9, 1.1, 1.15, 1.2, 1.3, 1.5, 1.7, 2.0, 2.5, 3.0, 4.0, 7.0, 13.0, 30.0, 70.0,
            300.0, 1000.0, 3000.0,
        ];
        let quarter = witness_stats::budget() / 4;
        let mut most = (0, String::new());
        for (ci, (chart, _)) in scan_charts(band()).into_iter().enumerate() {
            let mut refused_deeper_than_cleared = None;
            for &k in &depths {
                let frame = scan_charts(k * band())[ci].1;
                witness_stats::take();
                let Some(read) = asks_if_built(k * band(), frame) else {
                    println!(
                        "cap scan {chart} at {k} bands: not built at ε {}",
                        Tol::witness().eps()
                    );
                    continue;
                };
                for s in witness_stats::take().iter().filter(|s| s.stop == "found") {
                    if s.read > most.0 {
                        most = (s.read, format!("{chart} at {k} bands"));
                    }
                }
                let at_quarter = witness_stats::with_budget(quarter, || asks_in(k * band(), frame));
                let clear = read.iter().all(Option::is_none);
                assert_eq!(
                    clear,
                    at_quarter.iter().all(Option::is_none),
                    "{chart} at {k} bands: at the budget {read:?}, at a quarter {at_quarter:?}"
                );
                if k >= 1.1 {
                    assert!(clear, "{chart} at {k} bands: {read:?}");
                } else {
                    assert!(read.iter().all(spent), "{chart} at {k} bands: {read:?}");
                }
                if clear {
                    refused_deeper_than_cleared.get_or_insert(k);
                } else {
                    assert!(
                        refused_deeper_than_cleared.is_none(),
                        "{chart}: clear at {refused_deeper_than_cleared:?} bands and refused at {k}"
                    );
                }
            }
            let shallow: Vec<String> = [1.02, 1.05]
                .iter()
                .map(|&k| {
                    let frame = scan_charts(k * band())[ci].1;
                    witness_stats::take();
                    let Some(read) = asks_if_built(k * band(), frame) else {
                        return format!("{k}:unbuilt");
                    };
                    let live: Vec<usize> = witness_stats::take()
                        .iter()
                        .filter(|s| s.stop == "budget")
                        .map(|s| s.live_at_stop)
                        .collect();
                    let mark = if read.iter().all(Option::is_none) {
                        "C"
                    } else {
                        "R"
                    };
                    format!("{k}:{mark}{live:?}")
                })
                .collect();
            println!("cap scan {chart}: {}", shallow.join(" "));
        }
        println!("most cells read before a witness: {} ({})", most.0, most.1);
        assert!(
            most.0 <= CELLS_BEFORE_A_WITNESS,
            "{} cells before a witness, {}",
            most.0,
            most.1
        );
    }

    /// **A point off the cap is no witness for it**: the cap half a band
    /// deep, its sphere charted about `(1, 2, 3)` from `(3, 0, −1)`, so
    /// that its window is the whole sphere's chart and holds points of
    /// the sphere past the band from the disc outside the cap (the
    /// search reads them: its counts show stations off the cap read
    /// clear). The cap refuses, disc first and cap first. Red if a
    /// station is taken as a witness without the face's point door
    /// placing it on the cap: one such station clears the cap.
    #[test]
    fn a_point_off_the_cap_is_no_witness_for_it() {
        use crate::clearance::witness_stats;
        let frame = Frame::new(
            Point3::origin(),
            Vec3::new(1.0, 2.0, 3.0),
            Vec3::new(3.0, 0.0, -1.0),
        );
        witness_stats::take();
        let read = asks_in(0.5 * band(), frame);
        let searches = witness_stats::take();
        assert!(
            searches.iter().any(|s| s.clear_off > 0),
            "the window reaches points off the cap past the band: {searches:?}"
        );
        assert!(
            read.iter().all(Option::is_some),
            "the cap half a band deep, charted about (1, 2, 3): {read:?}"
        );
    }
}
