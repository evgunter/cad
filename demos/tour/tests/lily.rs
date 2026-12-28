//! `demo_tour::lily`'s tests.

pub(crate) mod review_probes {
    use core::f64::consts::PI;
    use demo_tour::booleans::finished;
    use demo_tour::lily::*;
    use pncad::authoring::p2;
    use pncad::geom_core::Tol;
    use pncad::geom_core::{Point3, Vec3};
    use pncad::prelude::start;
    use pncad::profile::{ArcSweep, Center};
    use pncad::sweep::WedgeFrames;
    use pncad::topo::Body;
    use pncad::topo::Surface;

    fn pieces() -> Vec<Piece<f64>> {
        plant::<f64>(Tol::witness())
    }

    fn body<'a>(ps: &'a [Piece<f64>], name: &str) -> &'a Body<f64> {
        &ps.iter().find(|p| p.name == name).expect("piece").body
    }

    /// A stored torus: its frame's origin and axis, the major and minor
    /// radii, and the frame's `u_ref`.
    type Torus = (Point3<f64>, Vec3<f64>, f64, f64, Vec3<f64>);

    /// The numbers a [`Torus`] stores, to compare two of them by.
    fn stored((c, a, major, minor, u): &Torus) -> [f64; 11] {
        [c.x, c.y, c.z, a.x, a.y, a.z, *major, *minor, u.x, u.y, u.z]
    }

    /// The body's torus carriers, one of each: faces that store
    /// the same one are one tube.
    fn tori(b: &Body<f64>) -> Vec<Torus> {
        let mut found: Vec<Torus> = Vec::new();
        for (fk, _) in b.faces() {
            if let Ok(Surface::Torus { frame, ring }) = b.face_surface(fk) {
                let t = (
                    frame.origin(),
                    frame.axis(),
                    ring.major_radius(),
                    ring.minor_radius(),
                    frame.u_ref(),
                );
                if !found.iter().any(|f| stored(f) == stored(&t)) {
                    found.push(t);
                }
            }
        }
        found
    }

    /// The single torus carrier a tube stores, which is what licenses
    /// `weld_circle` to take the first torus face it finds.
    fn torus(b: &Body<f64>) -> Torus {
        let found = tori(b);
        assert_eq!(found.len(), 1, "one tube, one torus: {found:?}");
        found[0]
    }

    /// Independently re-derived joint data (reviewer's own turtle
    /// algebra, computed outside this codebase — NOT lifted from
    /// [`Turtle`]): world (x, z) of the two stem joints and the unit
    /// tangents there.
    ///
    /// They are literals because the walk is the scene's own: no door
    /// answers where a path puts its next joint, and these are the
    /// independent oracle for the frames the tube door reports.
    const P1: (f64, f64) = (-0.3640807271660629, 1.87303296707956);
    const T1: (f64, f64) = (-0.374606593415912, 0.9271838545667874);
    const P2: (f64, f64) = (-2.4599453279967154, 1.2322628544225218);
    const T2: (f64, f64) = (0.20791169081775934, -0.9781476007338056);
    const T3: (f64, f64) = (0.17364817766693053, -0.984807753012208);
    /// The flower's globe centre: P2 (the arch's own last spine
    /// point, since the flower is welded there and not set back) plus
    /// the neck's drop plus `FLOWER_TOP` along T2.
    const SPHERE1_C: (f64, f64) = (-2.3668444700923885, 0.7942577551075498);

    /// The degeneracy floor for [`assert_two_cap_planes`], and the
    /// only number in this probe that is a THRESHOLD rather than a
    /// measurement.
    ///
    /// It sits between the two windows in play. Below it is
    /// `assert_cap`'s own arithmetic: 1e-12 on the point-in-plane
    /// residual and 1e-14 on the parallelism, so two frames closer
    /// together than those are literally one plane as far as that
    /// check can see, and its disjunction over the two would be a
    /// single test wearing a disjunction's clothes. Above it is the
    /// scene: the closest the lily's own cap pairs come is the arch's
    /// `sin(10°) ≈ 0.17` of normal angle (a 170° wedge), five orders
    /// clear. A floor here is therefore unreachable by float noise
    /// and nowhere near any real value — it fails only on an actual
    /// collapse, and it is not a second, weaker copy of the placement
    /// claim.
    const CAP_DISTINCT: f64 = 1e-6;

    /// A tube's two joint frames are two DISTINCT planes.
    ///
    /// This is the floor under [`assert_cap`]'s disjunction, and it is
    /// what the disjunction cannot supply for itself: a body whose two
    /// frames had collapsed onto one plane satisfies every
    /// single-target call trivially, because the existential can no
    /// longer tell "both ends are where they should be" from "the ends
    /// are the same plane and one of them happens to be right". The
    /// arch is incidentally covered — its two calls carry different
    /// targets, so a collapse would fail one of them — but the stem
    /// and the pedicel each get ONE call per free end and nothing else
    /// is watching.
    ///
    /// Two planes are the same plane when their normals are parallel
    /// AND they carry the same offset, so distinctness is the
    /// disjunction of the two ways out: a normal angle, or a
    /// separation along the normal. Either alone would be wrong — a
    /// 180° wedge has parallel caps at different offsets, and a
    /// closing wedge has near-coincident caps at a real angle.
    fn assert_two_cap_planes(caps: &WedgeFrames<f64>, what: &str) {
        let (a, b) = (caps.start, caps.end);
        let angle = a.axis.cross(b.axis).norm();
        let offset = (b.origin - a.origin).dot(a.axis).abs();
        assert!(
            angle > CAP_DISTINCT || offset > CAP_DISTINCT,
            "{what}: the two joint frames are ONE plane (normal angle {angle:.3e}, \
             offset {offset:.3e}) — every single-target cap assertion on this body \
             is vacuous until they separate"
        );
    }

    /// One of the tube's two JOINT FRAMES passes through world point
    /// `p` (xz-plane) with normal parallel to `t` — i.e. the tube's
    /// end tangent THERE is `t`.
    ///
    /// The frames come from `sweep::revolved_caps`. Which of
    /// the two ends answers is the revolve's business, so both are
    /// offered — that
    /// is a two-element check against NAMED caps, not a search of the
    /// whole boundary. What the disjunction is NOT free to do is get
    /// easier as the caps converge, so
    /// [`assert_two_cap_planes`] runs first on every call.
    ///
    /// **The sign is part of the claim.** A cap frame's `axis` is the
    /// stored plane normal in CHART sense (`topo::readback::face_pose`
    /// is explicit that it is not corrected by the face's orientation
    /// sense), and `revolve`'s partial path builds the start cap's
    /// plane from the profile chain REVERSED and the end cap's from
    /// the same chain forward (`sweep::revolve::partial`, phases 1 and
    /// 4). The two therefore disagree by construction, in the one way
    /// that makes both of them point OUT of the solid: the start cap's
    /// normal is minus the tube's tangent there, the end cap's is plus
    /// it. That is a per-cap rule, not a per-call one — it says what
    /// each frame must be IF it is the one at this joint — so it costs
    /// the disjunction nothing, and it closes the hole where an
    /// anti-parallel normal read as "parallel to the tangent".
    fn assert_cap(caps: &WedgeFrames<f64>, p: (f64, f64), t: (f64, f64), what: &str) {
        assert_two_cap_planes(caps, what);
        let tv = Vec3::new(t.0, 0.0, t.1);
        let hit =
            [(caps.start, -1.0), (caps.end, 1.0)]
                .into_iter()
                .any(|(pose, outward): (_, f64)| {
                    let (o, n) = (pose.origin, pose.axis);
                    n.cross(tv).norm() < 1e-14
                        && outward * n.dot(tv) > 0.0
                        && (Point3::new(p.0, 0.0, p.1) - o).dot(n).abs() < 1e-12
                });
        assert!(
            hit,
            "{what}: neither joint frame passes through the joint with the joint \
             tangent, in the cap's own outward sense"
        );
    }

    /// The section's area: two circular segments on one chord, each
    /// `R²(θ − sin θ)/2` for its own radius `R` and turn `θ`.
    fn lance_area(l: Lance) -> f64 {
        segment_area(l, l.ridge) + segment_area(l, l.keel)
    }

    /// The section centroid's signed height above the chord (toward
    /// the ridge). A circular segment's centroid sits
    /// `4R·sin³(θ/2) / (3(θ − sin θ))` from its circle's centre, and
    /// that centre is `R·cos(θ/2)` on the far side of the chord.
    fn lance_centroid_rise(l: Lance) -> f64 {
        let moment = |h: f64| {
            let (r, th) = segment(l, h);
            let rise =
                4.0 * r * (0.5 * th).sin().powi(3) / (3.0 * (th - th.sin())) - r * (0.5 * th).cos();
            segment_area(l, h) * rise
        };
        (moment(l.ridge) - moment(l.keel)) / lance_area(l)
    }

    /// The volume of either short leaf, by Pappus: the section carried
    /// square to an arc through its chord's middle, with the centroid
    /// that far above it, OUTSIDE the arc's centre, so its path is
    /// `len + |curl|·rise`. `lily_leaf_c` is `lily_leaf_b` mirrored.
    pub(crate) fn short_leaf_volume() -> f64 {
        lance_area(LEAF_B.section)
            * LEAF_B
                .curl
                .abs()
                .mul_add(lance_centroid_rise(LEAF_B.section), LEAF_B.len)
    }

    /// The circular segment between the chord and the arc rising `h`:
    /// `R²(θ − sin θ)/2`.
    fn segment_area(l: Lance, h: f64) -> f64 {
        let (r, th) = segment(l, h);
        0.5 * r * r * (th - th.sin())
    }

    /// The radius and turn of the arc through both margins rising `h`
    /// at the midrib.
    fn segment(l: Lance, h: f64) -> (f64, f64) {
        let c = l.width;
        (
            (0.25 * c * c + h * h) / (2.0 * h),
            4.0 * (2.0 * h / c).atan(),
        )
    }

    /// Claim: G1-by-construction, read from STORED geometry — and the
    /// stored geometry IS the world-coordinate intent, not a
    /// reconstruction of it. Nothing on the tube door's path goes
    /// profile → bulge → radius, so every quantity the caller handed
    /// in comes back bit-for-bit and is asserted with `==`: the
    /// turtle's ring centres and radials, the ring radii, and the tube
    /// radii. Only the DERIVED joint data (cap plane through a joint
    /// point, with the joint tangent as its normal) is windowed, and
    /// only because a cap frame is trigonometry away from the stored
    /// carrier. The stem as shipped is one shell that stores the same two
    /// tori as the tubes it is unioned from.
    #[test]
    fn stem_joints_are_g1_in_the_stored_geometry() {
        let tubes = stem_tubes::<f64>(Tol::witness());
        let (stem, arch, pedicel) = (&tubes.lower, &tubes.arch, &tubes.pedicel);
        let ps = pieces();
        let shipped = body(&ps, "lily_stem");
        assert_eq!(shipped.shells().count(), 1, "the shipped stem is one shell");
        assert_eq!(
            tori(shipped).iter().map(stored).collect::<Vec<_>>(),
            [stored(&torus(&stem.body)), stored(&torus(&arch.body))],
            "the shipped stem's two tubes"
        );
        // The stem: the turtle stands at the origin facing +z and
        // turns LEFT on a 5 m ring, so the centre is one ring radius
        // along the left normal −x̂ and the start radial is +x̂ — both
        // exact decimals, and both stored as such. The spine axis is
        // −ŷ because a left turn in the xz-plane is a right-handed
        // rotation about −ŷ.
        let (c, a, big_r, r, u) = torus(&stem.body);
        assert_eq!((c.x, c.y, c.z), (-5.0, 0.0, 0.0), "stem ring centre");
        assert_eq!((a.x, a.y, a.z), (0.0, -1.0, 0.0), "stem spine axis");
        assert_eq!((u.x, u.y, u.z), (1.0, 0.0, 0.0), "stem u_ref");
        assert_eq!((big_r, r), (5.0, 0.060), "stem radii");
        // The arch and pedicel ring centres are turtle-walked, so the
        // literals are the reviewer's independent derivation — but they
        // are stored EXACTLY as the walk produced them, so the radii, which are authored decimals, are `==`.
        let (c2, a2, big_r2, r2, _) = torus(&arch.body);
        assert!((c2.x - -1.3839829671895292).abs() < 1e-12);
        assert!((c2.z - 1.460965714322057).abs() < 1e-12);
        assert_eq!((a2.x, a2.y, a2.z), (0.0, -1.0, 0.0), "arch spine axis");
        assert_eq!((big_r2, r2), (1.1, 0.052), "arch radii");
        let (_, a3, big_r3, r3, _) = torus(&pedicel.body);
        assert_eq!((a3.x, a3.y, a3.z), (0.0, -1.0, 0.0), "pedicel spine axis");
        assert_eq!((big_r3, r3), (0.42, 0.032), "pedicel radii");
        // Joint 0: the stem's FREE end. The turtle stands at the
        // origin facing +z (`plant`'s `root`), so unlike every joint
        // below this frame is authored and exact rather than walked —
        // no literal to derive, and no reason for the stem's start to
        // be the one frame in the chain nothing looks at.
        assert_cap(&stem.caps, (0.0, 0.0), (0.0, 1.0), "stem start");
        // Joint 1: stem end / arch start share point P1 and tangent T1.
        assert_cap(&stem.caps, P1, T1, "stem end");
        assert_cap(&arch.caps, P1, T1, "arch start");
        // Joint 2: arch end at P2 with tangent T2 (the flower hangs here).
        assert_cap(&arch.caps, P2, T2, "arch end");
        // The fork reuses P1; the pedicel's START tangent is the
        // authored (cos150, sin150), not T1 — branch, not continuation.
        assert_cap(
            &pedicel.caps,
            P1,
            (f64::cos(deg(150.0)), f64::sin(deg(150.0))),
            "pedicel start",
        );
    }

    /// Claim: the lantern axes ARE the stem tangents, and the globe
    /// sits at attach + (neck drop + top)·dir — read off the stored
    /// sphere and the two cones (neck and pucker), not off the
    /// construction code.
    #[test]
    fn lantern_axes_are_the_stored_stem_tangents() {
        let ps = pieces();
        // The bud is three partial revolves on three tilted axes, so
        // its claim is a different one and lives in
        // `the_buds_three_axes_form_the_authored_tripod`.
        for (name, t, cen, rad) in [("lily_lantern", T2, SPHERE1_C, FLOWER_GLOBE)] {
            let b = body(&ps, name);
            let tv = Vec3::new(t.0, 0.0, t.1);
            let mut saw_sphere = false;
            let mut cones = 0usize;
            for (fk, _) in b.faces() {
                match b.face_surface(fk) {
                    Ok(Surface::Sphere { frame, radius, .. }) => {
                        let (center, axis) = (frame.origin(), frame.axis());
                        saw_sphere = true;
                        assert!(
                            axis.cross(tv).norm() < 1e-14,
                            "{name}: sphere axis || tangent"
                        );
                        assert!((center.x - cen.0).abs() < 1e-12, "{name} center.x");
                        assert!(center.y.abs() < 1e-15, "{name} center.y");
                        assert!((center.z - cen.1).abs() < 1e-12, "{name} center.z");
                        assert!((radius.get() - rad).abs() < 1e-15, "{name} radius");
                    }
                    Ok(Surface::Cone { frame, .. }) => {
                        let axis = frame.axis();
                        cones += 1;
                        assert!(
                            axis.cross(tv).norm() < 1e-14,
                            "{name}: cone axis || tangent"
                        );
                    }
                    _ => {}
                }
            }
            assert!(
                saw_sphere && cones == 2,
                "{name}: sphere zone between a neck cone and a conical pucker, \
                 both coaxial with the stem tangent, each one face — saw \
                 {cones} cone faces"
            );
        }
    }

    /// **The weld builds.** The lantern's throat disk against the stem's
    /// end cap is an exact coincident planar pair, and the lantern's neck
    /// rim lies on the arch's torus wall as its terminal meridian circle.
    /// The union is one shell, valid at tier 3, its volume the two parts'
    /// sum (they meet on the disc and the circle alone).
    #[test]
    fn the_weld_builds_through_the_cone_torus_pair() {
        let tol = Tol::witness();
        let ps = pieces();
        let (lant, stem) = (body(&ps, "lily_lantern"), body(&ps, "lily_stem"));
        let (lant, stem) = (
            &finished("lily_lantern", lant.clone(), tol),
            &finished("lily_stem", stem.clone(), tol),
        );
        let welded = pncad::topo::union(lant, stem, tol).expect("the weld builds");
        let welded = &welded.body().expect("a welded body").body;
        assert_eq!(welded.shells().count(), 1, "one welded shell");
        assert_eq!(
            pncad::topo::validate_geometric(welded, tol),
            Ok(()),
            "the weld is valid at tier 3"
        );
        let (got, parts) = (volume(welded, tol), volume(lant, tol) + volume(stem, tol));
        println!("weld: {got} vs the parts' {parts}");
        assert!(
            (got - parts).abs() <= 1e-9 * parts,
            "the weld's volume is the parts' sum: {got} vs {parts}"
        );
    }

    /// **The lantern's walls arrive whole.** A full revolve sweeps each
    /// wall in one band, so neither its two planar caps, the LIP disk and
    /// the THROAT disk, nor its curved walls are cut at a seam meridian
    /// into two faces on one carrier: a revolve that cut any wall fails
    /// here. The body as built is tier 2 and tier 3 clean.
    #[test]
    fn the_lanterns_caps_arrive_whole() {
        let tol = Tol::witness();
        let ps = pieces();
        let lant = body(&ps, "lily_lantern");
        let mut planar_pairs = 0usize;
        let mut curved_pairs = 0usize;
        for (k, _) in lant.edges() {
            let Ok(sides) = pncad::topo::readback::edge_sides(lant, k) else {
                continue;
            };
            if sides.plus.face == sides.minus.face || sides.plus.surface != sides.minus.surface {
                continue;
            }
            match lant.get_surface(sides.plus.surface) {
                Ok(Surface::Plane { .. }) => planar_pairs += 1,
                Ok(_) => curved_pairs += 1,
                Err(_) => {}
            }
        }
        // Each pair is counted from both of its two struts.
        assert_eq!(
            (planar_pairs, curved_pairs),
            (0, 0),
            "two whole planar caps (the lip disk and the throat disk) and three \
             whole curved walls (two cones, one sphere zone): no two faces share \
             a carrier"
        );
        assert_eq!(
            pncad::topo::validate_closed(lant),
            Ok(()),
            "tier 2 as built"
        );
        assert_eq!(
            pncad::topo::validate_geometric(lant, tol),
            Ok(()),
            "tier 3 as built"
        );
    }

    /// **The weld, as geometry.** The flower's neck circle and the
    /// arch tube's terminal meridian circle are ONE circle, each
    /// computed to closed form off its own body's stored carrier
    /// (`weld_circle`, which the scene also runs live). Checked here
    /// as well, for the reason the other boolean walls are: a scene
    /// claim must not cost a whole render pass to re-measure.
    ///
    /// The circle is then said a third way, against the reviewer's
    /// independent turtle algebra: it is centred on P2 with normal
    /// T2 and radius exactly the arch tube's. That is the whole
    /// content of #1059 — the lantern's axis is the stem's own
    /// tangent, so the cone cut at the tube's minor radius meets the
    /// meridian circle at that station exactly.
    #[test]
    fn the_flower_and_the_arch_share_one_circle() {
        let ps = pieces();
        let (_, circle, res, runner_up) =
            weld_circle(body(&ps, "lily_lantern"), &stem_tubes(Tol::witness()).arch);
        println!(
            "weld circle: centre {:?}, r {}, normal {:?}; meridian residuals \
             (off-spine, radius — definitional — normal) {res:?}; nearest \
             DISTINCT station circle (the neck cone's own other nappe) misses \
             by {runner_up:e}",
            circle.c, circle.r, circle.n
        );
        assert_eq!(circle.r, ARCH_R, "the weld circle is the tube's own");
        assert!(
            (circle.c.x - P2.0).abs() < 1e-12 && (circle.c.z - P2.1).abs() < 1e-12,
            "the weld circle is centred on the arch's last spine point"
        );
        assert!(
            circle.c.y.abs() < 1e-15,
            "the weld circle's centre is in the plant's own plane"
        );
        assert!(
            circle.n.cross(Vec3::new(T2.0, 0.0, T2.1)).norm() < 1e-14,
            "the weld circle's normal is the stem tangent there"
        );
    }

    /// **A live refusal, banked where it was met.** The neck a
    /// derivation would pick is the globe's own TANGENT cone at the
    /// truncation circle — half-angle `atan(top / r_top)`, a G1
    /// shoulder, apex at the truncation plane's pole in the sphere.
    /// The authoring algebra will not take it: a leg whose departure
    /// is spelled in COORDINATES and lands within ε of the incoming
    /// tangent is `PathError::JunctionTurnWithinTolerance`, and the refusal names
    /// its one recourse — say the tangency STRUCTURALLY, with the
    /// `.tangent()` verb, which makes it exact by construction rather
    /// than by arithmetic that happens to agree.
    ///
    /// So this is not a gap: it is the algebra declining to infer an
    /// intent it has a door for. The scene does not walk through that
    /// door because it does not want a G1 shoulder
    /// ([`FLOWER_NECK_HALF_ANGLE`]); the refusal is pinned here so
    /// that reasoning stays checkable and the margin stays visible.
    #[test]
    fn the_globes_tangent_cone_neck_is_refused_by_the_junction_gate() {
        let tol = Tol::witness();
        let (globe, top) = (FLOWER_GLOBE, FLOWER_TOP);
        let r_top = (globe.powi(2) - top.powi(2)).sqrt();
        // The tangent cone's own half-angle, and the drop that follows.
        let tangent_alpha = (top / r_top).atan();
        let drop = neck_drop(globe, top, ARCH_R, tangent_alpha);
        let out = p2::<f64>(0.0, 0.0);
        let refusal = start(out)
            .line_to(p2(ARCH_R, 0.0), tol)
            .expect("throat disk")
            .line_to(p2(r_top, drop), tol)
            .expect("the tangent neck's own leg authors fine")
            .arc_to(
                Center {
                    c: p2(0.0, drop + top),
                    winding: ArcSweep::Ccw,
                    p: p2((globe.powi(2) - 0.36_f64.powi(2)).sqrt(), drop + top + 0.36),
                },
                tol,
            )
            .expect_err("a tangent belly departure is refused");
        println!("the tangent-cone neck answers {refusal:?}");
        assert!(
            matches!(
                refusal,
                pncad::profile::PathError::JunctionTurnWithinTolerance { .. }
            ),
            "the tangent neck must refuse as JunctionTurnWithinTolerance: {refusal:?}"
        );
        // A vanishing turn on a real lever arm, as the refusal tells
        // them.
        let said = refusal.to_string();
        let told = |before: &str, after: &str| -> f64 {
            said.split_once(before)
                .and_then(|(_, tail)| tail.split_once(after))
                .and_then(|(number, _)| number.parse().ok())
                .unwrap_or_else(|| panic!("no number between {before:?} and {after:?}: {said}"))
        };
        let (sin_turn, arm) = (
            told("sin φ = ", " (cos φ"),
            told("over the shorter leg's arm of ", " m,"),
        );
        assert!(sin_turn.abs() < 1e-15 && arm > 0.1, "{said}");
    }

    /// The re-authored lantern's CENSUS and its exact mass, against
    /// the closed form of the solid of revolution it is.
    ///
    /// The census is what the re-authoring changed structurally: the
    /// meridian gained one segment (the neck cone) between the throat
    /// disk and the belly, and a FULL revolve emits every CURVED wall as
    /// one band with one seam meridian, so the neck arrives as one face
    /// with its seam and the rim vertex that goes with it. Its two
    /// planar caps it sweeps whole. The
    /// exact volume is the same closed form
    /// `the_analytic_pieces_tessellation_table_reproduces` measures the mesh
    /// against, taken here from the kernel's own `mass_properties`
    /// door rather than from a tessellation — so the two rows are
    /// independent readings of one number.
    #[test]
    fn the_lanterns_census_and_mass_are_the_re_authored_ones() {
        let ps = pieces();
        let lant = body(&ps, "lily_lantern");
        let census = (
            lant.shells().count(),
            lant.faces().count(),
            lant.edges().count(),
            lant.vertices().count(),
        );
        println!("lantern census (shells, faces, edges, vertices) = {census:?}");
        // Six faces (two discs, the neck and pucker cones, the sphere
        // zone, the mouth's torus band), each curved one band with its
        // one seam; every rim one closed circle on its seam vertex.
        assert_eq!(census, (1, 6, 9, 5), "the re-authored lantern's census");
        let props = pncad::topo::mass_properties(
            &demo_tour::booleans::at_rest(lant, Tol::witness()),
            Tol::witness(),
            demo_tour::printed(),
        )
        .expect("mass properties");
        // The literal, DELIBERATELY: this row and
        // `the_analytic_pieces_tessellation_table_reproduces` must not agree by
        // sharing an expression. That row builds the closed form from
        // the profile's own constants and compares a MESH against it;
        // this one compares the kernel's `mass_properties` door
        // against a transcribed number, so a change to the closed-form
        // expression cannot move both readings together.
        // 0.36455193285177373 for the sharp lantern, plus the
        // 1.14119807294e-5 the concave mouth roll adds at r = 0.25
        // (`mouth_roll_delta_v`, by Pappus).
        let exact = 0.36456334483250313;
        assert!(
            (props.enclosure.volume - exact).abs() < 1e-12,
            "lantern volume {} vs the closed form {exact}",
            props.enclosure.volume
        );
        assert_eq!(
            props.enclosure.volume_pad, 0.0,
            "every lantern face is closed-form"
        );
    }

    /// The volume the mouth's roll ADDS ([`roll_the_mouth`]): the
    /// meridian region between the globe's arc, the pucker's line and
    /// the rolling ball's arc, revolved. The crease is concave, so the
    /// ball rides OUTSIDE both supports: its centre is `globe + roll`
    /// from the globe centre and `roll` off the pucker's line on the
    /// side away from the material. By Green's theorem Pappus's
    /// `2π∬ρ dA` is `π∮ρ² dy` round that region's three sides, the
    /// snowman's waist band ([`demo_tour::snowman::arc_rho2_dy`]) with one
    /// arc a line. Coordinates are the sketch's `(ρ, t)` about the
    /// globe centre; volume does not care where along the axis that is.
    fn mouth_roll_delta_v(globe: f64, mouth: f64, lip_r: f64, lip_drop: f64, roll: f64) -> f64 {
        let m = ((globe * globe - mouth * mouth).sqrt(), mouth);
        let l = (lip_r, mouth + lip_drop);
        let len = (l.0 - m.0).hypot(l.1 - m.1);
        let u = ((l.0 - m.0) / len, (l.1 - m.1) / len);
        // The side away from the axis, the material's outside.
        let n = (u.1, -u.0);
        let a = (m.0 + n.0 * roll, m.1 + n.1 * roll);
        // The ball's centre is `a + s·u` at `globe + roll` from the
        // globe centre: the larger root of a quadratic in s.
        let b = 2.0 * (a.0 * u.0 + a.1 * u.1);
        let c = a.0 * a.0 + a.1 * a.1 - (globe + roll).powi(2);
        let s = (-b + (b * b - 4.0 * c).sqrt()) / 2.0;
        let centre = (a.0 + u.0 * s, a.1 + u.1 * s);
        let on_globe = (
            centre.0 * globe / (globe + roll),
            centre.1 * globe / (globe + roll),
        );
        let on_pucker = (centre.0 - n.0 * roll, centre.1 - n.1 * roll);
        let line =
            |p: (f64, f64), q: (f64, f64)| (q.1 - p.1) * (p.0 * p.0 + p.0 * q.0 + q.0 * q.0) / 3.0;
        (PI * (line(m, on_pucker)
            + demo_tour::snowman::arc_rho2_dy(centre, roll, on_pucker, on_globe)
            + demo_tour::snowman::arc_rho2_dy((0.0, 0.0), globe, on_globe, m)))
        .abs()
    }

    /// **What a chord budget buys on the analytic pieces**: each one's
    /// triangles at a stated deviation, and how far the lantern's and the
    /// short leaves' meshes then fall short of their closed-form volumes.
    /// A torus spends the budget per curvature, through
    /// `mesh::sizing::torus_grid_steps`.
    ///
    /// The LOFTED bodies are deliberately absent from this table. A
    /// loft's wall count and knot structure follow the section list
    /// and the station count rather than one profile, so pinning their
    /// triangle counts here would pin the demo's proportions, not a
    /// tessellation finding — and those proportions are chosen to look
    /// like a plant and will be re-chosen. What IS pinned about them
    /// is geometric: see the taper/roll and sepal-tangency tests.
    #[test]
    fn the_analytic_pieces_tessellation_table_reproduces() {
        use pncad::mesh::validate::{signed_volume, triangle_count};
        let ps = pieces();
        let table = [
            ("lily_stem", 5e-3, 816usize),
            ("lily_stem", 2e-3, 1_952),
            // The sphere zone and the pucker cone read the mouth's torus
            // band's division of the turn (`[mesh.sizing]`'s one
            // division), finer than their own.
            ("lily_lantern", 5e-3, 1_166),
            ("lily_lantern", 2e-3, 2_692),
            // One blade and its mirror image.
            ("lily_leaf_b", 5e-4, 732),
            ("lily_leaf_c", 5e-4, 732),
        ];
        // Measured first, compared once: a row-at-a-time assert stops
        // at the first move and hides the rest, and this table is read
        // as a whole.
        let got: Vec<(&str, f64, usize)> = table
            .iter()
            .map(|&(name, delta, _)| {
                let m = pncad::mesh::tessellate(
                    &demo_tour::booleans::at_rest(
                        body(&ps, name),
                        pncad::geom_core::Tol::witness(),
                    ),
                    delta,
                    Tol::witness(),
                )
                .expect("tessellate");
                (name, delta, triangle_count(&m))
            })
            .collect();
        println!("tessellation, measured: {got:?}");
        assert_eq!(got, table.to_vec(), "the tessellation table");
        // Lantern volume error at both deltas. The exact figure is the
        // authored solid of revolution in closed form — the zone
        // integral between the two truncations, plus the two conical
        // frusta (the NECK above it and the pucker below) — so it is
        // derived from the same numbers the profile is drawn from
        // rather than transcribed:
        //   π[r²(a+b) − (a³+b³)/3] + π·h(R² + Rρ + ρ²)/3 per frustum,
        // plus the material the mouth's roll adds
        // ([`mouth_roll_delta_v`]). It comes to 0.36456334483250313 m³.
        let (globe, top, mouth, lip_r, lip_drop): (f64, f64, f64, f64, f64) =
            (FLOWER_GLOBE, FLOWER_TOP, 0.36, 0.09, 0.16);
        let r_top = (globe.powi(2) - top.powi(2)).sqrt();
        let r_mouth = (globe.powi(2) - mouth.powi(2)).sqrt();
        let frustum = |h: f64, r0: f64, r1: f64| PI * h * r0.mul_add(r1, r0 * r0 + r1 * r1) / 3.0;
        let exact = PI * (globe.powi(2) * (top + mouth) - (top.powi(3) + mouth.powi(3)) / 3.0)
            + frustum(
                neck_drop(globe, top, ARCH_R, FLOWER_NECK_HALF_ANGLE),
                ARCH_R,
                r_top,
            )
            + frustum(lip_drop, r_mouth, lip_r)
            + mouth_roll_delta_v(globe, mouth, lip_r, lip_drop, FLOWER_MOUTH_ROLL);
        let rels: Vec<(f64, f64)> = [5e-3, 2e-3]
            .into_iter()
            .map(|delta| {
                let m = pncad::mesh::tessellate(
                    &demo_tour::booleans::at_rest(
                        body(&ps, "lily_lantern"),
                        pncad::geom_core::Tol::witness(),
                    ),
                    delta,
                    Tol::witness(),
                )
                .expect("tessellate");
                (delta, ((signed_volume(&m) - exact) / exact).abs())
            })
            .collect();
        println!("lantern volume error, measured: {rels:?}");
        // The chords' inscribed deficit, inside the `area·δ` a mesh
        // within δ allows.
        for ((delta, rel), (lo, hi)) in rels.into_iter().zip([(0.0118, 0.0128), (0.0046, 0.0051)]) {
            assert!(rel > lo && rel < hi, "lantern @ {delta:e}: rel {rel}");
        }
        // The short leaves at the deviation the scene draws them at, against
        // their Pappus volume.
        for name in ["lily_leaf_b", "lily_leaf_c"] {
            let piece = ps.iter().find(|p| p.name == name).expect("piece");
            let delta = piece.delta.expect("a short leaf has its own deviation");
            let m = pncad::mesh::tessellate(
                &demo_tour::booleans::at_rest(&piece.body, Tol::witness()),
                delta,
                Tol::witness(),
            )
            .expect("tessellate");
            let short = 1.0 - signed_volume(&m) / short_leaf_volume();
            println!("{name} @ {delta:e}: {short} short");
            assert_eq!(delta, 5e-4, "{name}: the table's own row");
            assert!(
                short > 0.010 && short < 0.020,
                "{name} @ {delta:e}: {short}"
            );
        }
    }

    /// **The swept pieces hold their Pappus volumes**: a section carried
    /// square to an arc sweeps its area times its centroid's path, whose
    /// closed forms are written here off the authored numbers.
    ///
    /// The stem is two round tubes centred on their arcs, `πr²` over each
    /// ring's turn. The leaves' is [`short_leaf_volume`].
    #[test]
    fn the_swept_pieces_hold_their_pappus_volumes() {
        let ps = pieces();
        let stem = PI
            * (STEM_R.powi(2) * 5.0 * deg::<f64>(22.0) + ARCH_R.powi(2) * 1.1 * deg::<f64>(170.0));
        let leaf = short_leaf_volume();
        for (name, pappus) in [
            ("lily_stem", stem),
            ("lily_leaf_b", leaf),
            ("lily_leaf_c", leaf),
        ] {
            let v = volume(body(&ps, name), Tol::witness());
            println!("{name}: V = {v}, Pappus {pappus}, off by {:e}", v - pappus);
            assert!(
                (v - pappus).abs() <= 1e-12 * pappus,
                "{name}: V = {v} against Pappus {pappus}"
            );
        }
        for name in ["lily_leaf_b", "lily_leaf_c"] {
            let walls = body(&ps, name)
                .faces()
                .filter(|(fk, _)| {
                    matches!(body(&ps, name).face_surface(*fk), Ok(Surface::Torus { .. }))
                })
                .count();
            assert_eq!(walls, 2, "{name}'s two walls are tori, not fits of them");
        }
    }

    /// The lofted blade's two claims — TAPER and ROLL — read off the
    /// STORED body, not off the construction code.
    ///
    /// Both are read through the body's two planar cap faces, which
    /// are the loft's end sections placed in the world. For each cap:
    /// its two vertices, the MARGINS, whose chord is the width and
    /// whose direction is the width axis `u`, and `v = n x u`.
    ///
    /// The section's ridge/keel ASYMMETRY is what makes the roll
    /// measurable at all: `v`'s sign is otherwise a coin flip, because
    /// a `u` read off two margins is only defined up to sign. The
    /// ridge is authored strictly deeper than the keel, so the side of
    /// the chord the deeper rim's apex lies on picks the orientation
    /// out uniquely, and the angle from the base frame to the tip frame
    /// is then a full signed turn rather than a turn mod pi.
    #[test]
    fn the_lofted_blade_tapers_and_rolls_in_the_stored_geometry() {
        let ps = pieces();
        let b = body(&ps, "lily_leaf_a");
        let caps = cap_frames(b);
        // The wide cap is the root's, where the sheath carries the
        // blade's base section into the stem unchanged, so it reads
        // the base lens; the TIP cap is the narrow one.
        let (base, tip) = if caps[0].width > caps[1].width {
            (&caps[0], &caps[1])
        } else {
            (&caps[1], &caps[0])
        };
        // TAPER. The authored base lens is 0.170 margin to margin and
        // the tip lens 0.060. A sweep could produce neither number from
        // the other — one profile goes down the path.
        assert!(
            (base.width - 0.170).abs() < 1e-9,
            "base cap width {}",
            base.width
        );
        assert!(
            (tip.width - 0.060).abs() < 1e-9,
            "tip cap width {}",
            tip.width
        );
        // ROLL, isolated. Comparing the blade's own two ends does NOT
        // measure the roll: the caps live in different planes (the
        // spine turns through `curl` between them), so any angle read
        // across them mixes the roll with the spine's own turn. That
        // vanishes if the comparison is made
        // against the SAME blade built with the twist set to zero:
        // identical spine, identical stations, identical sections, so
        // the two tip caps are coplanar and their frames differ by the
        // roll and nothing else.
        let untwisted = leaf_a::<f64>(
            Plan {
                twist: 0.0,
                ..leaf_a_plan()
            },
            Tol::witness(),
        );
        let flat = cap_frames(&untwisted);
        let flat_tip = if flat[0].width > flat[1].width {
            &flat[1]
        } else {
            &flat[0]
        };
        assert!(
            flat_tip.n.cross(tip.n).norm() < 1e-12,
            "the twin's tip cap must be coplanar with the blade's"
        );
        // The SIGN is part of the claim, not an accident: the
        // ridge/keel asymmetry above fixes each `v` uniquely, so this
        // is a full signed turn and a MIRROR-rolled blade (twist
        // -160) must not pass. Asserting `turn.abs()` would let one
        // through; the authored twist is +160, and that is what the
        // stored geometry has to say.
        let turn = signed_angle(flat_tip.v, tip.v, tip.n);
        let want: f64 = deg(160.0);
        assert!(
            (turn - want).abs() < 1e-9,
            "blade roll {turn} rad, wanted {want} (the authored twist, SIGN included)"
        );
    }

    /// The long leaf grows from the middle of the lower stem, read off
    /// both stored bodies: the chord midpoint of its root cap, the
    /// spine's first point, lies on the stem tube's core circle, and its
    /// two margins stand outside the tube, so the base clasps the stem
    /// with a margin showing either side. Wall 8 unions the two as they
    /// stand.
    #[test]
    fn the_long_leaf_grows_from_the_middle_of_the_stem() {
        let ps = pieces();
        let caps = cap_frames(body(&ps, "lily_leaf_a"));
        let root = if caps[0].width > caps[1].width {
            &caps[0]
        } else {
            &caps[1]
        };
        let (c, axis, ring, tube, _) = torus(&stem_tubes(Tol::witness()).lower.body);
        let off_core = |p: Point3<f64>| {
            let w = p - c;
            let h = w.dot(axis);
            ((w - axis * h).norm() - ring).hypot(h)
        };
        let mid = root.margins[0] + (root.margins[1] - root.margins[0]) * 0.5;
        assert!(
            off_core(mid) < 1e-9,
            "the leaf's root is {:e} off the stem's axis",
            off_core(mid)
        );
        for m in root.margins {
            assert!(
                off_core(m) > tube,
                "a root margin {} from the stem's axis is inside its {tube} tube",
                off_core(m)
            );
        }
    }

    /// The sepals' TANGENCY claim, checked against the globe the
    /// lantern actually stores: every margin and every cap rim apex of
    /// every sepal is at least `FLOWER_GLOBE` from the globe centre, so
    /// no sepal enters
    /// the flower. The doc comment on [`sepals`] argues this for the
    /// SPINE; this measures it on the built solid, section thickness
    /// and all.
    #[test]
    fn the_sepals_stand_outside_the_globe_they_are_tangent_to() {
        let ps = pieces();
        // The globe centre, re-derived from the lantern's own stored
        // sphere rather than from the plant's construction.
        let lant = body(&ps, "lily_lantern");
        let mut centre = None;
        for (fk, _) in lant.faces() {
            if let Ok(pncad::geom::Surface::Sphere { frame, radius, .. }) = lant.face_surface(fk) {
                let center = frame.origin();
                assert!((radius.get() - FLOWER_GLOBE).abs() < 1e-12);
                centre = Some(center);
            }
        }
        let g = centre.expect("the lantern stores its globe");
        let mut closest = f64::INFINITY;
        for name in ["lily_sepal_a", "lily_sepal_b", "lily_sepal_c"] {
            let s = body(&ps, name);
            // The margins, and the apex of each cap's two rims: the
            // keel's apex is the section's deepest point.
            let mut points: Vec<Point3<f64>> = s.vertex_points().map(|(_, p)| p).collect();
            for (fk, _) in s.faces() {
                if let Ok(&pncad::geom::Surface::Plane { frame, .. }) = s.face_surface(fk) {
                    let (origin, normal) = (frame.origin(), frame.axis());
                    let margins: Vec<Point3<f64>> = s
                        .vertex_points()
                        .map(|(_, p)| p)
                        .filter(|p| (*p - origin).dot(normal).abs() < 1e-9)
                        .collect();
                    let mid = margins[0] + (margins[1] - margins[0]) * 0.5;
                    points.extend(rim_apices(s, origin, normal, mid));
                }
            }
            for p in points {
                let d = p.distance(g);
                // 1e-12, not 0: the base keel apex is placed AT the
                // sphere by construction, and it gets there through a
                // rotation composed into the section placement, so it
                // lands within an ulp or two of R rather than on it.
                // Anything that actually entered the flower would be
                // inside by a section thickness, six orders of
                // magnitude past this.
                assert!(
                    d >= FLOWER_GLOBE - 1e-12,
                    "{name}: a rim point is {d} from the globe centre, inside R = {FLOWER_GLOBE}"
                );
                closest = closest.min(d);
            }
        }
        // Two-sided: the sepals must GRAZE, not merely miss. The base
        // section's keel is authored 0.008 and the stand-off is
        // R + keel, so the nearest rim point sits at R + 0 (the keel's
        // apex, on the sphere) — within the float noise of a rotation
        // composed through the placement.
        //
        // 1e-12, the SAME window as the inside bound above, so the
        // pair is a symmetric ±1e-12 collar on R and the claim "the
        // nearest sepal rim point is within 1e-12 of the globe" is the
        // literal assertion rather than a summary of it.
        println!(
            "sepal tangency: nearest rim point {:e} from R",
            closest - FLOWER_GLOBE
        );
        assert!(
            closest < FLOWER_GLOBE + 1e-12,
            "nearest sepal rim point {closest} — tangency claimed, {} of clearance found",
            closest - FLOWER_GLOBE
        );

        // And the OTHER flower. Tangency to the globe a sepal stands
        // on says nothing about the bud 1.44 m up the stem, and the
        // kernel will not say anything either: these are separate
        // bodies that this scene does not join, so one solid passing
        // through another is not a condition any operation here could
        // refuse. It is the SCENE's invariant, so the scene tests it.
        // A sepal at angle zero round the flower's axis would point almost
        // exactly at the bud, and at 1.05 m reach 0.027 m inside it. The
        // half turn at which `plant` places the first one is what keeps
        // all three clear, and this reds without it.
        for seg in ["lily_bud_a", "lily_bud_b", "lily_bud_c"] {
            let (bc, br, _) = sphere_of(body(&ps, seg));
            for name in ["lily_sepal_a", "lily_sepal_b", "lily_sepal_c"] {
                let sb = body(&ps, name);
                for (_, p) in sb.vertex_points() {
                    let d = p.distance(bc);
                    assert!(
                        d > br,
                        "{name}: a vertex is {d} inside {seg}'s globe R = {br}"
                    );
                }
            }
        }
    }

    /// The bud's TRIPOD, read off the three segments' stored spheres.
    ///
    /// Three claims, none re-derived from the construction code: each
    /// segment's axis makes the authored `tilt` with the bud's own;
    /// the three are spaced a third of a turn apart around it; and all
    /// three pass through the one attachment point, which is what
    /// makes the tips splay rather than the bellies. The attachment is
    /// derived from stored data alone — the sphere centre sits `top`
    /// along the segment's own axis from it.
    #[test]
    fn the_buds_three_axes_form_the_authored_tripod() {
        let ps = pieces();
        let bud_axis = Vec3::new(T3.0, 0.0, T3.1);
        let segs: Vec<(Point3<f64>, Vec3<f64>)> = ["lily_bud_a", "lily_bud_b", "lily_bud_c"]
            .into_iter()
            .map(|n| {
                let (center, _, axis) = sphere_of(body(&ps, n));
                // Stored axes may point either way along the line;
                // orient them all into the bud.
                let a = if axis.dot(bud_axis) < 0.0 {
                    -axis
                } else {
                    axis
                };
                (center, a)
            })
            .collect();
        for (i, (_, a)) in segs.iter().enumerate() {
            let c = a.dot(bud_axis);
            assert!(
                (c - deg::<f64>(5.0).cos()).abs() < 1e-12,
                "bud segment {i}: axis leans {} rad, wanted {}",
                c.acos(),
                deg::<f64>(5.0)
            );
        }
        // A third of a turn apart, measured across the bud axis.
        let across = |a: Vec3<f64>| a.reject_from(bud_axis).normalize();
        for (i, j) in [(0, 1), (1, 2), (2, 0)] {
            let c = across(segs[i].1).dot(across(segs[j].1));
            assert!(
                (c - deg::<f64>(120.0).cos()).abs() < 1e-12,
                "bud segments {i},{j}: {} rad apart round the axis",
                c.acos()
            );
        }
        // And all three axes pass through ONE attachment point.
        let neck = |(c, a): (Point3<f64>, Vec3<f64>)| c - a * BUD_TOP;
        let n0 = neck(segs[0]);
        for (i, seg) in segs.iter().enumerate().skip(1) {
            let d = (neck(*seg) - n0).norm();
            assert!(d < 1e-12, "bud segment {i}'s neck is {d} from segment 0's");
        }
        // CHIRALITY, which none of the above pins. Tilt, spacing and
        // the shared neck are all LEAN-INVARIANT: the achiral star
        // (`lean` 0, every segment leaning outward along its own
        // radius) satisfies all three exactly as the pinwheel does,
        // because three axes 120 degrees apart look the same however
        // far round they have been carried from the places they
        // belong to. The lean is the angle BETWEEN those two, so it
        // needs the segment's own place — which is stored, as the
        // centre of its wedge: a partial revolve leaves two cap
        // half-planes, and the span is centred on the place.
        //
        // The caps are the planar faces CONTAINING the segment's axis
        // (the mouth's annulus is planar too, but its normal lies
        // ALONG the axis). Each cap's half-plane direction is
        // `n x axis` up to sign, and the sign is settled by asking
        // which way the cap's own vertices lie.
        for (i, name) in ["lily_bud_a", "lily_bud_b", "lily_bud_c"]
            .into_iter()
            .enumerate()
        {
            let b = body(&ps, name);
            let a = segs[i].1;
            let mut halves: Vec<Vec3<f64>> = Vec::new();
            for (fk, _) in b.faces() {
                let Ok(&pncad::geom::Surface::Plane {
                    frame: carrier_frame,
                    ..
                }) = b.face_surface(fk)
                else {
                    continue;
                };
                let (origin, normal) = (carrier_frame.origin(), carrier_frame.axis());
                if normal.dot(a).abs() > 0.5 {
                    continue;
                }
                let h = normal.cross(a).normalize();
                let s: f64 = b
                    .vertex_points()
                    .map(|(_, p)| p)
                    .filter(|p| (*p - origin).dot(normal).abs() < 1e-9)
                    .map(|p| (p - n0).dot(h))
                    .sum();
                halves.push(if s < 0.0 { -h } else { h });
            }
            assert_eq!(halves.len(), 2, "bud segment {i}: two wedge caps");
            // The two half-planes ARE the authored span apart, which
            // is what makes their bisector the segment's own place.
            let sp = halves[0].dot(halves[1]).acos();
            assert!(
                (sp - deg::<f64>(156.0)).abs() < 1e-9,
                "bud segment {i}: wedge spans {sp} rad"
            );
            let place = (halves[0] + halves[1]).normalize();
            // Read both across the BUD's axis and take the signed
            // angle from the place to the lean. Sign and magnitude
            // are both the claim: 0 would be the star, and the
            // opposite sign the mirror-image pinwheel.
            let across = |v: Vec3<f64>| v.reject_from(bud_axis).normalize();
            let lean = signed_angle(across(place), across(a), bud_axis);
            // NEGATIVE ninety, for the authored quarter turn: `bud`
            // measures its angles from the in-plane radial toward ŷ,
            // which turns right-handed about MINUS the bud axis, so a
            // positive quarter turn there reads as a negative one about
            // the axis itself. The handedness is the point; the frame it is
            // spelled in is not.
            // What that lean HAS to be, from the authored numbers and
            // nothing else. Two sign reversals sit between the
            // authored quarter turn and this reading, and both are
            // real properties of the stored bud rather than
            // bookkeeping:
            //
            //   * the wedge sweeps AWAY from the place it starts half
            //     a span before (see `bud`), landing centred a full
            //     `span` short of it, so the lean read off the
            //     realized centre is `lean + span` = 246 degrees;
            //   * that angle is measured here about the BUD's axis,
            //     and the frame `bud` spells its angles in is
            //     left-handed about it, so 246 reads as -246, i.e.
            //     +114.
            //
            // The window is 0.05 degrees around it because the wedge
            // lives in the segment's OWN tilted plane and is being
            // read across the bud's: at 5 degrees of tilt that
            // distortion is 0.037 degrees (measured), and it is the
            // only slack here. The three rival arrangements are
            // nowhere near it — the achiral star reads -156, the
            // mirror-image pinwheel -66 — so this is the handedness,
            // pinned.
            let want = deg::<f64>(360.0) - deg::<f64>(90.0) - deg::<f64>(156.0);
            assert!(
                (lean - want).abs() < deg(0.05),
                "bud segment {i}: leans {} deg off its own place, wanted {} \
                 (-156 would be the achiral star, -66 the mirror)",
                lean.to_degrees(),
                want.to_degrees()
            );
        }
    }

    /// The lantern's PUCKER cone faces — every conical face whose
    /// carrier is not the NECK's.
    ///
    /// Wall 7's measurement is about the pucker alone (it is the wall
    /// the carving ball is near); the neck sits at the other end of the
    /// flower. The neck is named by the weld pin, so the two walls are
    /// told apart by carrier and not by a threshold.
    pub(super) fn pucker_cone_faces(ps: &[Piece<f64>]) -> Vec<pncad::topo::FaceKey> {
        let lant = body(ps, "lily_lantern");
        let (neck, _, _, _) = weld_circle(lant, &stem_tubes(Tol::witness()).arch);
        let Ok(&Surface::Cone {
            frame: carrier_frame,
            ..
        }) = lant.face_surface(neck)
        else {
            panic!("the neck the weld pin names is a cone")
        };
        let neck_apex = carrier_frame.origin();
        lant.faces()
            .filter(|(fk, _)| {
                matches!(
                    lant.face_surface(*fk),
                    Ok(&Surface::Cone { frame, .. }) if (frame.origin() - neck_apex).norm() > 1e-9
                )
            })
            .map(|(k, _)| k)
            .collect()
    }

    /// Everything a stored sphere holds: (centre, radius, axis,
    /// `u_ref`). Named so the agreement check below can compare the
    /// whole of one against the whole of another.
    type SphereCarrier = (Point3<f64>, f64, Vec3<f64>, Vec3<f64>);

    /// The body's single stored sphere: (centre, radius, axis).
    ///
    /// Single is CHECKED, not assumed. Every caller reads one sphere
    /// face and treats what it stores as the body's, so a second face
    /// carrying a different sphere would make that reading arbitrary —
    /// the same licence [`torus`] asserts, over the WHOLE carrier, `u_ref`
    /// included, because a partial comparison is one two different
    /// spheres can pass.
    fn sphere_of(b: &Body<f64>) -> (Point3<f64>, f64, Vec3<f64>) {
        let mut found: Option<SphereCarrier> = None;
        for (fk, _) in b.faces() {
            if let Ok(pncad::geom::Surface::Sphere { frame, radius }) = b.face_surface(fk) {
                let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                let s = (center, radius.get(), axis, u_ref);
                match found {
                    Some(p) => assert!(
                        (p.0 - s.0).norm() < 1e-15
                            && (p.1 - s.1).abs() < 1e-15
                            && (p.2 - s.2).norm() < 1e-15
                            && (p.3 - s.3).norm() < 1e-15,
                        "two sphere faces, two carriers: {p:?} vs {s:?}"
                    ),
                    None => found = Some(s),
                }
            }
        }
        let (center, radius, axis, _) = found.expect("body stores no sphere");
        (center, radius, axis)
    }

    /// One planar cap of a lofted blade, reduced to the numbers the
    /// taper/roll test reads. See that test for why each is taken.
    struct Cap {
        /// The cap plane's stored unit normal.
        n: Vec3<f64>,
        /// Distance between its two margins.
        width: f64,
        /// The in-plane axis perpendicular to the width, signed so it
        /// points from the chord toward the RIDGE (the deeper of the
        /// section's two rises).
        v: Vec3<f64>,
        /// The two margins.
        margins: [Point3<f64>; 2],
    }

    /// The apices of a lofted blade's section rims on the cap plane
    /// `(origin, normal)` whose chord midpoint is `mid`: each rim is a
    /// stored circle arc through both margins, under a half turn, so
    /// its apex lies on the chord's bisector one radius from its centre,
    /// on the side away from it.
    fn rim_apices(
        b: &Body<f64>,
        origin: Point3<f64>,
        normal: Vec3<f64>,
        mid: Point3<f64>,
    ) -> Vec<Point3<f64>> {
        b.edges()
            .filter_map(|(_, e)| {
                let geom = b.get_curve_geom(e.curve)?.certified()?;
                let pncad::geom::Curve3::Circle(conic_k) = *geom.carrier() else {
                    return None;
                };
                let center = conic_k.frame().origin();
                let radius = conic_k.radius();
                ((center - origin).dot(normal).abs() < 1e-9).then(|| {
                    let out = mid - center;
                    center + out * (radius / out.norm())
                })
            })
            .collect()
    }

    /// Both caps of a lofted blade, each reduced to a [`Cap`]: exactly
    /// two, checked here because every caller reads them positionally.
    fn cap_frames(b: &Body<f64>) -> Vec<Cap> {
        let mut out = Vec::new();
        for (fk, _) in b.faces() {
            let Ok(&pncad::geom::Surface::Plane {
                frame: carrier_frame,
                ..
            }) = b.face_surface(fk)
            else {
                continue;
            };
            let (origin, normal) = (carrier_frame.origin(), carrier_frame.axis());
            let on_plane = |p: Point3<f64>| (p - origin).dot(normal).abs() < 1e-9;
            let on: Vec<Point3<f64>> = b
                .vertex_points()
                .map(|(_, p)| p)
                .filter(|p| on_plane(*p))
                .collect();
            assert_eq!(on.len(), 2, "a lens section's vertices are its two margins");
            let width = (on[1] - on[0]).norm();
            let axis = (on[1] - on[0]) / width;
            let mid = on[0] + (on[1] - on[0]) * 0.5;
            // v completes the frame; its SIGN is fixed by asking which
            // side of the chord the deeper rim (the ridge) rises on.
            let mut v = normal.cross(axis);
            let rises: Vec<f64> = rim_apices(b, origin, normal, mid)
                .into_iter()
                .map(|p| (p - mid).dot(v))
                .collect();
            assert_eq!(rises.len(), 2, "a lens section has two rims: {rises:?}");
            let hi = rises.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let lo = rises.iter().copied().fold(f64::INFINITY, f64::min);
            if hi < -lo {
                v = -v;
            }
            out.push(Cap {
                n: normal,
                width,
                v,
                margins: [on[0], on[1]],
            });
        }
        assert_eq!(
            out.len(),
            2,
            "a lofted blade has exactly two planar cap faces"
        );
        out
    }

    /// The signed angle from `a` to `b` about `axis` (all unit, `a`
    /// and `b` perpendicular to `axis` up to float noise).
    fn signed_angle(a: Vec3<f64>, b: Vec3<f64>, axis: Vec3<f64>) -> f64 {
        let s = a.cross(b).dot(axis);
        let c = a.dot(b);
        s.atan2(c)
    }

    /// **The spine curl wall, re-measured against the per-slab
    /// stacking fold.** The wall is no longer at spine turn π and is
    /// no longer about how far the spine goes. The loft's stacking
    /// statement is a fold over adjacent section pairs, each decided
    /// against both its sections' normals, so a blade whose spine
    /// turns a full circle and more builds as long as each of its
    /// slabs advances — and at [`LOFT_STATIONS`] stations each slab
    /// carries 1/16 of the turn.
    ///
    /// What remains of the stacking is a SAMPLING wall, at per-slab turn
    /// π, i.e. total curl `(stations − 1)·π`. This probe pins it from
    /// both sides in the scene's own vocabulary by lofting the same
    /// blade at four stations, where the wall is at `3π ≈ 9.42` rad,
    /// and the refusal NAMES the slab that walls.
    ///
    /// At [`LOFT_STATIONS`] the blade builds to a full turn. Past one,
    /// at 9.0 and 13.0 rad, the spine (an arc of one radius) returns
    /// through its own body: the blade's material overlaps itself a
    /// turn on, so its sheets cross rather than touch. The loft's at-rest
    /// finish refuses that `SelfIntersecting`, both meetings on the
    /// blade's wall a turn of the spine apart along it. The finding names
    /// no crossing kind (`BoundaryMeetsItself` carries faces, stations and
    /// a witness), so the turn between the two meetings is what this
    /// pins. Before the at-rest gate the loft built these bodies, and
    /// nothing said they overlap.
    ///
    /// The wall is [`lofted_blade`]'s, the door the sepals are built
    /// through, so it is measured on the long leaf's blade alone: its
    /// base, direction, length and plan, without the sheath the scene's
    /// [`leaf_a`] lofts in front of it.
    #[test]
    fn the_spine_curl_wall_re_measured() {
        let (_, _, base, _) = leaf_a_spine(Tol::witness());
        let blade = |curl: f64, stations: usize| {
            try_lofted_blade::<f64>(
                base,
                LEAF_A_DIR,
                LEAF_A_UP,
                LEAF_A_LEN,
                -curl,
                leaf_a_plan(),
                stations,
                Tol::witness(),
            )
        };
        // Through π and on to a full turn: every one of these refused
        // `ReversedStacking` above 3.0 rad under the end-to-end
        // statement, on a summary none of their slabs disagreed with.
        for curl in [0.45, 1.0, 2.0, 2.5, 2.8, 3.0, 3.5, 4.7, 6.0] {
            let out = blade(curl, LOFT_STATIONS);
            assert!(
                out.is_ok(),
                "curl {curl} rad over {LOFT_STATIONS} stations refused ({:?}) — \
                 each slab turns {:.4} rad, nowhere near the per-slab wall at π; \
                 re-derive this probe and the lofted_blade prose",
                out.err(),
                curl / ((LOFT_STATIONS - 1) as f64),
            );
        }
        // Past a full turn the blade revisits itself, and the at-rest
        // finish refuses it there: both meetings on the wall, a whole
        // number of the spine's turns apart along it (`v` runs over the
        // stations, 0 to 1). On an exact sweep the two meetings would
        // sit exactly a turn apart; the loft interpolates between its
        // sections, so the stations it reports drift off that (13.0 rad
        // reads 0.0565 rad off). The slack allowed is a safe bound on
        // that drift, not a derivation of it: half the widest section
        // over the spine's radius `LEAF_A_LEN / curl`, the angle a
        // section spans about the coil's centre either side of the
        // spine.
        let plan = leaf_a_plan();
        let half = 0.5 * plan.base.width.max(plan.belly.width).max(plan.tip.width);
        for curl in [9.0, 13.0] {
            let slack = half / (LEAF_A_LEN / curl);
            match blade(curl, LOFT_STATIONS) {
                Err(pncad::sweep::LoftError::SelfIntersecting { meeting, .. }) => {
                    let [a, b] = &*meeting;
                    assert!(
                        matches!(a.face, pncad::sweep::LoftedFace::Wall { .. })
                            && matches!(b.face, pncad::sweep::LoftedFace::Wall { .. }),
                        "curl {curl}: both meetings are on the blade's wall: {meeting:?}"
                    );
                    let turn = (a.station.1 - b.station.1).abs() * curl;
                    assert!(
                        {
                            let turns = (turn / (2.0 * PI)).round();
                            turns >= 1.0 && (turn - turns * 2.0 * PI).abs() < slack
                        },
                        "curl {curl}: the meetings are a whole number of the spine's turns apart, \
                         {turn} rad, within {slack} rad: {meeting:?}"
                    );
                }
                other => panic!(
                    "curl {curl} rad over {LOFT_STATIONS} stations passes a full turn and \
                     refuses SelfIntersecting where the blade revisits itself, got {:?}",
                    other.map(|_| ())
                ),
            }
        }
        // The wall that remains is per-slab, and at THIS scene's
        // sampling it is out of reach: 13.0 rad over 17 stations is
        // 0.81 rad per slab, well inside it, and is refused above for
        // revisiting itself, not for its stacking. Coarsen the sampling and
        // it comes into range — 10.0 rad over FOUR stations is 3.33
        // rad per slab, past π, and the refusal names the slab.
        //
        // Measured while re-deriving this probe, and worth knowing
        // before anyone reads the four-station row as the whole story:
        // at four, five, six and eight stations the blade meets a
        // DIFFERENT wall first — `geom_brep::CertifyRead::NurbsSpanMeter` escalating inside
        // the Euler assembly (#222's meter) — from 3.0 rad upward, so
        // the build side of the per-slab wall is not reachable at the
        // same station count as its refusal side in this scene. Both
        // sides ARE executed together, on a bare arc spine, in
        // `crates/sweep/tests/bool6_per_slab_stacking.rs`.
        let out = blade(10.0, 4);
        assert!(
            matches!(
                out,
                Err(pncad::sweep::LoftError::ReversedStacking { slab: 0 })
            ),
            "10.0 rad over 4 stations is 3.33 rad per slab: expected the per-slab \
             wall, naming slab 0, got {out:?} — the stacking wall moved; re-derive \
             this probe, the lofted_blade prose, and KERNEL-VERBS together"
        );
    }
}

