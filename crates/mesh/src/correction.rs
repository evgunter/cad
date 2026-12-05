//! **The correction**: what a lane does with a triangle its certificate
//! reads over δ (`crates/mesh/README.md` `[mesh.sizing]`, "the step is a
//! first guess, and the certificate decides"). The one home both lanes
//! read, the chart lane ([`crate::trimmed`]) and the rectangle lane
//! ([`crate::curved`]): the rule for the point ([`point`]), the budget
//! ([`MAX_CORRECTION_ROUNDS`]), one pass's points and the condition under
//! which they buy another round ([`Pass`]), and what happens to a point
//! that cannot be inserted (below).
//!
//! # The rule
//!
//! A face's lattice and rim chords are sized at δ from its chart's cell
//! bound, the coarsest step the bound allows. That is a first guess: a
//! triangle the constrained triangulation makes on a chord point the
//! lattice did not place can reach past one cell, and nothing bounds by
//! how much. So each triangle read over δ adds one point, on every row,
//! analytic and spline, and the face is triangulated again. The point is
//! the middle, where the triangulation runs, of the triangle's side whose
//! own chord stands farthest from the surface, among its sides that are
//! no constraint. A triangle of three constraint sides takes a point
//! inside itself. A face still over δ when the budget ends refuses typed
//! ([`TessellateError::CertificateExceeded`]).
//!
//! # Which verdict fires it, and why only that one
//!
//! The round fires on [`cert::Verdict::Exceeded`] alone: "reads over δ"
//! is that verdict. [`cert::verdict`] answers `Exceeded` from the bound,
//! δ and the rounding allowance at the triangle's own magnitude, and
//! reads no ε on that path. The one verdict that reads ε is the choice
//! between `Certified` and [`cert::Verdict::Unresolved`], inside the
//! rounding band. A point added on `Unresolved` would let ε choose
//! between two meshes, against `docs/DESIGN.md` `[tolerance.chordal]`
//! (the mesh is a function of the body and δ) and `[mesh.winding]`. So a
//! triangle left `Unresolved` adds no point, and its face refuses
//! [`TessellateError::RoundingUnresolved`].
//!
//! # A point that cannot be inserted
//!
//! Nothing is merged and nothing is moved, on either lane. There are
//! two ways a correction's point cannot go in, and each refuses the
//! face typed ([`TessellateError::Triangulation`]):
//!
//! - **at a vertex the triangulation already holds**: the point would
//!   be a second copy of that vertex;
//! - **on a constraint**: the point would split a boundary side with a
//!   vertex the neighbouring face does not have.
//!
//! The chart lane inserts its points before its constraints, so the
//! first is refused in `TrimmedFace::insert_points` and the second in
//! `constrain_boundary`, which finds a side realised through it. The
//! rectangle lane's constraints stand before its points go in, so it
//! asks the triangulation where the point lies and refuses either
//! answer before it inserts.
//!
//! What reaches them is stated to what was tried and no further. The
//! rule's point is a free side's middle or a triangle's centroid, so in
//! exact arithmetic it is never an existing vertex nor on a constraint;
//! in f64 a centroid of a triangle under four epsilons high can round
//! onto a side ([`chart_centroid`]), and a middle that rounds off its
//! side is argued away only for the rectangle lane's box (at the check
//! in `curved`). On the rectangle lane neither arm has been reached on a
//! valid body. What was run is a grid of forced first guesses over
//! seven bodies, not a search aimed at the arms: no cell of it reaches
//! the at-a-vertex arm, and a build that skips the point where this one
//! refuses answers every cell alike. The on-a-constraint arm was
//! reached only with the rule changed to prefer a constraint side. So
//! on valid bodies no row holds either arm, and a build without them
//! survives the suites: the one row that reaches the refusal is a body
//! outside `tessellate`'s contract
//! (`loops_the_meridian_guard_admits`' strutted cap).
//!
//! # Why the rectangle lane has one
//!
//! The rectangle lane's boundary runs lie on iso lines, but their chord
//! points need not be lattice nodes, and a triangle beside such a point
//! is no half cell: nothing bounds it in closed form
//! (`work/tesslane/the-curved-lanes-triangles-beside-an-off-lattice-chord-point-have-no-containment-bound.md`).
//! That face's refusal is `CertificateExceeded`, and this is what answers
//! it. No valid body found reaches it today: over the `mesh` and `sweep`
//! suites no rectangle-lane face reads over δ at its first guess, and
//! neither does any band of that row's two sweeps, since in the lattice
//! metric every such triangle measured certifies (PR 7615's body
//! carries the counts). So the lane's own row forces a coarser guess to
//! run it
//! (`curved::tests::an_over_delta_grid_is_corrected_and_refuses_typed_without_the_correction`).
//! It stays because the refusal it answers has no bound behind it: the
//! day a body's off-lattice chord point makes a triangle over δ, the
//! face takes a point and not a typed refusal, as on the chart lane.
//!
//! [`TessellateError::CertificateExceeded`]: crate::types::TessellateError::CertificateExceeded
//! [`TessellateError::RoundingUnresolved`]: crate::types::TessellateError::RoundingUnresolved
//! [`TessellateError::Triangulation`]: crate::types::TessellateError::Triangulation

