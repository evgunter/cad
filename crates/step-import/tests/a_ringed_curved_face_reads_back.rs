//! **A curved face with interior rings reads back as the kernel built
//! it.** Each body here is a boolean whose tool leaves a ring in a
//! cylinder, cone, sphere or torus wall; it is exported, and the text is
//! restated in the ways a file may state the same face: which bound is
//! outer left unsaid, the bounds in the other order, the chart's `u_ref`
//! turned under the ring, and the wall's seam left out (a seamless band,
//! or a cap with no edge to its apex). Every statement imports to the
//! native body's counts and volume, and a statement that contradicts
//! itself refuses typed.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::{arena_census, at_rest};

use std::collections::BTreeMap;

use geom_core::{Affine3, Arc2, Point2, Point3, Tol, Vec3};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use step_import::{ImportOptions, StepImport, import_step};
use sweep::test_support as ts;
use sweep::{ExtrudeSide, Extrusion, Revolution, extrude};
use topo::{AtRestBody, Body, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

fn turned_about_y(poly: &[(f64, f64)], rev: Revolution<f64>) -> AtRestBody<f64> {
    let verts = poly
        .iter()
        .map(|&(x, y)| (Point2::new(x, y), 0.0))
        .collect();
    at_rest(&ts::revolved_about_y(verts, rev, tol()))
}

fn rotated(body: &AtRestBody<f64>, about: Vec3<f64>, by: f64) -> AtRestBody<f64> {
    let turn = Affine3::rotation_about_axis(Point3::origin(), about, by);
    at_rest(&topo::transform_rigid(body, &geom_core::test_support::rigid(&turn, tol())).unwrap())
}

/// A sector of a ring about `y`: `x0..x1` off the axis, `y0..y1` along
/// it, 0.6 rad wide about the azimuth of the point `middle(AT)`. Its
/// planes and its coaxial walls cut a wall about `y` in circles and
/// rulings (a torus wall in circles).
fn sector((x0, x1): (f64, f64), (y0, y1): (f64, f64)) -> AtRestBody<f64> {
    let wedge = turned_about_y(
        &[(x0, y0), (x1, y0), (x1, y1), (x0, y1)],
        Revolution::Partial(0.6),
    );
    rotated(&wedge, Vec3::new(0.0, 1.0, 0.0), AT - 0.3)
}

/// The azimuth of a [`sector`]'s middle, off every wall's own `u_ref`.
const AT: f64 = 2.0;

/// The direction from the axis to a [`sector`]'s middle.
fn middle() -> Vec3<f64> {
    Vec3::new(AT.cos(), 0.0, -AT.sin())
}

fn cut(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Body<f64> {
    match topo::subtract(a, b, tol()).unwrap() {
        BooleanResult::Body(r) => (*r.body).clone(),
        other => panic!("a pocket leaves a body: {other:?}"),
    }
}

fn joined(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Body<f64> {
    match topo::union(a, b, tol()).unwrap() {
        BooleanResult::Body(r) => (*r.body).clone(),
        other => panic!("a boss leaves a body: {other:?}"),
    }
}

fn volume(b: &Body<f64>) -> f64 {
    topo::test_support::pinned_volume("the measured body", &at_rest(b), tol()).volume
}

fn exported(b: &Body<f64>) -> String {
    step_export::step_string(&at_rest(b), &step_export::StepOptions::default(), tol()).unwrap()
}

fn read(text: &str) -> Result<Body<f64>, String> {
    match import_step(text, &ImportOptions::default(), tol()) {
        Ok(StepImport::Solid { body, .. }) => Ok(body.into_body()),
        Ok(other) => panic!("one solid: {other:?}"),
        Err(e) => Err(e.render()),
    }
}

/// `text` imports to `native`'s counts and volume.
fn reads_back(what: &str, native: &Body<f64>, text: &str) {
    reads_back_to(1e-9, what, native, text);
}

/// [`reads_back`], its volume held to `within` of the native one.
fn reads_back_to(within: f64, what: &str, native: &Body<f64>, text: &str) {
    let body = read(text).unwrap_or_else(|e| panic!("{what}: imports: {e}"));
    assert_eq!(arena_census(&body), arena_census(native), "{what}: census");
    let (got, want) = (volume(&body), volume(native));
    assert!(
        (got - want).abs() < within * want,
        "{what}: volume {got} against the native {want}"
    );
}

/// A Part 21 data section by entity id, edited and written back.
struct File {
    head: String,
    data: BTreeMap<u64, String>,
    tail: String,
}

impl File {
    fn of(text: &str) -> Self {
        let from = text.find("\n#").unwrap() + 1;
        let to = from + text[from..].find("ENDSEC;").unwrap();
        let data = text[from..to]
            .split_inclusive(";\n")
            .map(|e| {
                let (id, body) = e.trim().split_once('=').unwrap();
                let id = id.trim().trim_start_matches('#').parse().unwrap();
                (id, body.trim().trim_end_matches(';').to_owned())
            })
            .collect();
        Self {
            head: text[..from].to_owned(),
            data,
            tail: text[to..].to_owned(),
        }
    }

    fn text(&self) -> String {
        let body: String = self
            .data
            .iter()
            .map(|(id, e)| format!("#{id} = {e};\n"))
            .collect();
        format!("{}{body}{}", self.head, self.tail)
    }

    fn add(&mut self, entity: String) -> u64 {
        let id = self.data.keys().last().unwrap() + 1;
        self.data.insert(id, entity);
        id
    }

    /// The entities `id` names, in order.
    fn refs(&self, id: u64) -> Vec<u64> {
        self.data[&id]
            .split('#')
            .skip(1)
            .map(|s| {
                let end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
                s[..end].parse().unwrap()
            })
            .collect()
    }

    fn is(&self, id: u64, keyword: &str) -> bool {
        self.data[&id].starts_with(keyword)
    }

    /// The one curved face with more than one bound: its id, its bounds
    /// and its surface.
    fn ringed(&self) -> (u64, Vec<u64>, u64) {
        let mut found = self.data.keys().filter_map(|&id| {
            let refs = self.is(id, "ADVANCED_FACE").then(|| self.refs(id))?;
            let (surface, bounds) = refs.split_last()?;
            (bounds.len() > 1 && !self.is(*surface, "PLANE"))
                .then(|| (id, bounds.to_vec(), *surface))
        });
        let one = found.next().expect("a ringed curved face");
        assert!(found.next().is_none(), "one ringed curved face");
        one
    }

    fn set_bounds(&mut self, face: u64, bounds: &[u64]) {
        let list: Vec<String> = bounds.iter().map(|b| format!("#{b}")).collect();
        let old = self.data[&face].clone();
        let (from, to) = (old.find("(#").unwrap(), old.find("),").unwrap());
        self.data.insert(
            face,
            format!("{}({}{}", &old[..from], list.join(","), &old[to..]),
        );
    }

    fn rewrite(&mut self, id: u64, from: &str, to: &str) {
        let old = &self.data[&id];
        assert!(old.contains(from), "#{id} = {old} says {from}");
        let new = old.replacen(from, to, 1);
        self.data.insert(id, new);
    }

    /// The outer bound unsaid on every face.
    fn unstated(mut self) -> Self {
        for e in self.data.values_mut() {
            *e = e.replace("FACE_OUTER_BOUND", "FACE_BOUND");
        }
        self
    }

    /// The ringed face's bounds in the other order.
    fn reversed_bounds(mut self) -> Self {
        let (face, mut bounds, _) = self.ringed();
        bounds.reverse();
        self.set_bounds(face, &bounds);
        self
    }

    /// The ringed wall's `u_ref` turned to `toward`: the same surface,
    /// its chart's seam azimuth there.
    fn seam_turned_to(mut self, toward: Vec3<f64>) -> Self {
        let (_, _, surface) = self.ringed();
        let placement = self.refs(surface)[0];
        let at = self.refs(placement);
        let f = |x: f64| format!("{x:?}");
        let toward = self.add(format!(
            "DIRECTION('',({},{},{}))",
            f(toward.x),
            f(toward.y),
            f(toward.z)
        ));
        let turned = self.add(format!(
            "AXIS2_PLACEMENT_3D('',#{},#{},#{toward})",
            at[0], at[1]
        ));
        self.rewrite(surface, &format!("#{placement},"), &format!("#{turned},"));
        self
    }

    /// The ringed wall with its seam left out: the edge its outer bound
    /// walks out and back is dropped, and what it joined stands as bounds
    /// of its own, none stated outer. A seam with nothing at its far end
    /// (a wrap edge to a pole) leaves one.
    fn seamless(self) -> Self {
        let mut f = self.unstated();
        let (face, bounds, _) = f.ringed();
        let uses = |f: &Self, bound: u64| f.refs(f.refs(bound)[0]);
        let edge = |f: &Self, u: u64| f.refs(u)[0];
        let seamed = |f: &Self, bound: u64| {
            let us = uses(f, bound);
            (0..us.len())
                .flat_map(|i| (0..i).map(move |j| (j, i)))
                .find(|&(j, i)| edge(f, us[j]) == edge(f, us[i]))
        };
        let outer = bounds
            .iter()
            .position(|&b| seamed(&f, b).is_some())
            .expect("the wall states its seam");
        let us = uses(&f, bounds[outer]);
        let (j, i) = seamed(&f, bounds[outer]).unwrap();
        let near = us[j + 1..i].to_vec();
        let far = [&us[i + 1..], &us[..j]].concat();
        let mut left: Vec<u64> = Vec::new();
        for piece in [near, far] {
            if piece.is_empty() {
                continue;
            }
            let list: Vec<String> = piece.iter().map(|u| format!("#{u}")).collect();
            let lp = f.add(format!("EDGE_LOOP('',({}))", list.join(",")));
            left.push(f.add(format!("FACE_BOUND('',#{lp},.T.)")));
        }
        left.extend(
            bounds
                .iter()
                .enumerate()
                .filter_map(|(k, &b)| (k != outer).then_some(b)),
        );
        f.set_bounds(face, &left);
        f
    }
}

/// `native`'s text, restated every way a seamed file may state it.
fn reads_back_however_stated(what: &str, native: &Body<f64>, under: Vec3<f64>) {
    let text = exported(native);
    let file = || File::of(&text);
    let say = |how: &str| format!("{what}, {how}");
    reads_back(&say("as exported"), native, &text);
    reads_back(&say("outer unsaid"), native, &file().unstated().text());
    let swapped = file().unstated().reversed_bounds();
    reads_back(&say("the ring first"), native, &swapped.text());
    let straddled = file().unstated().seam_turned_to(under);
    reads_back(&say("the ring over u_ref"), native, &straddled.text());
}

/// The wall also stated without its seam, clear of the ring and under it.
fn reads_back_seamless(what: &str, native: &Body<f64>) {
    let text = exported(native);
    let bare = File::of(&text).seamless();
    reads_back(&format!("{what}, seamless"), native, &bare.text());
    let under = File::of(&text).seamless().seam_turned_to(middle());
    reads_back(
        &format!("{what}, seamless with the ring over u_ref"),
        native,
        &under.text(),
    );
}

fn pipe() -> AtRestBody<f64> {
    turned_about_y(
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 3.0), (0.0, 3.0)],
        Revolution::Full,
    )
}

/// **A pocket and a boss in a cylinder wall**, their removed and added
/// volumes the sector's own closed form.
#[test]
fn a_ringed_cylinder_wall_reads_back() {
    let (pipe, tool) = (pipe(), sector((0.8, 1.2), (1.0, 1.5)));
    let full = 3.0 * core::f64::consts::PI;
    for (what, native, want) in [
        (
            "a pocket",
            cut(&pipe, &tool),
            full - 0.3 * (1.0 - 0.64) * 0.5,
        ),
        (
            "a boss",
            joined(&pipe, &tool),
            full + 0.3 * (1.44 - 1.0) * 0.5,
        ),
    ] {
        assert!((volume(&native) - want).abs() < 1e-9, "{what}: {want}");
        reads_back_however_stated(what, &native, middle());
        reads_back_seamless(what, &native);
    }
}

/// **A cone wall's pocket**, on a frustum and on a cone to its apex: the
/// frustum without its seam is a band, the other a cap whose apex no edge
/// reaches, and the wrap edge minted there clears the ring.
#[test]
fn a_ringed_cone_wall_reads_back() {
    let frustum = [(0.0, 0.0), (1.5, 0.0), (0.8, 3.0), (0.0, 3.0)];
    let tip = [(0.0, 0.0), (1.5, 0.0), (0.0, 3.0)];
    for (what, wall) in [("a frustum", &frustum[..]), ("a cone", &tip[..])] {
        let wall = turned_about_y(wall, Revolution::Full);
        let native = cut(&wall, &sector((0.7, 2.0), (1.0, 1.4)));
        reads_back_however_stated(what, &native, middle());
        reads_back_seamless(what, &native);
    }
}

/// **A torus wall's pocket**, ringed by circles alone: two about the axis
/// and two about the tube.
#[test]
fn a_ringed_torus_wall_reads_back() {
    let donut = at_rest(&ts::revolved_about_y(
        vec![(Point2::new(1.6, 0.0), 1.0), (Point2::new(2.4, 0.0), 1.0)],
        Revolution::Full,
        tol(),
    ));
    let native = cut(&donut, &sector((2.2, 2.6), (0.05, 0.2)));
    reads_back_however_stated("a torus pocket", &native, middle());
}

/// **A bar through a ball** leaves two rings in one wall, and the wall's
/// own bound is an edge between its poles walked out and back, which
/// holds neither ring in the chart.
#[test]
fn a_sphere_wall_with_two_rings_reads_back() {
    let ball = at_rest(&ts::ball_poled_z(1.0, Vec3::new(0.0, 0.0, 0.0), tol()));
    let bar = at_rest(&ts::brick((-2.0, 2.0), (0.1, 0.4), (0.1, 0.4), tol()));
    let native = cut(&ball, &bar);
    reads_back_however_stated("a bored ball", &native, Vec3::new(1.0, 0.3, 0.0));
}

/// **A turned bar through a pipe** rings the wall with ellipse arcs.
#[test]
fn a_wall_ringed_by_ellipse_arcs_reads_back() {
    let bar = at_rest(&ts::brick((-1.1, 1.1), (-0.15, 0.15), (0.2, 0.7), tol()));
    let bar = rotated(&bar, Vec3::new(1.0, 0.0, 0.0), 0.7);
    let pipe = turned_about_y(
        &[(0.0, -2.0), (1.0, -2.0), (1.0, 2.0), (0.0, 2.0)],
        Revolution::Full,
    );
    for (what, native) in [
        ("a turned bar's hole", cut(&pipe, &bar)),
        ("a turned bar's stubs", joined(&pipe, &bar)),
    ] {
        reads_back_however_stated(what, &native, Vec3::new(1.0, 0.0, 0.2));
    }
}

/// **A file that contradicts itself about the outer bound refuses**: the
/// ring stated outer where the geometry makes it interior, on the seamed
/// wall and beside a seamless wall's rims. A bound of its own on a spline
/// wall refuses saying so.
#[test]
fn a_ringed_wall_misstated_refuses_typed() {
    let native = cut(&pipe(), &sector((0.8, 1.2), (1.0, 1.5)));
    let text = exported(&native);
    let ring_outer = |mut f: File| {
        let (_, bounds, _) = f.ringed();
        f.rewrite(*bounds.last().unwrap(), "FACE_BOUND", "FACE_OUTER_BOUND");
        f.text()
    };
    let mut spline = File::of(&text).unstated();
    let (_, _, surface) = spline.ringed();
    let net: Vec<String> = (0..3)
        .map(|i| {
            let row: Vec<String> = (0..3)
                .map(|j| {
                    let z = [[0.0, 0.3, -0.2], [0.5, -0.4, 0.1], [0.0, 0.6, 0.2]][i][j];
                    let p = spline.add(format!("CARTESIAN_POINT('',({i}.,{j}.,{z:?}))"));
                    format!("#{p}")
                })
                .collect();
            format!("({})", row.join(","))
        })
        .collect();
    spline.data.insert(
        surface,
        format!(
            "B_SPLINE_SURFACE_WITH_KNOTS('',2,2,({}),.UNSPECIFIED.,.F.,.F.,.F.,(3,3),(3,3),\
             (0.,1.),(0.,1.),.UNSPECIFIED.)",
            net.join(",")
        ),
    );
    for (what, text, says) in [
        (
            "the ring stated outer",
            ring_outer(File::of(&text).unstated()),
            "whose stated FACE_OUTER_BOUND is not the bound its own geometry makes outer",
        ),
        (
            "the ring stated outer beside two rims",
            ring_outer(File::of(&text).seamless()),
            "whose stated FACE_OUTER_BOUND is an interior ring and neither of its rims",
        ),
        (
            "a spline wall",
            spline.text(),
            "a face on a spline surface with more than one bound",
        ),
    ] {
        let said = read(&text).expect_err(what);
        assert!(said.contains(says), "{what}: {said}");
    }
}

/// **Two crossing rods read back**: a rod of radius 10 mm and one of
/// radius 6 mm leaving it square from its axis, united, the wide rod's seam
/// under the narrow one. An edge of theirs ends where the ruling sweep
/// places a cut, which is on the boundary of the ball it is swept in. Red if
/// that cut is left there: the edge then refuses at the band's own top.
///
/// Its marched edges are fitted within ε, so the volume's allowance follows
/// ε above the default.
#[test]
fn two_united_crossing_rods_read_back() {
    let rod = |plane, r: f64, h: f64| {
        let circle = RawLoop::new([(
            Point2::new(r, 0.0),
            Segment::Arc(Arc2 {
                centre: Point2::new(0.0, 0.0),
                radius: r,
                sweep: core::f64::consts::TAU,
            }),
        )]);
        let profile = Profile::new(plane, vec![circle]).validate(tol()).unwrap();
        let along = Extrusion::Distance {
            depth: h,
            side: ExtrudeSide::Along,
        };
        at_rest(&extrude(&profile, along, tol()).unwrap().body)
    };
    let run = SketchPlane::xy_at(Point3::new(0.0, 0.0, -0.040));
    let native = joined(
        &rod(run, 0.010, 0.080),
        &rod(SketchPlane::yz(), 0.006, 0.040),
    );
    let within = tol().get().eps.max(1e-9);
    reads_back_to(within, "two crossing rods", &native, &exported(&native));
}