mod verbs_gate_r1_probes {
    //! Reviewer probes (PR #1001 r1): the wall-7 steering correction,
    //! measured with the reviewer's own arithmetic rather than the
    //! kernel's boxes.

    use core::f64::consts::PI;
    use demo_tour::booleans::finished;
    use demo_tour::lily::*;
    use demo_tour::scalar::Scalar;
    use pncad::geom_core::Point3;
    use pncad::geom_core::Tol;
    use pncad::topo::Surface;
    use pncad::topo::{Body, BooleanError};

    /// The wall-7 finding, re-derived with the reviewer's own
    /// arithmetic. A slab box of the pucker (max-generator radius along
    /// its whole axial range) overlaps the carving ball's box, but the
    /// pucker's EXACT frustum never comes within the ball's radius of
    /// it, while the sphere ZONE's carrier does meet the ball. So a
    /// (Cone, Sphere) pair named on boxes is pure box looseness; the
    /// geometry the model cares about is sphere-on-sphere.
    #[test]
    fn wall7_the_cone_pair_is_box_looseness_the_ball_meets_the_zone() {
        let tol = Tol::witness();
        let pieces = plant::<f64>(tol);
        let lant = &pieces
            .iter()
            .find(|p| p.name == "lily_lantern")
            .expect("lantern piece")
            .body;
        // The carving ball of wall 7.
        let (bc, br) = (
            demo_tour::lily::WALL7_BALL_CENTER,
            demo_tour::lily::WALL7_BALL_RADIUS,
        );
        let pucker = super::review_probes::pucker_cone_faces(&pieces);
        let mut min_frustum_gap = f64::INFINITY;
        let mut zone_hit = false;
        let mut zone = None;
        for (k, _) in lant.faces() {
            match lant.face_surface(k) {
                Ok(&Surface::Cone { frame, slope, .. }) if pucker.contains(&k) => {
                    let (apex, axis) = (frame.origin(), frame.axis());
                    let mut v_lo = f64::INFINITY;
                    let mut v_hi = f64::NEG_INFINITY;
                    for (lk, _, _) in lant.face(k).expect("a live face").loops() {
                        let Some(l) = lant.get_loop(lk) else { continue };
                        let pncad::topo::LoopBoundary::Cycle { first } = l.boundary else {
                            continue;
                        };
                        for he in lant.loop_cycle(first).expect("walkable lantern loop") {
                            let v = lant.get_half_edge(he).expect("half-edge").start;
                            let p = *lant
                                .get_vertex(v)
                                .and_then(|vd| lant.get_point(vd.point))
                                .expect("vertex point");
                            let h = (p - apex).dot(axis);
                            v_lo = v_lo.min(h);
                            v_hi = v_hi.max(h);
                        }
                    }
                    let w = bc - apex;
                    let h = w.dot(axis);
                    let rad = w.reject_from(axis).norm();
                    let seg = |h0: f64, r0: f64, h1: f64, r1: f64| -> f64 {
                        let (dx, dy) = (h1 - h0, r1 - r0);
                        let t = (((h - h0) * dx + (rad - r0) * dy) / (dx * dx + dy * dy))
                            .clamp(0.0, 1.0);
                        let (px, py) = (h0 + t * dx, r0 + t * dy);
                        ((h - px).powi(2) + (rad - py).powi(2)).sqrt()
                    };
                    let ta = slope.get();
                    let d = seg(v_lo, v_lo.abs() * ta, v_hi, v_hi.abs() * ta) - br;
                    min_frustum_gap = min_frustum_gap.min(d);
                }
                Ok(&Surface::Sphere { frame, radius, .. }) => {
                    let center = frame.origin();
                    let d = (center - bc).norm();
                    if d <= radius.get() + br && d + br >= radius.get() {
                        zone_hit = true;
                        zone = Some((center, radius));
                    }
                }
                _ => {}
            }
        }
        println!(
            "wall-7 probe: min frustum-to-ball surface gap = {min_frustum_gap:.4} \
             (positive = clear); sphere zone carrier meets ball = {zone_hit}"
        );
        assert!(
            min_frustum_gap > 0.0,
            "the pucker's exact frustum reaches the ball after all — the box-artifact \
             reading is wrong, re-derive"
        );
        assert!(
            zone_hit,
            "the carving ball no longer meets the sphere zone — the wall is not even \
             asking a sphere-on-sphere question any more"
        );

        // The cone arm boxes the FRUSTUM its axial window cuts rather
        // than a slab pinned at the window's widest radius. This row
        // prints that AABB against the ball's and the per-axis overlap,
        // and holds the box clear of the ball below.
        let (fa, fb) = frustum_aabb(lant, &pucker, (bc, br));
        let overlap = |lo_a: f64, hi_a: f64, lo_b: f64, hi_b: f64| hi_a.min(hi_b) - lo_a.max(lo_b);
        let per_axis = [
            overlap(fa.0.x, fa.1.x, fb.0.x, fb.1.x),
            overlap(fa.0.y, fa.1.y, fb.0.y, fb.1.y),
            overlap(fa.0.z, fa.1.z, fb.0.z, fb.1.z),
        ];
        let tightest = per_axis.iter().fold(f64::INFINITY, |m, v| m.min(*v));
        println!(
            "wall-7 probe: frustum AABB {fa:?} vs ball AABB {fb:?}; per-axis overlap \
             {per_axis:?} (tightest {tightest:.4}) — the exact loci clear by \
             {min_frustum_gap:.4}, so this overlap is AABB looseness on a tilted \
             frustum, not contact"
        );
        let ball_body = finished("the wall-7 ball", ball::<f64>(bc, br, tol), tol);
        let lant = &finished("lily_lantern", lant.clone(), tol);
        // **The measured outcome, and it is neither branch the review
        // anticipated.** With the axial window taken from the
        // boundary's own locus, the pucker's box clears the ball by
        // {tightest} on its tightest axis, so the pair-scoped gate
        // ADMITS — and what answers is not a germ class at all but
        // the operand-shape precondition. WHICH faces, corrected at
        // M9-5 and re-measured here: NOT the zone, one band — the
        // canonical maximal form of a curved wall — but the lantern's
        // two AXIS-TOUCHING PLANAR CAPS.
        //
        // With the caps swept whole, the crossing layer's circle × sphere
        // roots, the radical-plane join and its chords' arcs, taken from
        // the germs, for a section tilted against the zone's polar axis, the carve
        // builds under every op, and each answer meets the lens the
        // ball and the zone's sphere share, from the radii and the
        // centre distance alone. What stops the scene is drawing it.
        assert!(
            tightest < 0.0,
            "the pucker's box must clear the ball's for the gate to admit; it does \
             not, so this row's reading of the carve below is wrong"
        );
        let (zc, zr) = zone.expect("the zone's sphere");
        let d = (zc - bc).norm();
        let x = (d * d + zr.get() * zr.get() - br * br) / (2.0 * d);
        let cap = |r: f64, h: f64| PI * h * h * (3.0 * r - h) / 3.0;
        let lens = cap(zr.get(), zr.get() - x) + cap(br, br - (d - x));
        let (va, vb) = (volume(lant, tol), 4.0 / 3.0 * PI * br.powi(3));
        let built = |label: &str, r: Result<pncad::topo::BooleanResult<f64>, BooleanError>| {
            let r = r.unwrap_or_else(|e| panic!("{label}: the carve builds, got {e:?}"));
            let body = r.body().expect("a body").body.clone();
            assert_eq!(
                pncad::topo::validate_geometric(&body, tol),
                Ok(()),
                "{label}"
            );
            body
        };
        let carved = built("A ∖ B", pncad::topo::subtract(lant, &ball_body, tol));
        for (label, body, want) in [
            ("A ∖ B", carved.clone(), va - lens),
            (
                "A ∪ B",
                built("A ∪ B", pncad::topo::union(lant, &ball_body, tol)),
                va + vb - lens,
            ),
            (
                "A ∩ B",
                built("A ∩ B", pncad::topo::intersect(lant, &ball_body, tol)),
                lens,
            ),
            (
                "B ∖ A",
                built("B ∖ A", pncad::topo::subtract(&ball_body, lant, tol)),
                vb - lens,
            ),
        ] {
            let got = volume(&body, tol);
            println!("wall-7 probe: {label} volume {got}, lens oracle {want}");
            assert!(
                (got - want).abs() <= 1e-9 * want.max(1.0),
                "{label}: volume {got} against the lens oracle {want}"
            );
        }
        // One seam draws: its section crosses the zone's seam meridians,
        // and the chart lane's sphere arm meshes the faces it bounds.
        let draw = pncad::mesh::tessellate(&carved, 2e-3, tol)
            .unwrap_or_else(|e| panic!("the carve draws, got {e:?}"));
        pncad::mesh::validate::check_mesh(&draw)
            .unwrap_or_else(|e| panic!("the carve's mesh checks, got {e:?}"));
        let carved_area = pncad::topo::mass_properties(
            &demo_tour::booleans::at_rest(&carved, tol),
            tol,
            demo_tour::printed(),
        )
        .expect("the carve's area integrates")
        .enclosure
        .surface_area
        .f();
        pncad::mesh::validate::check_volume(&draw, va - lens, carved_area, 2e-3)
            .unwrap_or_else(|e| panic!("the carve's mesh encloses the carve, got {e:?}"));
        // All three draw: the seam a third of a turn round lies inside
        // the zone's one face, off its seam meridian, a ring of that
        // face, which the chart lane meshes as the face's outer loop
        // less the ring.
        let seamed = demo_tour::lily::seamed_lantern(lant.clone().into_body(), tol)
            .unwrap_or_else(|e| panic!("the three seams carve, got {e:?}"));
        assert!(
            seamed.faces().any(|(fk, face)| !face.rings.is_empty()
                && matches!(
                    seamed.face_surface(fk),
                    Ok(pncad::topo::Surface::Sphere { .. })
                )),
            "a seam's section is a ring of a sphere face"
        );
        let drawn = pncad::mesh::tessellate(&seamed, 2e-3, tol)
            .unwrap_or_else(|e| panic!("the seamed lantern draws, got {e:?}"));
        pncad::mesh::validate::check_mesh(&drawn)
            .unwrap_or_else(|e| panic!("the seamed lantern's mesh checks, got {e:?}"));
        let seamed_area = pncad::topo::mass_properties(
            &demo_tour::booleans::at_rest(&seamed, tol),
            tol,
            demo_tour::printed(),
        )
        .expect("the seamed lantern's area integrates")
        .enclosure;
        pncad::mesh::validate::check_volume(
            &drawn,
            seamed_area.volume.f(),
            seamed_area.surface_area.f(),
            2e-3,
        )
        .unwrap_or_else(|e| panic!("the seamed lantern's mesh encloses it, got {e:?}"));
    }

