//! **A profile of several regions sweeps to one body holding a solid per
//! region**, under each sweep: letters side by side, an island standing
//! in a hole, and, under a revolve, regions on the axis and in each
//! other's axis gaps. A skin, which builds one region, refuses such a
//! profile typed.
//!
//! Every volume is against a closed form (boxes, and Pappus' theorem for
//! the turns).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::{common, revolve_common};

use common::to_offset;
use core::f64::consts::{FRAC_PI_2, PI};
use core::ops::Deref;
use geom_core::{Decide, Interval, Point2, Real, Tol, Vec2};
use profile::{ProfileLoop, RawLoop, SketchPlane, ValidatedProfile};
use revolve_common::{assert_all_tiers, axis_y, measured_volume, validated};
use sweep::{
    Cavity, CavityOrigin, PathLeg, Revolution, RevolveAxis, RevolveError, Revolved, RevolvedKind,
    extrude, path_sweep, revolve,
};
use topo::{Body, ShellKey, SolidKey};

fn rect(x: f64, y: f64, w: f64, h: f64) -> ProfileLoop<f64> {
    ProfileLoop::polygon([
        Point2::new(x, y),
        Point2::new(x + w, y),
        Point2::new(x + w, y + h),
        Point2::new(x, y + h),
    ])
}

/// A frame with an island in its hole, and a block beside it, all at
/// `x ≥ at`: three regions, of areas 36 − 16, 4 and 6.
fn island_and_block(at: f64) -> Vec<ProfileLoop<f64>> {
    vec![
        rect(at, 0.0, 6.0, 6.0),
        rect(at + 1.0, 1.0, 4.0, 4.0),
        rect(at + 2.0, 2.0, 2.0, 2.0),
        rect(at + 8.0, 0.0, 2.0, 3.0),
    ]
}

