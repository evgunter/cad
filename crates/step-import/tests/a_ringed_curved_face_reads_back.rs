//! **A curved face with interior rings reads back as the kernel built
//! it.** Each body here is a boolean whose tool leaves a ring in a
//! cylinder, cone, sphere, torus or spline wall; it is exported, and the text is
//! restated in the ways a file may state the same face: which bound is
//! outer left unsaid, the bounds in the other order, the chart's `u_ref`
//! turned under the ring, and the wall's seam left out (a seamless band,
//! or a cap with no edge to its apex). Each statement a row makes imports
//! to the native body's volume, and to its counts where the seam the import
//! adds is the native one. A statement that contradicts itself refuses
//! typed, and so does a sound one whose seam the import does not place
//! (`step-import-refuses-curved-faces-whose-bounds-leave-no-seam`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::{arena_census, at_rest};

use core::f64::consts::FRAC_PI_2;
use std::collections::{BTreeMap, btree_map::Entry};

use geom_core::{Affine3, Arc2, Point2, Point3, Tol, Vec3};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use step_import::{ImportOptions, StepImport, StepImportError, import_step};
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
    measured(b).0
}

/// `b`'s volume and the pad it is known within, in cubic metres.
fn measured(b: &Body<f64>) -> (f64, f64) {
    let read = topo::test_support::pinned_volume("the measured body", &at_rest(b), tol());
    (read.volume, read.volume_pad)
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
    let body = reads_back_counted(what, native, text);
    let (got, want) = (volume(&body), volume(native));
    assert!(
        (got - want).abs() < 1e-9 * want,
        "{what}: volume {got} against the native {want}"
    );
}