use std::collections::HashSet;

use geom::Surface;
use geom_core::Point3;

use crate::cert;

/// **The correction's round budget.** **Termination.**
///
/// A face whose triangles still read over δ after this many rounds of
/// added points refuses
/// [`CertificateExceeded`](crate::types::TessellateError::CertificateExceeded).
/// It is a budget, not a proof: nothing bounds the rounds a face needs.
///
/// The value is a margin and no derived bound. MEASURED, not held by a
/// row: the suites' natural faces and the forced rows (`trimmed::tests`,
/// `curved::tests`) all take fewer rounds than this, and PR 7615's body
/// carries the counts. Each forced row asserts its rounds within the
/// budget and pins no count but
/// `trimmed::tests::a_face_takes_both_cures_fold_first_on_two_counts`;
/// none ends at the budget. A first guess forced coarser than the rows'
/// reaches it and passes it.
///
/// Both lanes read it, through [`budget`].
pub(crate) const MAX_CORRECTION_ROUNDS: usize = 6;

/// The correction's budget: [`MAX_CORRECTION_ROUNDS`], or under
/// `cfg(test)` an override a row sets (`tests::ROUNDS`).
pub(crate) fn budget() -> usize {
    #[cfg(test)]
    if let Some(k) = tests::ROUNDS.with(std::cell::Cell::get) {
        return k;
    }
    MAX_CORRECTION_ROUNDS
}

/// The target a lane's first guess is sized at: δ, or under `cfg(test)`
/// a coarser one a row sets (`tests::STEP_SCALE`, the factor on the
/// steps, so its square on the target). Both lanes' step readers and the
/// chord pass's tightening pass through here, so one seam coarsens
/// either lane's lattice and the rims tightened to it.
///
/// **What a forced guess is.** The lattice a natural run lays at the
/// coarser target, with every structural cap the step functions carry
/// (`sizing::MAX_ANGULAR_STEP`, the periodic caps), while the rims' own
/// chord counts and every certificate stay at δ. So the first guess is a
/// lattice some natural run makes, on a face no natural run pairs it
/// with: its triangles read over δ, which is what the rows need. Scaling
/// the steps themselves went past the caps (a ball laid on two columns),
/// a face no natural guess makes at any target.
pub(crate) fn first_guess_target(delta: f64) -> f64 {
    #[cfg(test)]
    let scale = tests::STEP_SCALE.with(std::cell::Cell::get);
    #[cfg(not(test))]
    let scale = 1.0_f64;
    delta * scale.powi(2)
}

/// The middle of side `k` (corner `k` to corner `k + 1`) in the chart.
pub(crate) fn chart_middle(uv: &[[f64; 2]; 3], k: usize) -> (f64, f64) {
    let j = (k + 1) % 3;
    (
        geom::mid_param(uv[k][0], uv[j][0]),
        geom::mid_param(uv[k][1], uv[j][1]),
    )
}