/// [`island_and_block`] at `T`.
fn island_and_block_at<T: Decide + geom::StoresFoot>(at: f64) -> ValidatedProfile<T> {
    let loops = [
        (at, 0.0, 6.0, 6.0),
        (at + 1.0, 1.0, 4.0, 4.0),
        (at + 2.0, 2.0, 2.0, 2.0),
        (at + 8.0, 0.0, 2.0, 3.0),
    ]
    .map(|(x, y, w, h)| {
        ProfileLoop::polygon(
            [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
                .map(|(x, y)| Point2::new(T::from_f64(x), T::from_f64(y))),
        )
    });
    profile::Profile::new(SketchPlane::xy(), loops.to_vec())
        .validate(Tol::witness())
        .unwrap()
}

fn close(what: &str, got: f64, want: f64) {
    assert!(
        ((got - want) / want).abs() < 1e-12,
        "{what}: got {got}, want {want}"
    );
}

/// The body holds exactly these solids, in this order, each owning
/// exactly the shells said.
fn assert_solids(what: &str, body: &Body<f64>, solids: &[(SolidKey, Vec<ShellKey>)]) {
    let held: Vec<SolidKey> = body.solids().map(|(k, _)| k).collect();
    let named: Vec<SolidKey> = solids.iter().map(|&(k, _)| k).collect();
    assert_eq!(held, named, "{what}: one solid per region, in region order");
    for (solid, shells) in solids {
        assert_eq!(&body.get_solid(*solid).unwrap().shells, shells, "{what}");
    }
}

/// The solid `face` bounds.
fn solid_of(body: &Body<f64>, face: topo::FaceKey) -> SolidKey {
    let shell = body.get_face(face).unwrap().shell;
    body.get_shell(shell).unwrap().solid
}

/// **An extrusion builds each region**, either way along the normal: its
/// own solid, caps and walls, in one body.
#[test]
fn an_extrusion_builds_each_region_as_a_solid() {
    let vp = validated(island_and_block(0.0));
    for d in [2.0, -2.0] {
        let t = extrude(&vp, to_offset(d), Tol::witness()).unwrap();
        assert_all_tiers(&t.body);
        close(
            "extruded volume",
            measured_volume(&t.body),
            2.0 * (20.0 + 4.0 + 6.0),
        );
        assert_solids(
            "extruded",
            &t.body,
            &t.regions
                .iter()
                .map(|r| (r.solid, vec![r.shell]))
                .collect::<Vec<_>>(),
        );
        assert_eq!(
            t.regions
                .iter()
                .map(|r| r.loops.clone())
                .collect::<Vec<_>>(),
            vp.region_loops()
        );
        for region in &t.regions {
            for cap in [region.top, region.bottom] {
                assert_eq!(solid_of(&t.body, cap), region.solid);
                assert_eq!(
                    t.body.get_face(cap).unwrap().rings.len(),
                    region.loops.holes.len(),
                    "a cap has its own region's holes and no other's"
                );
            }
            for li in region.loops.loops() {
                for wall in &t.walls[li] {
                    assert_eq!(solid_of(&t.body, wall.face), region.solid);
                }
            }
        }
    }
}

/// **What a region sweeps is what it sweeps alone**: the body of three
/// regions holds the entities of the three bodies the regions make one
/// at a time.
#[test]
fn each_region_sweeps_as_it_does_alone() {
    let vp = validated(island_and_block(0.0));
    let whole = extrude(&vp, to_offset(1.0), Tol::witness()).unwrap();
    let alone = [
        vec![rect(0.0, 0.0, 6.0, 6.0), rect(1.0, 1.0, 4.0, 4.0)],
        vec![rect(2.0, 2.0, 2.0, 2.0)],
        vec![rect(8.0, 0.0, 2.0, 3.0)],
    ];
    let mut points = Vec::new();
    for loops in alone {
        let t = extrude(&validated(loops), to_offset(1.0), Tol::witness()).unwrap();
        points.extend(t.body.vertex_points().map(|(_, p)| p.to_array()));
    }
    let mut got: Vec<[f64; 3]> = whole
        .body
        .vertex_points()
        .map(|(_, p)| p.to_array())
        .collect();
    let by_bits = |p: &[f64; 3]| p.map(f64::to_bits);
    got.sort_by_key(by_bits);
    points.sort_by_key(by_bits);
    assert_eq!(got, points, "bit for bit");
}

/// **A slid extrusion leans every region alike**: each keeps the volume
/// of its height, and the whole far end stands moved by the slide.
#[test]
fn a_slid_extrusion_leans_every_region() {
    let vp = validated(island_and_block(0.0));
    let slid = sweep::Extrusion::Distance {
        depth: 2.0,
        side: sweep::ExtrudeSide::Along,
        slide: Some(Vec2::new(0.5, -0.25)),
    };
    let t = extrude(&vp, slid, Tol::witness()).unwrap();
    assert_all_tiers(&t.body);
    let volume = 2.0 * (20.0 + 4.0 + 6.0);
    close("slid volume", measured_volume(&t.body), volume);
    assert_eq!(t.regions.len(), 3);
    let end = |height: f64, by: (f64, f64)| {
        let mut at: Vec<[f64; 2]> = t
            .body
            .vertex_points()
            .filter(|(_, p)| (p.z - height).abs() < 1e-9)
            .map(|(_, p)| [p.x - by.0, p.y - by.1])
            .collect();
        at.sort_by(|a, b| a.partial_cmp(b).unwrap());
        at
    };
    // Whole corners and a slide of quarters: every sum is exact.
    let near = end(0.0, (0.0, 0.0));
    assert_eq!(near.len(), 16);
    assert_eq!(near, end(2.0, (0.5, -0.25)));
}

/// **A path sweep builds each region** along the whole path.
#[test]
fn a_path_sweep_builds_each_region_as_a_solid() {
    let vp = validated(island_and_block(0.0));
    let legs = [
        PathLeg::Line { length: 2.0 },
        PathLeg::Turn {
            axis: RevolveAxis {
                origin: Point2::new(20.0, 0.0),
                dir: Vec2::new(0.0, 1.0),
            },
            angle: FRAC_PI_2,
        },
        PathLeg::Line { length: 1.0 },
    ];
    let t = path_sweep(&vp, &legs, Tol::witness()).unwrap_or_else(|e| panic!("{e}"));
    assert_all_tiers(&t.body);
    // The centroids stand at x = 3, 3 and 9, so 17, 17 and 11 from the
    // axis.
    let turned = FRAC_PI_2 * (17.0 * 24.0 + 11.0 * 6.0);
    close(
        "path-swept volume",
        measured_volume(&t.body),
        3.0 * 30.0 + turned,
    );
    assert_solids(
        "path-swept",
        &t.body,
        &t.regions
            .iter()
            .map(|r| (r.solid, vec![r.shell]))
            .collect::<Vec<_>>(),
    );
    for region in &t.regions {
        for cap in [region.start_cap, region.end_cap] {
            assert_eq!(solid_of(&t.body, cap), region.solid);
        }
    }
}

/// **A revolve builds each region**, on a part turn, a half turn and a
/// full one; the island's solid stands in the cavity its hole sweeps on
/// the full turn, and in the tunnel on the others.
#[test]
fn a_revolve_builds_each_region_as_a_solid() {
    let vp = validated(island_and_block(1.0));
    // Centroid radii 4, 4 and 10.
    let per_radian = 4.0 * 24.0 + 10.0 * 6.0;
    for theta in [FRAC_PI_2, PI, -1.0] {
        let t = revolve(&vp, axis_y(), Revolution::Partial(theta), Tol::witness()).unwrap();
        assert_all_tiers(&t.body);
        close(
            "wedge volume",
            measured_volume(&t.body),
            theta.abs() * per_radian,
        );
        assert_solids(
            "wedge",
            &t.body,
            &t.regions
                .iter()
                .map(|r| (r.solid, vec![r.shell]))
                .collect::<Vec<_>>(),
        );
        let RevolvedKind::Partial { caps, .. } = &t.kind else {
            panic!("partial")
        };
        assert_eq!(caps.len(), 3);
        for (cap, region) in caps.iter().zip(&t.regions) {
            assert_ne!(cap.start, cap.end, "off the axis no edge joins the caps");
            for f in [cap.start, cap.end] {
                assert_eq!(solid_of(&t.body, f), region.solid);
            }
        }
    }
    let t = revolve(&vp, axis_y(), Revolution::Full, Tol::witness()).unwrap();
    assert_all_tiers(&t.body);
    close(
        "full volume",
        measured_volume(&t.body),
        2.0 * PI * per_radian,
    );
    let [
        Cavity {
            origin: CavityOrigin::Hole { loop_index: 1 },
            shell: cavity,
        },
    ] = t.cavities[..]
    else {
        panic!("the frame's hole is the one cavity: {:?}", t.cavities)
    };
    let own = |i: usize, more: &[ShellKey]| {
        let r = &t.regions[i];
        (r.solid, [&[r.shell], more].concat())
    };
    assert_solids(
        "full",
        &t.body,
        &[own(0, &[cavity]), own(1, &[]), own(2, &[])],
    );
    assert_regions_own_their_walls(&t);
}

/// Every wall, rim, pole and meridian `t` names is live and in its own
/// region's solid.
fn assert_regions_own_their_walls(t: &Revolved<f64>) {
    let RevolvedKind::Full { meridians, .. } = &t.kind else {
        panic!("a full turn")
    };
    for region in &t.regions {
        for li in region.loops.loops() {
            for band in &t.bands[li] {
                assert_eq!(solid_of(&t.body, band.face), region.solid, "loop {li}");
            }
            for edge in t.rims[li].iter().chain(&meridians[li]).flatten() {
                for f in topo::edge_faces(&t.body, *edge) {
                    assert_eq!(solid_of(&t.body, f), region.solid, "loop {li}");
                }
            }
            for v in t.poles[li].iter().flatten() {
                assert!(t.body.get_vertex(*v).is_some(), "loop {li}");
            }
        }
    }
}

/// A `C` open to the axis, its two arms on it, and a block standing on
/// the axis in the gap between them.
fn c_and_block() -> Vec<ProfileLoop<f64>> {
    vec![
        ProfileLoop::polygon(
            [
                (0.0, 0.0),
                (4.0, 0.0),
                (4.0, 6.0),
                (0.0, 6.0),
                (0.0, 5.0),
                (3.0, 5.0),
                (3.0, 1.0),
                (0.0, 1.0),
            ]
            .map(|(x, y)| Point2::new(x, y)),
        ),
        rect(0.0, 2.0, 1.0, 2.0),
    ]
}

/// **Regions that meet the axis**: the `C`'s gap sweeps a cavity, and
/// the block standing in the gap is a solid of its own inside it. On a
/// half turn each region's caps are one face, and no region's caps join
/// another's.
#[test]
fn regions_on_the_axis_revolve_beside_each_other() {
    let vp = validated(c_and_block());
    // π r² h: the cylinder less its pocket, and the block.
    let volume = PI * (16.0 * 6.0 - 9.0 * 4.0 + 2.0);
    let t = revolve(&vp, axis_y(), Revolution::Full, Tol::witness()).unwrap();
    assert_all_tiers(&t.body);
    close("full", measured_volume(&t.body), volume);
    let [
        Cavity {
            origin:
                CavityOrigin::Pocket {
                    loop_index: 0,
                    gap: 0,
                },
            shell,
        },
    ] = t.cavities[..]
    else {
        panic!("the C's gap is the one cavity: {:?}", t.cavities)
    };
    assert_solids(
        "full",
        &t.body,
        &[
            (t.regions[0].solid, vec![t.regions[0].shell, shell]),
            (t.regions[1].solid, vec![t.regions[1].shell]),
        ],
    );
    let RevolvedKind::Full { wire, .. } = &t.kind else {
        panic!("full")
    };
    assert_eq!(wire[..], [true, true]);
    assert_regions_own_their_walls(&t);

    for theta in [PI, -PI] {
        let t = revolve(&vp, axis_y(), Revolution::Partial(theta), Tol::witness()).unwrap();
        assert_all_tiers(&t.body);
        close("half", measured_volume(&t.body), volume / 2.0);
        let RevolvedKind::Partial {
            caps,
            closing_merge,
            ..
        } = &t.kind
        else {
            panic!("partial")
        };
        assert_eq!(caps[0].start, caps[0].end);
        assert_eq!(caps[1].start, caps[1].end);
        assert_ne!(caps[0].start, caps[1].start);
        let rows = &closing_merge.as_ref().expect("the caps merge").caps;
        let named: Vec<_> = rows.iter().map(|r| r.cells[0]).collect();
        assert_eq!(
            named,
            caps.iter()
                .map(|c| topo::Cell::Face(c.start))
                .collect::<Vec<_>>()
        );
    }
}

/// **A block on the axis, and a block with a hole off it**: a wire region
/// and a lamina region in one full turn, the first built into the body
/// and the other grafted beside it, whichever comes first.
#[test]
fn a_wire_region_and_a_lamina_region_revolve_in_either_order() {
    for flip in [false, true] {
        let mut loops = vec![
            rect(0.0, 0.0, 2.0, 2.0),
            rect(5.0, 0.0, 2.0, 2.0),
            rect(5.5, 0.5, 1.0, 1.0),
        ];
        if flip {
            loops.rotate_left(1);
        }
        let t = revolve(
            &validated(loops),
            axis_y(),
            Revolution::Full,
            Tol::witness(),
        )
        .unwrap();
        assert_all_tiers(&t.body);
        close(
            "both",
            measured_volume(&t.body),
            PI * 8.0 + 2.0 * PI * 6.0 * 3.0,
        );
        assert_eq!(t.regions.len(), 2);
        assert_regions_own_their_walls(&t);
    }
}

/// **Regions on either side of the axis refuse**, each region whole on
/// its own side: about one axis their sweeps would run through each
/// other. The refusal names a vertex on the lesser side.
#[test]
fn regions_on_either_side_of_the_axis_refuse() {
    let vp = validated(vec![rect(1.0, 0.0, 4.0, 1.0), rect(-3.0, 0.0, 2.0, 1.0)]);
    for by in [Revolution::Full, Revolution::Partial(1.0)] {
        match revolve(&vp, axis_y(), by, Tol::witness()) {
            Err(RevolveError::VertexCrossesAxis { loop_index: 1, .. }) => {}
            other => panic!("either side of the axis: {other:?}"),
        }
    }
}

/// **At `Interval`** each sweep builds the same solids.
#[test]
fn the_sweeps_build_several_regions_at_interval() {
    fn counts<T: Real + topo::AtRestPolicy>(
        what: &str,
        body: &T::Finished,
        solids: usize,
        faces: usize,
    ) where
        T::Finished: Deref<Target = Body<T>>,
    {
        assert_eq!(
            (body.solids().count(), body.faces().count()),
            (solids, faces),
            "{what}"
        );
    }
    let tol = Tol::witness();
    let vp = island_and_block_at::<Interval>(1.0);
    let lit = Interval::from_f64;
    // Four walls per loop and two caps per region.
    let t = extrude(
        &vp,
        sweep::Extrusion::Distance {
            depth: lit(2.0),
            side: sweep::ExtrudeSide::Along,
            slide: None,
        },
        tol,
    )
    .unwrap();
    counts::<Interval>("extruded", &t.body, 3, 22);
    let axis = || RevolveAxis {
        origin: Point2::new(lit(0.0), lit(0.0)),
        dir: Vec2::new(lit(0.0), lit(1.0)),
    };
    let t = revolve(&vp, axis(), Revolution::Partial(lit(1.0)), tol).unwrap();
    counts::<Interval>("wedge", &t.body, 3, 22);
    let t = revolve(&vp, axis(), Revolution::Full, tol).unwrap();
    counts::<Interval>("full", &t.body, 3, 16);
    let t = path_sweep(&vp, &[PathLeg::Line { length: lit(2.0) }], tol).unwrap();
    counts::<Interval>("path-swept", &t.body, 3, 22);
}

/// **A skin refuses several regions**, at a loft's section and at the
/// station sweep's one profile, saying how many; an island counts, since
/// it is a region.
#[test]
fn a_skin_refuses_a_profile_of_several_regions() {
    use sweep::{LoftError, ProfileRefusal, SkinError, loft_body};
    let two = vec![rect(0.0, 0.0, 1.0, 1.0), rect(2.0, 0.0, 1.0, 1.0)];
    let one = vec![rect(0.0, 0.0, 1.0, 1.0)];
    let island = island_and_block(0.0)[..3].to_vec();
    let places = common::stacked(&[0.0, 1.0], 1.0);
    for (sections, at) in [
        ([two.clone(), two.clone()], 0),
        ([one, two.clone()], 1),
        ([island.clone(), island], 0),
    ] {
        match loft_body(
            &sections,
            &places,
            &sweep::LoftMatch::InOrder,
            1,
            Tol::witness(),
        ) {
            Err(LoftError::Skin(SkinError::Section {
                section,
                source: ProfileRefusal::SeveralRegions { regions: 2 },
            })) if section == at => {}
            other => panic!("a section of two regions: {other:?}"),
        }
    }
    let path = geom::NurbsCurve3::new(
        geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        [0.0, 1.0]
            .map(|z| geom_core::Point3::new(0.0, 0.0, z))
            .to_vec(),
        vec![1.0; 2],
    )
    .unwrap();
    match sweep::sweep_body(&two, SketchPlane::xy(), &path, 3, 1, Tol::witness()) {
        Err(LoftError::Skin(SkinError::Profile(ProfileRefusal::SeveralRegions { regions: 2 }))) => {
        }
        other => panic!("a swept profile of two regions: {other:?}"),
    }
}

/// A plain block written before a frame: the one hole is the later
/// region's. Areas 4 and 36 − 16, centroids at x = 2 and 8.
fn block_then_frame() -> Vec<ProfileLoop<f64>> {
    vec![
        rect(1.0, 0.0, 2.0, 2.0),
        rect(5.0, 0.0, 6.0, 6.0),
        rect(6.0, 1.0, 4.0, 4.0),
    ]
}

/// **A hole in a later region is that region's** under every sweep.
#[test]
fn a_hole_in_a_later_region_is_that_regions() {
    let vp = validated(block_then_frame());
    let (area, per_radian) = (4.0 + 20.0, 2.0 * 4.0 + 8.0 * 20.0);
    let rings = |body: &Body<f64>, f| body.get_face(f).unwrap().rings.len();

    let t = extrude(&vp, to_offset(2.0), Tol::witness()).unwrap();
    assert_all_tiers(&t.body);
    close("extruded", measured_volume(&t.body), 2.0 * area);
    for (r, holes) in t.regions.iter().zip([0, 1]) {
        assert_eq!([r.top, r.bottom].map(|f| rings(&t.body, f)), [holes; 2]);
    }

    let t = path_sweep(&vp, &[PathLeg::Line { length: 2.0 }], Tol::witness()).unwrap();
    assert_all_tiers(&t.body);
    close("path-swept", measured_volume(&t.body), 2.0 * area);
    for (r, holes) in t.regions.iter().zip([0, 1]) {
        let caps = [r.start_cap, r.end_cap];
        assert_eq!(caps.map(|f| rings(&t.body, f)), [holes; 2]);
    }

    let t = revolve(&vp, axis_y(), Revolution::Partial(1.0), Tol::witness()).unwrap();
    assert_all_tiers(&t.body);
    close("wedge", measured_volume(&t.body), per_radian);
    let RevolvedKind::Partial { caps, .. } = &t.kind else {
        panic!("partial")
    };
    for (cap, holes) in caps.iter().zip([0, 1]) {
        assert_eq!([cap.start, cap.end].map(|f| rings(&t.body, f)), [holes; 2]);
    }

    let t = revolve(&vp, axis_y(), Revolution::Full, Tol::witness()).unwrap();
    assert_all_tiers(&t.body);
    close("full", measured_volume(&t.body), 2.0 * PI * per_radian);
    let [
        Cavity {
            origin: CavityOrigin::Hole { loop_index: 2 },
            shell,
        },
    ] = t.cavities[..]
    else {
        panic!("the frame's hole is the one cavity: {:?}", t.cavities)
    };
    assert_solids(
        "full",
        &t.body,
        &[
            (t.regions[0].solid, vec![t.regions[0].shell]),
            (t.regions[1].solid, vec![t.regions[1].shell, shell]),
        ],
    );
}

/// **A gap in a later region sweeps that region's pocket.**
#[test]
fn a_pocket_in_a_later_region_names_its_loop() {
    let mut loops = c_and_block();
    loops.swap(0, 1);
    let t = revolve(
        &validated(loops),
        axis_y(),
        Revolution::Full,
        Tol::witness(),
    )
    .unwrap();
    assert_all_tiers(&t.body);
    let [Cavity { origin, shell }] = t.cavities[..] else {
        panic!("the C's gap is the one cavity: {:?}", t.cavities)
    };
    assert_eq!(
        origin,
        CavityOrigin::Pocket {
            loop_index: 1,
            gap: 0
        }
    );
    assert_eq!(
        t.body.get_shell(shell).unwrap().solid,
        t.regions[1].solid,
        "the pocket is the C's"
    );
}

/// **Each region's cap frames stand at its own section**: the block's
/// centre and the frame's, turned with their caps.
#[test]
fn each_regions_cap_frames_stand_at_its_own_centre() {
    let theta = 1.0_f64;
    let vp = validated(block_then_frame());
    let t = revolve(&vp, axis_y(), Revolution::Partial(theta), Tol::witness()).unwrap();
    let frames = sweep::revolved_caps(&t).unwrap();
    assert_eq!(frames.len(), 2);
    for (frame, (x, y)) in frames.iter().zip([(2.0, 1.0), (8.0, 3.0)]) {
        for (at, turned) in [(frame.start.origin, 0.0), (frame.end.origin, theta)] {
            let want = [x * turned.cos(), y, -x * turned.sin()];
            let off = [at.x - want[0], at.y - want[1], at.z - want[2]];
            assert!(
                off.iter().all(|d| d.abs() < 1e-12),
                "{at:?} is not {want:?}"
            );
        }
    }
}

/// **Each of a region's cavities is the hole that swept it**: two holes
/// of different sizes, each shell at its own hole's corners.
#[test]
fn each_cavity_is_filed_under_its_own_hole() {
    let t = revolve(
        &validated(vec![
            rect(1.0, 0.0, 10.0, 6.0),
            rect(2.0, 1.0, 1.0, 2.0),
            rect(6.0, 1.0, 3.0, 4.0),
        ]),
        axis_y(),
        Revolution::Full,
        Tol::witness(),
    )
    .unwrap();
    assert_all_tiers(&t.body);
    let of: Vec<_> = t.cavities.iter().map(|c| c.origin).collect();
    assert_eq!(
        of,
        [1, 2].map(|loop_index| CavityOrigin::Hole { loop_index })
    );
    for (li, cavity) in (1..).zip(&t.cavities) {
        for band in &t.bands[li] {
            assert_eq!(
                t.body.get_face(band.face).unwrap().shell,
                cavity.shell,
                "loop {li}"
            );
        }
    }
}

/// **A screw sweep refuses several regions**, across its axis and beside
/// it, saying how many.
#[test]
fn a_screw_sweep_refuses_a_profile_of_several_regions() {
    use sweep::{ScrewSection, ScrewSweepError, screw_sweep};
    let vp = validated(island_and_block(1.0));
    for section in [
        ScrewSection::Across {
            profile: &vp,
            at: Point2::new(4.0, 3.0),
        },
        ScrewSection::Beside {
            profile: &vp,
            axis: axis_y(),
        },
    ] {
        match screw_sweep(
            section,
            20.0,
            sweep::ScrewExtent::Turns(0.25),
            Tol::witness(),
        ) {
            Err(e @ ScrewSweepError::SeveralRegions { regions: 3 }) => {
                assert!(e.to_string().contains("3 separate regions"), "{e}");
            }
            other => panic!("three regions along a screw: {other:?}"),
        }
    }
}