/// `text` imports to `native`'s counts: the body it imports to.
fn reads_back_counted(what: &str, native: &Body<f64>, text: &str) -> Body<f64> {
    let body = read(text).unwrap_or_else(|e| panic!("{what}: imports: {e}"));
    assert_eq!(arena_census(&body), arena_census(native), "{what}: census");
    body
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

    /// Every bound of every face stated outer, as some writers do.
    fn all_outer(self) -> Self {
        let mut f = self.unstated();
        for e in f.data.values_mut() {
            *e = e.replace("FACE_BOUND", "FACE_OUTER_BOUND");
        }
        f
    }

    /// The ringed face's last bound stated outer, and it alone.
    fn ring_outer(self) -> Self {
        let mut f = self.unstated();
        let (_, bounds, _) = f.ringed();
        f.rewrite(*bounds.last().unwrap(), "FACE_BOUND", "FACE_OUTER_BOUND");
        f
    }

    /// The ringed face's bounds in the other order.
    fn reversed_bounds(mut self) -> Self {
        let (face, mut bounds, _) = self.ringed();
        bounds.reverse();
        self.set_bounds(face, &bounds);
        self
    }

    /// The ringed wall's surface moved by `by` along `x`, its bounds left.
    fn wall_moved(mut self, by: f64) -> Self {
        let (_, _, surface) = self.ringed();
        for p in self.refs(surface) {
            let e = &self.data[&p];
            let at = e.rfind('(').unwrap() + 1;
            let end = at + e[at..].find(',').unwrap();
            let x: f64 = e[at..end].parse().unwrap();
            let moved = format!("{}{:?}{}", &e[..at], x + by, &e[end..]);
            self.data.insert(p, moved);
        }
        self
    }

    /// The ringed wall, one polynomial piece of degree 2 in its second
    /// parameter, stated at degree 5 there: the same surface.
    fn wall_raised(mut self) -> Self {
        let (_, _, surface) = self.ringed();
        let old = self.data[&surface].clone();
        assert!(old.contains(", 2, ((") && old.contains("(3, 3)"), "{old}");
        let at = |f: &Self, id: u64| -> Vec<f64> {
            let e = &f.data[&id];
            let (from, to) = (e.rfind('(').unwrap() + 1, e.find(')').unwrap());
            e[from..to]
                .split(',')
                .map(|c| c.trim().parse().unwrap())
                .collect()
        };
        let rows: Vec<String> = self
            .refs(surface)
            .chunks(3)
            .map(|row| {
                let mut row: Vec<Vec<f64>> = row.iter().map(|&p| at(&self, p)).collect();
                while row.len() < 6 {
                    let n = row.len();
                    let mixed = (0..=n).map(|i| {
                        let t = i as f64 / n as f64;
                        let (before, here) = (&row[i.saturating_sub(1)], &row[i.min(n - 1)]);
                        (0..3)
                            .map(|k| t * before[k] + (1.0 - t) * here[k])
                            .collect()
                    });
                    row = mixed.collect();
                }
                let points = row.iter().map(|p| {
                    let p = self.add(format!(
                        "CARTESIAN_POINT('', ({:?}, {:?}, {:?}))",
                        p[0], p[1], p[2]
                    ));
                    format!("#{p}")
                });
                format!("({})", points.collect::<Vec<_>>().join(", "))
            })
            .collect();
        let (from, to) = (old.find(", 2, ((").unwrap(), old.find("))").unwrap() + 2);
        let new = format!("{}, 5, ({}){}", &old[..from], rows.join(", "), &old[to..]);
        self.data.insert(surface, new.replace("(3, 3)", "(6, 6)"));
        self
    }

    fn shell(&self) -> u64 {
        let shell = |&&id: &&u64| self.is(id, "CLOSED_SHELL");
        *self.data.keys().find(shell).expect("a shell")
    }

    /// The edges of a bound.
    fn edges(&self, bound: u64) -> Vec<u64> {
        let uses = self.refs(self.refs(bound)[0]);
        uses.iter().map(|&u| self.refs(u)[0]).collect()
    }

    /// This pocketed body with the pocket of `other` as well, which is the
    /// same body with one pocket elsewhere: `other`'s ring on the ringed wall,
    /// and the faces of its pocket in the shell.
    fn with_the_pocket_of(mut self, other: &Self) -> Self {
        let off = self.data.keys().last().unwrap() + 1000;
        let shift = |e: &str| {
            let mut parts = e.split('#');
            let mut out = parts.next().unwrap().to_owned();
            for part in parts {
                let end = part.find(|c: char| !c.is_ascii_digit());
                let (id, rest) = part.split_at(end.unwrap_or(part.len()));
                out += &format!("#{}{rest}", id.parse::<u64>().unwrap() + off);
            }
            out
        };
        let (wall, bounds, _) = other.ringed();
        let ring = *bounds.last().unwrap();
        assert!(other.is(ring, "FACE_BOUND"), "the ring is stated last");
        // The pocket is the ring's neighbours and theirs.
        let faces = other.refs(other.shell());
        let around = |f: u64| -> Vec<u64> {
            let refs = other.refs(f);
            let bounds = &refs[..refs.len() - 1];
            bounds.iter().flat_map(|&b| other.edges(b)).collect()
        };
        let mut pocket: Vec<u64> = Vec::new();
        let mut reached = other.edges(ring);
        for _ in 0..2 {
            for &f in faces.iter().filter(|&&f| f != wall) {
                if !pocket.contains(&f) && around(f).iter().any(|e| reached.contains(e)) {
                    pocket.push(f);
                }
            }
            reached = pocket.iter().flat_map(|&f| around(f)).collect();
        }
        let mut open: Vec<u64> = pocket.iter().copied().chain([ring]).collect();
        while let Some(id) = open.pop() {
            if let Entry::Vacant(at) = self.data.entry(id + off) {
                at.insert(shift(&other.data[&id]));
                open.extend(other.refs(id));
            }
        }
        let (face, mut bounds, _) = self.ringed();
        bounds.push(ring + off);
        self.set_bounds(face, &bounds);
        let shell = self.shell();
        let more: String = pocket.iter().map(|f| format!(",#{}", f + off)).collect();
        self.rewrite(shell, "))", &format!("{more}))"));
        self
    }

    /// The ringed face's last bound, the ring, begun at each of its corners.
    fn ring_begun_anywhere(self) -> Vec<Self> {
        let (_, bounds, _) = self.ringed();
        let ring = self.refs(*bounds.last().unwrap())[0];
        let uses = self.refs(ring);
        let begun = |at: usize| {
            let mut uses = uses.clone();
            uses.rotate_left(at);
            let list: Vec<String> = uses.iter().map(|u| format!("#{u}")).collect();
            let mut data = self.data.clone();
            data.insert(ring, format!("EDGE_LOOP('',({}))", list.join(",")));
            Self {
                head: self.head.clone(),
                data,
                tail: self.tail.clone(),
            }
        };
        (0..uses.len()).map(begun).collect()
    }

    /// The ringed wall's `u_ref` turned to `toward`: the same surface,
    /// its chart's seam azimuth there.
    fn seam_turned_to(self, toward: Vec3<f64>) -> Self {
        self.placed_on(None, toward)
    }

    /// The ringed surface placed on another `u_ref`, and on another axis
    /// where one is given (a sphere is the same surface on any).
    fn placed_on(mut self, axis: Option<Vec3<f64>>, toward: Vec3<f64>) -> Self {
        let (_, _, surface) = self.ringed();
        let placement = self.refs(surface)[0];
        let at = self.refs(placement);
        let mut direction =
            |d: Vec3<f64>| self.add(format!("DIRECTION('',({:?},{:?},{:?}))", d.x, d.y, d.z));
        let axis = axis.map_or(at[1], &mut direction);
        let toward = direction(toward);
        let turned = self.add(format!(
            "AXIS2_PLACEMENT_3D('',#{},#{axis},#{toward})",
            at[0]
        ));
        self.rewrite(surface, &format!("#{placement},"), &format!("#{turned},"));
        self
    }

    /// The ringed wall with its seam left out: the edge its outer bound
    /// walks out and back is dropped, and what it joined stands as bounds
    /// of its own, none stated outer. A seam with nothing at its far end
    /// (a wrap edge to a pole) leaves one.
    fn seamless(self) -> Self {
        let (face, bounds, _) = self.ringed();
        self.without_the_seam(face, &bounds)
    }

    /// [`Self::seamless`] for the one face on a sphere, ringed or not.
    fn ball_seamless(self) -> Self {
        let mut found = self.data.keys().filter_map(|&id| {
            let refs = self.is(id, "ADVANCED_FACE").then(|| self.refs(id))?;
            let (surface, bounds) = refs.split_last()?;
            self.is(*surface, "SPHERICAL_SURFACE")
                .then(|| (id, bounds.to_vec()))
        });
        let (face, bounds) = found.next().expect("a face on a sphere");
        drop(found);
        self.without_the_seam(face, &bounds)
    }

    fn without_the_seam(self, face: u64, bounds: &[u64]) -> Self {
        let mut f = self.unstated();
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
    reads_back(&say("all stated outer"), native, &file().all_outer().text());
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

/// **A cone cut along its axis, a pocket in its wall**: through the apex,
/// where the wall's outer bound has no azimuth, and past it, where that
/// bound turns about the axis faster than it is sampled. Whichever bounds
/// the file states outer, or none, the wall reads, with its edge to the
/// apex and without; a pocket alone stated outer is said to be the bound
/// misstated. The narrow cone's pocket is 1 mm off its rim: seen along the
/// axis, 17 µm, which the rim has to be sampled finely to read.
#[test]
fn a_ringed_cone_wall_cut_by_its_apex_reads_back() {
    let wide = ((1.0, 3.0), (0.3, 2.0), (0.9, 1.1));
    let narrow = ((0.25, 15.0), (0.15, 1.0), (0.001, 1.0));
    for (((base, high), across, up), past) in [(wide, 0.0), (narrow, 0.0), (wide, 0.1)] {
        let what = format!("a cone of base {base} cut {past} past its apex");
        let cone = turned_about_y(&[(0.0, 0.0), (base, 0.0), (0.0, high)], Revolution::Full);
        let beside = at_rest(&ts::brick((-2.0, 2.0), (-1.0, 40.0), (past, 2.0), tol()));
        let half = at_rest(&cut(&cone, &beside));
        let back = Vec3::new(0.0, 1.0, 0.0);
        let pocket = rotated(&sector(across, up), back, FRAC_PI_2 - AT);
        let native = cut(&half, &pocket);
        let text = exported(&native);
        let mut misstated = vec![File::of(&text).ring_outer()];
        if past == 0.0 {
            reads_back_however_stated(&what, &native, Vec3::new(0.1, 0.0, -1.0));
            let unsaid = File::of(&text).unstated();
            for (k, file) in unsaid.ring_begun_anywhere().iter().enumerate() {
                let how = format!("{what}, the pocket begun at corner {k}");
                reads_back(&how, &native, &file.text());
            }
        } else {
            // The cut is a conic, which the file states to ε.
            let bare = || File::of(&text).seamless();
            for (how, file) in [
                ("outer unsaid", File::of(&text).unstated()),
                ("no edge to the apex", bare()),
            ] {
                let how = format!("{what}, {how}");
                let read = reads_back_counted(&how, &native, &file.text());
                holds_the_volume(&how, &read, &native);
            }
            misstated.push(bare().ring_outer());
        }
        for file in misstated {
            let said = read(&file.text()).expect_err(&what);
            assert!(
                said.contains("whose stated FACE_OUTER_BOUND is not the bound its own geometry"),
                "{what}: {said}"
            );
        }
    }
}

/// **A narrow cone cut through its apex, its pocket's sides hyperbolas**,
/// which a file states as splines and which seen along the axis are a
/// twentieth of their length: the bounds are told apart where none is stated
/// outer. A file states a hyperbola to ε.
#[test]
fn a_ringed_narrow_cone_wall_with_hyperbola_sides_reads_back() {
    // As small as the kernel cuts it at the run's ε: on a larger one the spline
    // has more spans, and a length read span by span is nearer its own.
    let high = if tol().eps() < 1e-7 { 0.1 } else { 20.0 };
    let base = high * 3.0_f64.to_radians().tan();
    let cone = turned_about_y(&[(0.0, 0.0), (base, 0.0), (0.0, high)], Revolution::Full);
    let beside = at_rest(&ts::brick((-1.0, 0.0), (-1.0, 1.0), (-1.0, 1.0), tol()));
    let half = at_rest(&cut(&cone, &beside));
    let (across, up) = ((0.01 * base, 0.03 * base), (0.1 * high, 0.95 * high));
    let bar = at_rest(&ts::brick(across, up, (0.01 * base, 1.0), tol()));
    let native = cut(&half, &bar);
    let text = exported(&native);
    for (how, file) in [
        ("outer unsaid", File::of(&text).unstated()),
        (
            "the pocket first",
            File::of(&text).unstated().reversed_bounds(),
        ),
    ] {
        let read = reads_back_counted(how, &native, &file.text());
        holds_the_volume(how, &read, &native);
    }
}

/// **A pocket whose edges are trimmed out of longer splines** reads as the
/// pocket does: half a cone cut through its apex, in a file that draws two
/// sides of the pocket on splines that run past it both ways. Sampled over
/// the whole of them, the pocket's bound would run off the pocket.
#[test]
fn a_ringed_cone_wall_with_trimmed_splines_reads_back() {
    let text = include_str!("fixtures/half-cone-pocket-trimmed-splines.step");
    let cone = turned_about_y(&[(0.0, 0.0), (1.0, 0.0), (0.0, 3.0)], Revolution::Full);
    let beside = at_rest(&ts::brick((-2.0, 0.0), (-1.0, 4.0), (-2.0, 2.0), tol()));
    let half = at_rest(&cut(&cone, &beside));
    let bar = at_rest(&ts::brick((0.2, 0.4), (0.9, 1.1), (0.0, 2.0), tol()));
    let native = cut(&half, &bar);
    for (how, file) in [
        ("as exported", File::of(text)),
        ("outer unsaid", File::of(text).unstated()),
        ("all stated outer", File::of(text).all_outer()),
        (
            "the pocket first",
            File::of(text).unstated().reversed_bounds(),
        ),
    ] {
        let read = reads_back_counted(how, &native, &file.text());
        holds_the_volume(how, &read, &native);
    }
}

/// **A pocket that turns as the wall's outer bound does** refuses on a cone
/// cut through its apex. Where the file does not say which bound is outer, the
/// refusal says how they turn. Where it does, no other bound is found outer, so
/// its word stands, and the body is refused for what it comes to.
#[test]
fn a_ringed_cone_wall_whose_pocket_turns_about_refuses() {
    let cone = turned_about_y(&[(0.0, 0.0), (1.0, 0.0), (0.0, 3.0)], Revolution::Full);
    let beside = at_rest(&ts::brick((-2.0, 2.0), (-1.0, 4.0), (0.0, 2.0), tol()));
    let half = at_rest(&cut(&cone, &beside));
    let back = Vec3::new(0.0, 1.0, 0.0);
    let pocket = rotated(&sector((0.3, 2.0), (0.9, 1.1)), back, FRAC_PI_2 - AT);
    let mut file = File::of(&exported(&cut(&half, &pocket)));
    let (_, bounds, _) = file.ringed();
    file.rewrite(*bounds.last().unwrap(), ".T.", ".F.");
    let turns = "a ring that turns the same way as the bound that would hold it";
    let stated = read(&file.text()).expect_err("the outer bound stated");
    assert!(
        stated.contains("must be traversed exactly twice per shell"),
        "{stated}"
    );
    let unsaid = read(&file.unstated().text()).expect_err("no bound stated outer");
    assert!(unsaid.contains(turns), "{unsaid}");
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

/// A loft of three rectangles `x` by `y` in half sides, stacked from
/// `z = 0` at each `z`: four spline walls, bulged where the middle one is
/// wider.
fn lofted(sections: [(f64, f64, f64); 3]) -> AtRestBody<f64> {
    let sections = sections.map(|(x, y, z)| {
        let corners = [(-x, -y), (x, -y), (x, y), (-x, y)].map(|(x, y)| (Point2::new(x, y), 0.0));
        let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, z));
        Profile::new(plane, vec![RawLoop::polygon(corners.map(|(p, _)| p))])
            .validate(tol())
            .unwrap()
    });
    let lofted = sweep::loft_profiles(&sections, &sweep::LoftMatch::InOrder, 2, tol()).unwrap();
    at_rest(&lofted.body)
}

/// **A square pocket in a loft's wall**: its ring is read on the wall's own
/// spline chart. The outer bound is stated, unsaid and last, on a wall that
/// bulges; a ring stated outer is a contradiction. A wall so nearly flat
/// that recognition does not decide whether it is a cylinder is read alike.
#[test]
fn a_ringed_spline_wall_reads_back() {
    let post = at_rest(&ts::brick((0.1, 0.5), (-0.3, 0.2), (0.0, 3.0), tol()));
    let post = rotated(&post, Vec3::new(0.0, 1.0, 0.0), 1.4);
    let pocketed = |middle: f64| {
        let wall = lofted([
            (1.0, 0.8, -1.0),
            (middle, 0.8 * middle, 0.0),
            (1.0, 0.8, 1.2),
        ]);
        cut(&wall, &post)
    };
    let shallow = pocketed(1.001);
    let unsaid = File::of(&exported(&shallow)).unstated().text();
    let body = reads_back_counted("a wall that hardly bulges", &shallow, &unsaid);
    // What the ε of the run lets move, over the walls' 16 m².
    let (got, want) = (volume(&body), volume(&shallow));
    assert!(
        (got - want).abs() < (16.0 * tol().eps()).max(1e-9 * want),
        "a wall that hardly bulges: volume {got} against the native {want}"
    );

    let native = pocketed(1.4);
    let text = exported(&native);
    let file = || File::of(&text);
    for (how, text) in [
        ("as exported", file().text()),
        ("outer unsaid", file().unstated().text()),
        ("the ring first", file().unstated().reversed_bounds().text()),
    ] {
        reads_back(&format!("a bulged wall, {how}"), &native, &text);
    }
    let off = file().unstated().wall_moved(1e-3);
    let said = read(&off.text()).expect_err("a wall a millimetre off its bounds");
    let (_, bounds, _) = off.ringed();
    let names = bounds.iter().any(|b| said.contains(&format!("#{b}:")));
    assert!(names && said.contains("BoundOnWall"), "{said}");
    let mut ring_outer = file().unstated();
    let (_, bounds, _) = ring_outer.ringed();
    ring_outer.rewrite(*bounds.last().unwrap(), "FACE_BOUND", "FACE_OUTER_BOUND");
    let said = read(&ring_outer.text()).expect_err("a ring stated outer");
    assert!(
        said.contains("is not the bound its own geometry makes outer"),
        "{said}"
    );
}

/// **A wall that no rule measures once it has a second bound refuses at its
/// face, and after what its bounds say of the file**: a pocketed wall stated
/// at degree 5 in its second parameter. With its ring turned, or stated
/// outer, the file contradicts itself, and that is the refusal. Red if the
/// degree is asked before the bounds are read.
#[test]
fn a_wall_that_no_rule_measures_refuses_after_its_bounds_are_read() {
    let post = at_rest(&ts::brick((0.1, 0.5), (-0.3, 0.2), (0.0, 3.0), tol()));
    let post = rotated(&post, Vec3::new(0.0, 1.0, 0.0), 1.4);
    let wall = lofted([(1.0, 0.8, -1.0), (1.4, 1.12, 0.0), (1.0, 0.8, 1.2)]);
    let text = exported(&cut(&wall, &post));
    let raised = || File::of(&text).unstated().wall_raised();
    let ring = |mut f: File, from: &str, to: &str| {
        let (_, bounds, _) = f.ringed();
        f.rewrite(*bounds.last().unwrap(), from, to);
        f.text()
    };
    for (what, text, says) in [
        (
            "sound",
            raised().text(),
            "surface of degree 5 in its second parameter",
        ),
        (
            "the ring turned",
            ring(raised(), ".T.", ".F."),
            "a ring that turns the same way as the bound that would hold it",
        ),
        (
            "the ring stated outer",
            ring(raised(), "FACE_BOUND", "FACE_OUTER_BOUND"),
            "is not the bound its own geometry makes outer",
        ),
    ] {
        let said = read(&text).expect_err(what);
        assert!(said.contains(says), "{what}: {said}");
    }
}

/// **A closed spline wall between two rims is told to be stated in parts**,
/// of whatever degree: a part with one bound is measured at any. Red at
/// degree 5 if the degree is asked before the bounds are read.
#[test]
fn a_closed_spline_wall_between_two_rims_is_told_to_be_stated_in_parts() {
    let rod = turned_about_y(
        &[(0.0, -1.0), (1.0, -1.0), (1.0, 1.0), (0.0, 1.0)],
        Revolution::Full,
    );
    let text = exported(&at_rest(&rod));
    // A closed cubic in `(x, z)` from the rims' own vertex, turning as the
    // rod's circles do and far from round.
    let around = [
        (1.0, 0.0),
        (1.0, -0.7),
        (-0.3, -1.3),
        (-1.4, 0.0),
        (-0.3, 1.3),
        (1.0, 0.7),
        (1.0, 0.0),
    ];
    for degree in [1, 5] {
        let mut f = File::of(&text);
        let only = |f: &File, keyword: &str| -> Vec<u64> {
            f.data
                .keys()
                .copied()
                .filter(|&id| f.is(id, keyword))
                .collect()
        };
        let wall = only(&f, "CYLINDRICAL_SURFACE")[0];
        let faces = only(&f, "ADVANCED_FACE");
        let face = faces.into_iter().find(|&id| f.refs(id).contains(&wall));
        let face = face.expect("the rod's wall");
        let bounds = f.refs(face);
        f = f.without_the_seam(face, &bounds[..bounds.len() - 1]);
        let point = |f: &mut File, (x, z): (f64, f64), y: f64| {
            format!(
                "#{}",
                f.add(format!("CARTESIAN_POINT('', ({x:?}, {y:?}, {z:?}))"))
            )
        };
        let knots = "(4, 1, 1, 1, 4)";
        let at = "(0.0, 0.25, 0.5, 0.75, 1.0)";
        for circle in only(&f, "CIRCLE") {
            let placed = f.data[&f.refs(f.refs(circle)[0])[0]].clone();
            let y = if placed.contains("-1.0") { -1.0 } else { 1.0 };
            let net = around.map(|p| point(&mut f, p, y)).join(", ");
            let rim = format!(
                "B_SPLINE_CURVE_WITH_KNOTS('', 3, ({net}), .UNSPECIFIED., .T., .F., {knots}, \
                 {at}, .UNSPECIFIED.)"
            );
            f.data.insert(circle, rim);
        }
        let rows = around.map(|p| {
            let row: Vec<String> = (0..=degree)
                .map(|j| point(&mut f, p, 2.0 * f64::from(j) / f64::from(degree) - 1.0))
                .collect();
            format!("({})", row.join(", "))
        });
        let (rows, ends) = (rows.join(", "), degree + 1);
        let spline = format!(
            "B_SPLINE_SURFACE_WITH_KNOTS('', 3, {degree}, ({rows}), .UNSPECIFIED., .T., .F., \
             .F., {knots}, ({ends}, {ends}), {at}, (0.0, 1.0), .UNSPECIFIED.)"
        );
        f.data.insert(wall, spline);
        let said = read(&f.text()).expect_err("a wall between two rims");
        assert!(
            said.contains("Recourse: state the wall in parts"),
            "degree {degree}: {said}"
        );
    }
}

/// **A pocket in a spline wall that ends in a point reads back**, its outer
/// bound stated, and unsaid and last: the pole is a whole side of the wall's chart,
/// which the outer bound runs up to and down from.
#[test]
fn a_pocket_in_a_wall_that_ends_in_a_pole_reads_back() {
    let dome = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/spline-pole/dome.step"
    );
    let dome = at_rest(&read(&std::fs::read_to_string(dome).unwrap()).unwrap());
    let corners = dome
        .vertices()
        .map(|(_, v)| *dome.get_point(v.point).unwrap());
    let corners: Vec<_> = corners.collect();
    let reach = |of: fn(&Point3<f64>) -> f64| {
        let all = corners.iter().map(of);
        let lo = all.clone().fold(f64::INFINITY, f64::min);
        (lo, all.fold(f64::NEG_INFINITY, f64::max))
    };
    let (x, y, z) = (reach(|p| p.x), reach(|p| p.y), reach(|p| p.z));
    let size = (x.1 - x.0).max(z.1 - z.0);
    let at = |(lo, hi): (f64, f64), off: f64| {
        let mid = 0.5 * (lo + hi) + off * size;
        (mid - 0.03 * size, mid + 0.03 * size)
    };
    let post = (z.0 + 0.45 * (z.1 - z.0), z.1 + size);
    let post = ts::brick(at(x, 0.17), at(y, 0.13), post, tol());
    let native = cut(&dome, &at_rest(&post));
    let text = exported(&native);
    reads_back("a dome, as exported", &native, &text);
    let unsaid = File::of(&text).unstated().reversed_bounds().text();
    reads_back(
        "a dome, the ring first and none stated outer",
        &native,
        &unsaid,
    );
}