    /// **The rootstock, measured**: the corm/foot socket is the
    /// corm's one bore wall against the foot's three arcs, all
    /// cylindrical, no planar pair, and the union glues it — one shell,
    /// valid at tier 3, its volume the two parts' sum (the interiors
    /// are disjoint) and the closed form of a sphere slab plus the
    /// foot standing out of it.
    #[test]
    fn the_rootstock_is_one_shell_at_the_parts_sum() {
        let tol = Tol::witness();
        let pieces = plant::<f64>(tol);
        let by = |name: &str| {
            &pieces
                .iter()
                .find(|p| p.name == name)
                .expect("named lily piece")
                .body
        };
        let (corm, foot) = rootstock_parts::<f64>(tol);
        let (corm, foot) = (&corm, &foot);
        let rootstock = by("lily_rootstock");
        assert_eq!(rootstock.shells().count(), 1, "one rootstock shell");
        assert_eq!(
            pncad::topo::validate_geometric(rootstock, tol),
            Ok(()),
            "the rootstock is valid at tier 3"
        );
        let (got, parts) = (
            volume(rootstock, tol),
            volume(corm, tol) + volume(foot, tol),
        );
        assert!(
            (got - parts).abs() <= 1e-12 * parts,
            "the rootstock's volume is the parts' sum: {got} vs {parts}"
        );
        // The slab of the corm's sphere between its two cut planes,
        // π[R²h − h³/3] from −base to +shoulder about the centre, plus
        // the foot's cylinder where it stands out of that slab.
        let (r, sh, ba) = (CORM_GLOBE, CORM_SHOULDER, CORM_BASE);
        let slab = PI * (r * r * (sh + ba) - (sh.powi(3) + ba.powi(3)) / 3.0);
        let stands_out = PI * STEM_R * STEM_R * (-FOOT_BOTTOM_Z - (sh + ba));
        let closed = slab + stands_out;
        assert!(
            (got - closed).abs() <= 1e-12 * closed,
            "the rootstock's volume is the slab-plus-foot closed form: {got} vs {closed}"
        );
    }