/// A triangle's centroid in the chart: a point strictly inside it where
/// the triangulation runs in the chart.
///
/// **The f64 premise**: strictly inside for a triangle at least four
/// epsilons of its largest coordinate high (held to the triangulation's
/// exact location by
/// `trimmed::tests::a_point_placed_inside_a_kept_triangle_is_strictly_inside_it`).
/// A thinner triangle's centroid can round onto a side, and a point on
/// a constraint refuses the face typed (the module doc, "A point that
/// cannot be inserted"). Both lanes read this one function, the chart
/// lane through `trimmed::TrimmedFace::inside_point`.
pub(crate) fn chart_centroid(uv: &[[f64; 2]; 3]) -> (f64, f64) {
    (
        (uv[0][0] + uv[1][0] + uv[2][0]) / 3.0,
        (uv[0][1] + uv[1][1] + uv[2][1]) / 3.0,
    )
}

/// **The point a triangle read over δ adds** (module docs, "The rule").
///
/// `p` is the triangle's corners in space and `free[k]` whether its side
/// from corner `k` to corner `k + 1` is no constraint. `middle(k)` is
/// that side's middle in the chart, taken where the lane's triangulation
/// runs; `inside` is the lane's point inside the triangle, asked only
/// where all three sides are constraints.
///
/// A side's distance is its chord's middle against the surface at the
/// side's middle, one surface evaluation for each free side. The side
/// chosen is the free one whose distance is greatest; a side along a
/// ruling of a ruled chart has its chord on the surface, a distance of
/// nothing, and is chosen last. A constraint side is never chosen: a boundary side's
/// middle is the neighbouring face's to place, and a crease link's is the
/// crease's. Among equal distances the later side wins. No ε is read, and
/// nothing but the triangle's own corners.
///
/// **What is shown for the rule, and what is not.** On one body with
/// its first guess forced coarse, the rule meshes every cell that a
/// point at the triangle's centroid or at the middle of the longest
/// free side meshes, and cells neither does. No natural face reads the
/// difference: nothing shows the rule better on a body with its own
/// first guess
/// (`work/tesslane/the-corrections-point-rule-is-not-shown-better-than-a-centroid.md`
/// has the grid and what limits it).
pub(crate) fn point(
    surface: &Surface<f64>,
    p: [Point3<f64>; 3],
    free: [bool; 3],
    middle: impl Fn(usize) -> (f64, f64),
    inside: impl FnOnce() -> (f64, f64),
) -> (f64, f64) {
    let sag = |k: usize| {
        let (a, b) = (p[k], p[(k + 1) % 3]);
        let (u, v) = middle(k);
        let s = surface.eval(u, v);
        ((s.x - geom::mid_param(a.x, b.x)).powi(2)
            + (s.y - geom::mid_param(a.y, b.y)).powi(2)
            + (s.z - geom::mid_param(a.z, b.z)).powi(2))
        .sqrt()
    };
    let sags: [Option<f64>; 3] = core::array::from_fn(|k| free[k].then(|| sag(k)));
    match (0..3)
        .filter_map(|k| sags[k].map(|s| (k, s)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
    {
        Some((k, _)) => middle(k),
        None => inside(),
    }
}

/// **Whether a triangle's verdict asks for a point**: on
/// [`cert::Verdict::Exceeded`] alone (module docs, "Which verdict fires
/// it, and why only that one"). The one spelling both lanes read. An
/// `Unresolved` triangle does not fire: that verdict is the one ε
/// decides, and a point added on it would let ε choose the mesh.
pub(crate) fn fires(verdict: cert::Verdict) -> bool {
    verdict == cert::Verdict::Exceeded
}

/// **One pass's correction points**, each location once: a side's middle
/// is asked by both its triangles, and a location queued twice would
/// enter the next pass at a vertex already there, which refuses (module
/// docs, "A point that cannot be inserted").
#[derive(Debug, Default)]
pub(crate) struct Pass {
    points: Vec<(f64, f64)>,
    seen: HashSet<(u64, u64)>,
}

impl Pass {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// Queues the point of a triangle read over δ.
    pub(crate) fn push(&mut self, (u, v): (f64, f64)) {
        if self.seen.insert((u.to_bits(), v.to_bits())) {
            self.points.push((u, v));
        }
    }

    /// **Whether this pass buys another round**, and with which points:
    /// some triangle read over δ, the face's worst bound is a number (a
    /// NaN bound is `Exceeded` and no point cures it, so the face goes
    /// to its refusal), and fewer than [`budget`] rounds have `run`.
    /// `None` sends the face to its verdict.
    pub(crate) fn round(self, verdict: &cert::FaceVerdict, run: usize) -> Option<Vec<(f64, f64)>> {
        let more = !self.points.is_empty() && !verdict.worst().is_nan() && run < budget();
        if more {
            crate::measure::note("corr_added", self.points.len() as f64);
        }
        more.then_some(self.points)
    }
}

/// Records the rounds a face ran, for the rows that read them
/// (`tests::USED`). Nothing in a shipped build.
#[allow(unused_variables, clippy::missing_const_for_fn)]
pub(crate) fn note_rounds(rounds: usize) {
    crate::measure::note("corr_rounds", rounds as f64);
    #[cfg(test)]
    tests::USED.with(|used| used.set(used.get().max(rounds)));
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(crate) mod tests {
    use super::*;

    thread_local! {
        /// A factor on both lanes' analytic steps, its square on the
        /// target they are sized at ([`first_guess_target`]), 1
        /// unless a row sets it. A row cannot do without it: no body of
        /// the lib's rows reaches the rectangle lane's correction or the
        /// chart lane's budget end at its shipped first guess, and the
        /// refusal has to be reached through the real call path.
        pub(crate) static STEP_SCALE: std::cell::Cell<f64> =
            const { std::cell::Cell::new(1.0) };
        /// The correction's budget, when a row sets it ([`budget`]). A
        /// row cannot do without it: "refuses typed without the
        /// correction" is the same face at a budget of nothing.
        pub(crate) static ROUNDS: std::cell::Cell<Option<usize>> =
            const { std::cell::Cell::new(None) };
        /// The most rounds a face on this thread ran ([`note_rounds`]). A
        /// row cannot do without it: a mesh does not say how many rounds
        /// made it, and the rows pin that the correction ran and how often.
        pub(crate) static USED: std::cell::Cell<usize> =
            const { std::cell::Cell::new(0) };
    }

    /// Runs `f` with the first guess scaled by `scale` and the budget at
    /// `rounds` (`None`: the shipped one), and returns its answer with
    /// the most rounds a face ran. Restores both seams.
    pub(crate) fn forced<R>(
        scale: f64,
        rounds: Option<usize>,
        f: impl FnOnce() -> R,
    ) -> (R, usize) {
        STEP_SCALE.with(|s| s.set(scale));
        ROUNDS.with(|b| b.set(rounds));
        USED.with(|u| u.set(0));
        let answer = f();
        STEP_SCALE.with(|s| s.set(1.0));
        ROUNDS.with(|b| b.set(None));
        (answer, USED.with(std::cell::Cell::get))
    }

    /// The farthest a sphere-face triangle of `mesh` stands from its own
    /// sphere, over a 9-per-side barycentric lattice of each triangle:
    /// the sampled oracle both lanes' forced rows read, independent of
    /// the certificate.
    pub(crate) fn farthest_from_its_sphere(body: &topo::Body<f64>, mesh: &crate::Mesh) -> f64 {
        let mut worst = 0.0_f64;
        for patch in &mesh.patches {
            let Ok(Surface::Sphere { frame, radius }) = body.face_surface(patch.face) else {
                continue;
            };
            let c = frame.origin();
            for t in &patch.triangles {
                let [a, b, d] = t.map(|i| mesh.positions[i as usize]);
                for i in 0..=8u8 {
                    for j in 0..=(8 - i) {
                        let (wa, wb) = (f64::from(i) / 8.0, f64::from(j) / 8.0);
                        let wd = 1.0 - wa - wb;
                        let x = wa * a.x + wb * b.x + wd * d.x - c.x;
                        let y = wa * a.y + wb * b.y + wd * d.y - c.y;
                        let z = wa * a.z + wb * b.z + wd * d.z - c.z;
                        worst = worst.max((radius.get() - (x * x + y * y + z * z).sqrt()).abs());
                    }
                }
            }
        }
        worst
    }

    fn unit_cylinder() -> Surface<f64> {
        Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                geom_core::Vec3::new(0.0, 0.0, 1.0),
                geom_core::Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        }
    }

    /// A chart triangle on the unit cylinder whose sides turn 0.4, 0.3
    /// and 0.1 about the axis: side 0 sags most, side 2 least.
    fn triangle() -> (Surface<f64>, [[f64; 2]; 3], [Point3<f64>; 3]) {
        let s = unit_cylinder();
        let uv = [[0.0, 0.0], [0.4, 0.0], [0.1, 1.0]];
        let p = uv.map(|[u, v]| s.eval(u, v));
        (s, uv, p)
    }

    /// **The point is never on a constraint side, and three constraint
    /// sides take the inside point** (module docs, "The rule"). On one
    /// triangle whose side 0 sags most:
    ///
    /// - all sides free: side 0's middle;
    /// - side 0 a constraint: the middle of the free side that sags most
    ///   of the rest (side 1), never side 0's. Red where the `free`
    ///   filter is dropped, and where a constraint side is preferred;
    /// - every side a constraint: the lane's inside point, and no
    ///   middle. Red where the fallback is a side's middle.
    #[test]
    fn the_point_is_a_free_sides_middle_and_three_constraints_take_the_inside_point() {
        let (s, uv, p) = triangle();
        let middle = |k: usize| chart_middle(&uv, k);
        let inside = || chart_centroid(&uv);
        let at = |free: [bool; 3]| point(&s, p, free, middle, inside);
        assert_eq!(at([true; 3]), middle(0), "the side that sags most");
        assert_eq!(
            at([false, true, true]),
            middle(1),
            "its most-sagging side a constraint: the free side that sags most"
        );
        assert_eq!(
            at([false, false, true]),
            middle(2),
            "one free side: that one, though it sags least"
        );
        assert_eq!(at([false; 3]), inside(), "three constraints: inside");
        for k in 0..3 {
            assert_ne!(at([false; 3]), middle(k), "three constraints: no middle");
        }
    }

    /// **A side's chart middle is off the other two sides, down to a
    /// stated thinness**: the premise "the point is on a free side and so
    /// on no constraint" rests on. On triangles from height 1 down to
    /// eight epsilons of their base, at coordinates up to `10⁶`, each
    /// side's [`chart_middle`] is strictly off the lines of the other two
    /// sides by an exact orientation, and within the closed side it
    /// is the middle of. Below that height a middle can round onto a
    /// neighbouring side; a lane's insertion refuses it (module docs, "A
    /// point that cannot be inserted").
    #[test]
    fn a_sides_middle_is_off_the_other_two_sides_down_to_eight_epsilons() {
        let side =
            |a: [f64; 2], b: [f64; 2], q: (f64, f64)| robust_sign(a[0], a[1], b[0], b[1], q.0, q.1);
        for base in [1.0, 1e3, 1e6] {
            // Down to `2⁻⁴⁹` of the base, eight of its epsilons.
            for k in 0..=49 {
                let height = base * 0.5_f64.powi(k);
                for apex in [0.0, 0.3, 0.5, 1.0] {
                    let uv = [
                        [base, base],
                        [2.0 * base, base],
                        [base + apex * base, base + height],
                    ];
                    for s in 0..3 {
                        let m = chart_middle(&uv, s);
                        for other in [(s + 1) % 3, (s + 2) % 3] {
                            assert_ne!(
                                side(uv[other], uv[(other + 1) % 3], m),
                                0,
                                "base {base}, height {height:e}, apex {apex}: side {s}'s \
                                 middle on side {other}"
                            );
                        }
                    }
                }
            }
        }
    }

    /// The sign of the orientation of `(a, b, q)`, by the exact
    /// two-product expansion (`geom_core`'s predicate is over points of
    /// its own types; this row needs three bare pairs).
    fn robust_sign(ax: f64, ay: f64, bx: f64, by: f64, qx: f64, qy: f64) -> i8 {
        let two_product = |x: f64, y: f64| {
            let p = x * y;
            (p, x.mul_add(y, -p))
        };
        // (bx - ax)(qy - ay) - (by - ay)(qx - ax); the differences are
        // exact at this row's magnitudes (Sterbenz, or a power-of-two
        // spread under 2⁵³), so the sign is the sign of the two exact
        // products' difference.
        let (l, le) = two_product(bx - ax, qy - ay);
        let (r, re) = two_product(by - ay, qx - ax);
        let d = (l - r) + (le - re);
        if d > 0.0 {
            1
        } else if d < 0.0 {
            -1
        } else {
            0
        }
    }

    /// **The round fires on `Exceeded` alone** ([`fires`]): not on
    /// `Certified`, and not on `Unresolved`, the verdict ε decides. A
    /// unit row on the one spelling both lanes read, because no body of
    /// the suites gives a triangle whose first verdict is `Unresolved` and
    /// which a point would then change: with both lanes firing on
    /// `Unresolved` too, no other row moves. Red where `fires` answers
    /// for `Unresolved`. The three verdicts are made by `cert::verdict`
    /// itself, at the same bound a hair past δ: at a magnitude whose
    /// rounding is small it is `Exceeded`; at one whose rounding covers
    /// the excess, `Certified` under a coarse ε and `Unresolved` under a
    /// fine one.
    #[test]
    fn the_round_fires_on_exceeded_alone() {
        use crate::sizing::Eps;
        let (delta, bound) = (1.0, 1.0 + 1e-12);
        let within = cert::verdict(0.5, delta, 1.0, Eps::exactly(1e-9));
        let over = cert::verdict(bound, delta, 1.0, Eps::exactly(1e-9));
        let absorbed = cert::verdict(bound, delta, 1e3, Eps::exactly(1e-9));
        let unresolved = cert::verdict(bound, delta, 1e3, Eps::exactly(1e-14));
        assert_eq!(within, cert::Verdict::Certified);
        assert_eq!(over, cert::Verdict::Exceeded);
        assert_eq!(absorbed, cert::Verdict::Certified);
        assert!(
            matches!(unresolved, cert::Verdict::Unresolved { .. }),
            "the same bound under a fine ε: {unresolved:?}"
        );
        assert!(fires(over), "over δ past its rounding: a point");
        assert!(!fires(within) && !fires(absorbed), "certified: none");
        assert!(!fires(unresolved), "the verdict ε decides: none");
    }

    /// **The loop tail's condition** ([`Pass::round`]): another round
    /// only with a point queued, a worst bound that is a number, and the
    /// budget not yet run; a location queued twice is one point.
    #[test]
    fn a_pass_buys_a_round_only_below_the_budget_and_queues_a_location_once() {
        let eps = crate::sizing::Eps::exactly(1e-9);
        let over = || {
            let mut v = cert::FaceVerdict::new();
            assert_eq!(v.read(2.0, 1.0, 1.0, eps), cert::Verdict::Exceeded);
            v
        };
        let queued = || {
            let mut pass = Pass::new();
            pass.push((0.25, 0.5));
            pass.push((0.25, 0.5));
            pass
        };
        assert_eq!(queued().round(&over(), 0), Some(vec![(0.25, 0.5)]));
        assert_eq!(
            queued()
                .round(&over(), MAX_CORRECTION_ROUNDS - 1)
                .map(|p| p.len()),
            Some(1)
        );
        assert_eq!(
            queued().round(&over(), MAX_CORRECTION_ROUNDS),
            None,
            "budget run"
        );
        assert_eq!(Pass::new().round(&over(), 0), None, "nothing queued");
        let mut nan = cert::FaceVerdict::new();
        nan.read(f64::NAN, 1.0, 1.0, eps);
        assert_eq!(
            queued().round(&nan, 0),
            None,
            "a NaN bound is cured by no point"
        );
    }
}