/// **Two pockets in one another's way refuse at the at-rest gate**: a ring
/// inside another ring's void, and one across it. The inference asks of each
/// ring only whether the outer bound holds it, so nothing before the gate
/// reads the two against each other. Two that stand clear read back.
#[test]
fn pockets_in_one_anothers_way_refuse_at_the_gate() {
    let wall = lofted([(1.0, 0.8, -1.0), (1.4, 1.12, 0.0), (1.0, 0.8, 1.2)]);
    let pocket = |y: (f64, f64), z: (f64, f64), from: f64| {
        let post = at_rest(&ts::brick((from, 3.0), y, z, tol()));
        File::of(&exported(&cut(&wall, &post)))
    };
    let wide = || pocket((-0.4, 0.4), (-0.3, 0.5), 0.8);
    for (what, other) in [
        ("inside", pocket((-0.15, 0.15), (-0.05, 0.25), 1.1)),
        ("across", pocket((0.15, 0.55), (-0.1, 0.3), 1.1)),
    ] {
        let both = wide().with_the_pocket_of(&other);
        let got = import_step(both.unstated().text(), &ImportOptions::default(), tol());
        assert!(
            matches!(got, Err(StepImportError::TierInvalid { .. })),
            "a pocket {what} another: {got:?}"
        );
    }
    let clear = pocket((0.5, 0.8), (-0.2, 0.2), 1.1);
    let both = wide().with_the_pocket_of(&clear);
    read(&both.unstated().text()).expect("two pockets that stand clear");
}