    /// One axis-aligned box as (lo, hi).
    type Aabb = (Point3<f64>, Point3<f64>);

    /// The axis-aligned box of the named cone frusta of the lantern,
    /// and the carving ball's — the kernel's own two constructions,
    /// re-derived here so the residual looseness is measured by an
    /// outside consumer rather than read out of the module under
    /// test. `faces` is which cone the caller means; the lantern
    /// carries two walls' worth.
    fn frustum_aabb(
        lant: &Body<f64>,
        faces: &[pncad::topo::FaceKey],
        ball: (Point3<f64>, f64),
    ) -> (Aabb, Aabb) {
        let (bc, br) = ball;
        let mut lo = Point3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY);
        let mut hi = Point3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for (k, _) in lant.faces() {
            if !faces.contains(&k) {
                continue;
            }
            let Ok(&Surface::Cone { frame, slope, .. }) = lant.face_surface(k) else {
                continue;
            };
            let (apex, axis) = (frame.origin(), frame.axis());
            let (mut v_lo, mut v_hi) = (f64::INFINITY, f64::NEG_INFINITY);
            for (lk, _, _) in lant.face(k).expect("a live face").loops() {
                let Some(l) = lant.get_loop(lk) else { continue };
                let pncad::topo::LoopBoundary::Cycle { first } = l.boundary else {
                    continue;
                };
                for he in lant.loop_cycle(first).expect("walkable lantern loop") {
                    let v = lant.get_half_edge(he).expect("half-edge").start;
                    let p = *lant
                        .get_vertex(v)
                        .and_then(|vd| lant.get_point(vd.point))
                        .expect("vertex point");
                    let h = (p - apex).dot(axis);
                    v_lo = v_lo.min(h);
                    v_hi = v_hi.max(h);
                }
            }
            let ta = slope.get();
            let h0 = v_lo.max(0.0).min(v_hi);
            let comp = |ai: f64, oi: f64| {
                let k = ta * (1.0 - ai * ai).max(0.0).sqrt();
                let g = |t: f64| (oi + t * ai - t.abs() * k, oi + t * ai + t.abs() * k);
                [g(v_lo), g(v_hi), g(h0)]
                    .into_iter()
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |acc, (l, h)| {
                        (acc.0.min(l), acc.1.max(h))
                    })
            };
            let (x0, x1) = comp(axis.x, apex.x);
            let (y0, y1) = comp(axis.y, apex.y);
            let (z0, z1) = comp(axis.z, apex.z);
            lo = Point3::new(lo.x.min(x0), lo.y.min(y0), lo.z.min(z0));
            hi = Point3::new(hi.x.max(x1), hi.y.max(y1), hi.z.max(z1));
        }
        (
            (lo, hi),
            (
                Point3::new(bc.x - br, bc.y - br, bc.z - br),
                Point3::new(bc.x + br, bc.y + br, bc.z + br),
            ),
        )
    }
}

/// **A blade's cap holds against its walls at its lens tip.**
/// `lily_leaf_a`'s section is a lens of two circular arcs, so each cap
/// is a plane bounded by two circles meeting at the tip. A cap cell
/// holding the tip holds both arcs and no presentation reads that
/// corner; the wall's departure from the cap's plane certifies it, the
/// wall's side on the shared edge read off its own restricted iso net,
/// which lies in the cap's plane. The tour builds at `f64` only; the
/// `Interval` twin of this locus is
/// `self_intersection_proves_injectivity`'s lens-loft row.
mod cap_corner_departure {
    use crate::common::cap_corner::{assert_holds, cap_wall_pairs};
    use demo_tour::lily::{leaf_a, leaf_a_plan};
    use pncad::geom_core::Tol;
    use pncad::topo::Body;

    #[test]
    fn each_cap_of_a_lens_blade_holds_against_its_walls_at_its_tip() {
        let tol = Tol::witness();
        let float: Body<f64> = leaf_a(leaf_a_plan(), tol);
        let pairs = cap_wall_pairs(&float);
        assert_eq!(pairs.len(), 4, "two caps against two walls: {pairs:?}");
        let receipts: Vec<(usize, u32)> = pairs
            .iter()
            .map(|&pair| assert_holds("lily_leaf_a", &float, pair))
            .collect();
        assert_eq!(
            receipts,
            [(0, 0), (0, 0), (0, 0), (0, 0)],
            "each pair's (splits, deepest cell): the root cell certifies, as on the lens loft"
        );
    }
}