/// **A file that contradicts itself about the outer bound refuses**: the
/// ring stated outer where the geometry makes it interior, on the seamed
/// wall and beside a seamless wall's rims. Bounds that do not lie on the
/// spline wall they are stated on refuse saying so.
#[test]
fn a_ringed_wall_misstated_refuses_typed() {
    let native = cut(&pipe(), &sector((0.8, 1.2), (1.0, 1.5)));
    let text = exported(&native);
    // On a spline wall it does not lie on, of degree 2 by `n - 1`.
    let on_spline = |n: usize| {
        let mut spline = File::of(&text).unstated();
        let (_, _, surface) = spline.ringed();
        let net: Vec<String> = (0..3)
            .map(|i| {
                let row: Vec<String> = (0..n)
                    .map(|j| {
                        let z = [[0.0, 0.3, -0.2], [0.5, -0.4, 0.1], [0.0, 0.6, 0.2]][i][j % 3];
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
            "B_SPLINE_SURFACE_WITH_KNOTS('',2,{},({}),.UNSPECIFIED.,.F.,.F.,.F.,(3,3),({n},{n}),\
             (0.,1.),(0.,1.),.UNSPECIFIED.)",
            n - 1,
            net.join(",")
        ),
    );
        spline.text()
    };
    // The ring turned to run as the outer bound does, which is still stated.
    let mut same_way = File::of(&text);
    let (_, bounds, _) = same_way.ringed();
    same_way.rewrite(*bounds.last().unwrap(), ".T.", ".F.");
    // A cap's pocket with a corner on the axis its sphere is placed on.
    let ball = at_rest(&ts::ball_poled_z(1.0, Vec3::new(0.0, 0.0, 0.0), tol()));
    let below = at_rest(&ts::brick((-2.0, 2.0), (-2.0, 2.0), (-2.0, -0.5), tol()));
    let post = at_rest(&ts::brick((0.2, 0.5), (0.1, 0.4), (0.0, 2.0), tol()));
    let cap = cut(&at_rest(&cut(&ball, &below)), &post);
    let corner = Vec3::new(0.2, 0.1, 0.95_f64.sqrt());
    let on_corner = File::of(&exported(&cap))
        .seamless()
        .placed_on(Some(corner), corner.orthonormal_basis().0);
    // The same beside a rim, nearer it than the rim is sampled, the outer
    // bound stated: what the samples do not say is not asked.
    let beside = cut(&pipe(), &sector((0.8, 1.2), (0.05, 0.35)));
    let mut same_way_beside = File::of(&exported(&beside));
    let (_, bounds, _) = same_way_beside.ringed();
    same_way_beside.rewrite(*bounds.last().unwrap(), ".T.", ".F.");
    for (what, text, says) in [
        (
            "the ring turning as the outer bound does",
            same_way.text(),
            "a ring that turns the same way as the bound that would hold it",
        ),
        (
            "the ring turning as the outer bound does, beside a rim",
            same_way_beside.text(),
            "a ring that turns the same way as the bound that would hold it",
        ),
        (
            "a rim beside a ring through a pole",
            on_corner.text(),
            "beside one whose own winding is not read",
        ),
        (
            "the ring stated outer",
            File::of(&text).ring_outer().text(),
            "whose stated FACE_OUTER_BOUND is not the bound its own geometry makes outer",
        ),
        (
            "the ring stated outer beside two rims",
            File::of(&text).seamless().ring_outer().text(),
            "whose stated FACE_OUTER_BOUND is an interior ring and neither of its rims",
        ),
        ("bounds off their spline wall", on_spline(3), "BoundOnWall"),
        ("bounds off a wall of degree 5", on_spline(6), "BoundOnWall"),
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
/// Its marched edges are fitted within ε, and each body's volume is known to
/// its own pad.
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
        let along = Extrusion::straight(h, ExtrudeSide::Along);
        at_rest(&extrude(&profile, along, tol()).unwrap().body)
    };
    let run = SketchPlane::xy_at(Point3::new(0.0, 0.0, -0.040));
    let native = joined(
        &rod(run, 0.010, 0.080),
        &rod(SketchPlane::yz(), 0.006, 0.040),
    );
    let read = reads_back_counted("two crossing rods", &native, &exported(&native));
    holds_the_volume("two crossing rods", &read, &native);
}

/// **A donut and a ball a hair wider than its tube read back**: the ball's
/// centre stands off the tube's centre line, so the two share no circle of
/// the tube and every edge between them is marched. Red if the ball is held
/// to such a circle, whose reading the 3 ε leave undecided. At a finer ε
/// than 1e-9 the kernel's own union takes many minutes, and nothing is read.
#[test]
fn a_ball_across_a_donut_reads_back() {
    if tol().get().eps < 1e-9 {
        test_utils::vacuity::stood_down("a ball across a donut", "its union at a fine ε");
        return;
    }
    let circle = RawLoop::new([(
        Point2::new(1.25, 0.0),
        Segment::Arc(Arc2 {
            centre: Point2::new(1.0, 0.0),
            radius: 0.25,
            sweep: core::f64::consts::TAU,
        }),
    )]);
    let section = Profile::new(SketchPlane::xy(), vec![circle])
        .validate(tol())
        .unwrap();
    let axis = sweep::RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: geom_core::Vec2::new(0.0, 1.0),
    };
    let donut = sweep::revolve(&section, axis, Revolution::Full, tol()).unwrap();
    let wide = 0.25 + 3.0 * tol().eps();
    let ball = ts::ball_poled_z(wide, Vec3::new(0.6, 0.0, 0.0), tol());
    let native = joined(&at_rest(&donut.body), &at_rest(&ball));
    let back = read(&exported(&native)).unwrap();
    holds_the_volume("a ball across a donut", &back, &native);
}

/// A length of the crossing bodies below, in metres to their unit.
const CENTI: f64 = 0.01;

/// A rod about `y` of radius `r` and half length `h`, in centimetres.
fn rod_about_y(r: f64, h: f64) -> AtRestBody<f64> {
    let (r, h) = (r * CENTI, h * CENTI);
    turned_about_y(&[(0.0, -h), (r, -h), (r, h), (0.0, h)], Revolution::Full)
}

/// **Edges on a marched loop read back whichever way the loop is turned to
/// run with them**: a slotted rod crossing a thicker one, united with it and
/// bored from it, so that the slot parts each loop of the crossing into two
/// arcs, one of them across the loop's own start, and the two bodies run
/// each arc in opposite senses. Red if a foot on a loop is read in the
/// parameter of the spline it stores where the loop runs that spline back:
/// the cut then lands inside the edge.
///
/// At an ε below 1e-9 the marches of the kernel's own booleans take many
/// minutes, and nothing is read.
#[test]
fn a_split_marched_loop_reads_back_in_either_sense() {
    if tol().get().eps < 1e-9 {
        test_utils::vacuity::stood_down("two slotted rods", "their booleans at a fine ε");
        return;
    }
    let slot = at_rest(&ts::brick(
        (0.3 * CENTI, 0.7 * CENTI),
        (-3.0 * CENTI, 3.0 * CENTI),
        (-0.3 * CENTI, 0.3 * CENTI),
        tol(),
    ));
    let about = Vec3::new(1.0, 0.0, 0.0);
    let slot = rotated(&rotated(&slot, Vec3::new(0.0, 1.0, 0.0), 0.3), about, 1.3);
    let slotted = at_rest(&cut(&rotated(&rod_about_y(0.5, 2.5), about, 1.3), &slot));
    let thick = rod_about_y(1.0, 3.0);
    for (what, native) in [
        ("a slotted rod united", joined(&thick, &slotted)),
        ("a slotted rod bored", cut(&thick, &slotted)),
    ] {
        let text = exported(&native);
        let read = reads_back_counted(what, &native, &text);
        holds_the_volume(what, &read, &native);
    }
}

/// **A ball's zone reads back without its seam**: plain, bored, and with
/// one pocket. Red if the seam the re-mint adds runs from rim to rim the
/// long way, through both poles.
#[test]
fn a_ball_zone_without_a_seam_reads_back() {
    let ball = at_rest(&ts::ball_poled_z(1.0, Vec3::new(0.0, 0.0, 0.0), tol()));
    let wide = |z: (f64, f64)| at_rest(&ts::brick((-2.0, 2.0), (-2.0, 2.0), z, tol()));
    let cap = at_rest(&cut(&ball, &wide((-2.0, -0.5))));
    let zone = at_rest(&cut(&cap, &wide((0.7, 2.0))));
    let bar = |x: (f64, f64)| at_rest(&ts::brick(x, (0.1, 0.4), (0.1, 0.4), tol()));
    let plain = cut(&cap, &wide((0.7, 2.0)));
    let text = File::of(&exported(&plain)).ball_seamless();
    reads_back("a plain zone", &plain, &text.text());
    for (what, native) in [
        ("a bored zone", cut(&zone, &bar((-2.0, 2.0)))),
        ("a zone with one pocket", cut(&zone, &bar((0.5, 2.0)))),
    ] {
        reads_back_seamless(what, &native);
    }
}

/// **A ring all but the whole way round a wall leaves room for a seam**,
/// which the range of azimuth each of its edges sweeps is known well enough
/// to find: a pocket 5.8 rad wide.
#[test]
fn a_seam_finds_the_gap_a_wide_ring_leaves() {
    let wedge = turned_about_y(
        &[(0.8, 1.0), (1.2, 1.0), (1.2, 1.5), (0.8, 1.5)],
        Revolution::Partial(5.8),
    );
    let native = cut(&pipe(), &rotated(&wedge, Vec3::new(0.0, 1.0, 0.0), 0.24));
    reads_back_seamless("a pocket 5.8 rad wide", &native);
}

/// A body's volume read back within the two bodies' own pads.
fn holds_the_volume(what: &str, read: &Body<f64>, native: &Body<f64>) {
    let ((got, a), (want, b)) = (measured(read), measured(native));
    assert!(
        (got - want).abs() <= a + b,
        "{what}: volume {got} ± {a} against the native {want} ± {b}"
    );
}

/// **A pipe pocketed at its bend**: a ring in a torus wall whose ends are
/// the circles it shares with the straight legs' walls, tangent along them
/// ([`geom_brep::CurveKind::Leg`]). The tool turns about the bend's
/// own axis, so the ring is circles.
#[test]
fn a_pocketed_bend_of_a_pipe_reads_back() {
    let (ring, start) = (0.75, 0.5);
    let straight = sweep::PathLeg::Line { length: start };
    let bend = sweep::PathLeg::Turn {
        axis: sweep::RevolveAxis {
            origin: Point2::new(ring, 0.0),
            dir: geom_core::Vec2::new(0.0, 1.0),
        },
        angle: core::f64::consts::FRAC_PI_2,
    };
    // Split across the bend's plane, so one half wall holds the pocket.
    let section = profile::test_support::bulge_loop(vec![
        (Point2::new(0.0, 0.25), 1.0),
        (Point2::new(0.0, -0.25), 1.0),
    ]);
    let section = Profile::new(SketchPlane::xy(), vec![section])
        .validate(tol())
        .unwrap();
    let pipe = sweep::path_sweep(&section, &[straight, bend, straight], tol())
        .unwrap()
        .body;
    // The tool's middle at the bend's own, on its outer side.
    let tool = rotated(
        &sector((0.9, 1.1), (-0.05, 0.1)),
        Vec3::new(0.0, 1.0, 0.0),
        1.25 * core::f64::consts::PI - AT,
    );
    let to_bend = Affine3::translation(Vec3::new(ring, 0.0, start));
    let to_bend = geom_core::test_support::rigid(&to_bend, tol());
    let tool = at_rest(&topo::transform_rigid(&tool, &to_bend).unwrap());
    let native = cut(&pipe, &tool);
    assert!(volume(&native) < volume(&pipe) - 1e-3, "cuts the pipe");
    let text = exported(&native);
    reads_back("as exported", &native, &text);
    let unsaid = File::of(&text).unstated();
    reads_back("outer unsaid", &native, &unsaid.text());
}

/// **On a sphere the outer bound is no statement about the face**: a cap
/// with a pocket and a bored ball read back whichever bound is stated
/// outer, or none, on each axis the file places the sphere on. The cap's
/// two bounds nest in some of those charts and one winds in others; neither
/// of the ball's holds the other. Red if a stated ring contradicts there,
/// or an unstated face refuses for want of an outer bound.
#[test]
fn a_sphere_reads_back_whichever_bound_is_stated_outer() {
    let ball = at_rest(&ts::ball_poled_z(1.0, Vec3::new(0.0, 0.0, 0.0), tol()));
    let below = at_rest(&ts::brick((-2.0, 2.0), (-2.0, 2.0), (-2.0, 0.7), tol()));
    let post = at_rest(&ts::brick((0.1, 0.3), (0.1, 0.3), (0.8, 2.0), tol()));
    let bar = at_rest(&ts::brick((-2.0, 2.0), (0.1, 0.4), (0.1, 0.4), tol()));
    let pocketed = cut(&at_rest(&cut(&ball, &below)), &post);
    let axes = [
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(0.0, 0.6, 0.8),
        Vec3::new(-0.6, 0.0, 0.8),
        Vec3::new(2.0, 1.0, 2.0) / 3.0,
    ];
    let square = [Vec3::new(1.0, 0.0, 0.0)];
    for (name, native, axes) in [
        ("a pocketed cap", &pocketed, &axes[..]),
        ("a pocketed cap", &pocketed, &square),
        ("a bored ball", &cut(&ball, &bar), &axes),
    ] {
        let (text, want) = (exported(native), volume(native));
        for (&axis, stated) in axes
            .iter()
            .flat_map(|axis| [None, Some(0), Some(1)].map(|stated| (axis, stated)))
        {
            let toward = axis.orthonormal_basis().0;
            let mut file = File::of(&text).seamless().placed_on(Some(axis), toward);
            if let Some(k) = stated {
                let bound = file.ringed().1[k];
                file.rewrite(bound, "FACE_BOUND", "FACE_OUTER_BOUND");
            }
            let what = format!("{name} on {axis:?}, bound {stated:?} stated outer");
            let body = read(&file.text()).unwrap_or_else(|e| panic!("{what}: imports: {e}"));
            let got = volume(&body);
            assert!((got - want).abs() < 1e-9 * want, "{what}: {got} for {want}");
        }
    }
}

/// **A torus bounded by rings alone refuses as that**, whichever is stated
/// outer: the face goes round it both ways and the import adds it no seam.
#[test]
fn a_torus_bounded_by_rings_alone_refuses_for_its_seams() {
    let circle = RawLoop::new([(
        Point2::new(2.4, 0.0),
        Segment::Arc(Arc2 {
            centre: Point2::new(2.0, 0.0),
            radius: 0.4,
            sweep: core::f64::consts::TAU,
        }),
    )]);
    let section = Profile::new(SketchPlane::xy(), vec![circle])
        .validate(tol())
        .unwrap();
    let axis = sweep::RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: geom_core::Vec2::new(0.0, 1.0),
    };
    let whole = sweep::revolve(&section, axis, Revolution::Full, tol()).unwrap();
    let pocket = sector((2.2, 2.6), (0.05, 0.2));
    let other = rotated(&pocket, Vec3::new(0.0, 1.0, 0.0), 2.0);
    let one = cut(&at_rest(&whole.body), &pocket);
    let two = cut(&at_rest(&one), &other);
    for (native, stated) in [
        (&one, None),
        (&one, Some(0)),
        (&two, None),
        (&two, Some(0)),
        (&two, Some(1)),
    ] {
        let mut file = File::of(&exported(native)).unstated();
        let (face, bounds, _) = file.ringed();
        file.set_bounds(face, &bounds[1..]);
        if let Some(k) = stated {
            file.rewrite(bounds[1 + k], "FACE_BOUND", "FACE_OUTER_BOUND");
        }
        let refused = read(&file.text()).expect_err("no seam is added");
        assert!(
            refused.contains("goes round the torus both ways"),
            "ring {stated:?} stated outer: {refused}"
        );
    }
}
