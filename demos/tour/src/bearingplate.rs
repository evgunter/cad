//! **A bearing plate for a bought bracket**: a part that somebody else
//! drew, imported from its STEP file, measured, drilled, and fitted
//! with a part of ours.
//!
//! The bought part is a NEMA 17 motor bracket (build123d's example,
//! Apache-2.0: the attribution is in `demos/README.md`). Here it holds
//! no motor but the far end of a lead screw, so it needs a plate that
//! bolts onto the motor's own pattern and carries a 608 bearing. A
//! spigot in the bracket's pilot bore centres the plate, and the two
//! are drilled together for a pair of dowels.
//!
//! **What must match the bracket is read off the bracket**
//! ([`Flange`]): the mounting face, the pilot bore, the four screw
//! holes, the flange's thickness and its half width. The scene writes
//! only its own choices.
//!
//! **The numbers are held to the drawing**: the published motor
//! pattern ([`NEMA17_PITCH`]) and closed forms over the bracket's
//! nominal millimetres ([`flange_drilled_away`], [`plate_volume`]),
//! none of them computed from a reading.
//!
//! The kernel's bodies are used directly, because a document cannot
//! hold an imported one
//! (`work/export/a-document-cannot-hold-an-imported-body.md`). The
//! scene is at `f64`, the scalar a STEP file imports at.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, SQRT_2};

use pncad::authoring::{p2, polygon, validated};
use pncad::geom_brep::{CarrierDesc, PlaneDesc};
use pncad::geom_core::{Band, Point3, RigidMotion, Tol, Vec3};
use pncad::prelude::{ConstructedLoop, circle};
use pncad::profile::SketchPlane;
use pncad::step_import::{StepImport, import_step};
use pncad::sweep::{ExtrudeSide, Extrusion, extrude};
use pncad::topo::clearance::{BoundVerdict, Budgets, ClearanceBound, Side, Sweep, Which};
use pncad::topo::face_normal::{face_carrier_desc, face_plane};
use pncad::topo::query::{all_faces, edges_between};
use pncad::topo::{AtRestBody, BooleanError, BooleanResult, Isometry};

use crate::booleans::{finished, try_intersect, try_subtract, try_union};
use crate::scalar::axis_frame;
use crate::{SceneBody, TourStop, View};

/// A millimetre (m).
pub const MM: f64 = 1e-3;

/// The published NEMA 17 hole pattern: a square of this pitch (m).
pub const NEMA17_PITCH: f64 = 31.0 * MM;

/// The 608 bearing's outside diameter and width (m).
const BEARING_OD: f64 = 22.0 * MM;
const BEARING_W: f64 = 7.0 * MM;

/// The bore behind the bearing (m): it clears the inner ring, and
/// leaves the outer ring a shoulder.
const SHAFT_R: f64 = 7.0 * MM;

/// The plate's thickness in front of the flange (m).
const PLATE_T: f64 = 6.0 * MM;

/// How far the spigot is under the pilot bore, all round (m).
pub const SPIGOT_GAP: f64 = 0.1 * MM;

/// The dowels' radius (m).
const DOWEL_R: f64 = 1.0 * MM;

/// An M3 screw's shank radius (m).
const M3_R: f64 = 1.5 * MM;

/// The bought bracket, as its file states it.
pub fn bracket(tol: Tol) -> AtRestBody<f64> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../crates/step-import/tests/fixtures/wild/occ-oss/b123d_nema17_bracket.step"
    );
    let file = std::fs::read(path).unwrap_or_else(|e| panic!("reading {path}: {e}"));
    match import_step(file, &Default::default(), tol) {
        Ok(StepImport::Solid { body, .. }) => body,
        Ok(_) => panic!("the bracket's file holds no solid"),
        Err(e) => panic!("the bracket does not import: {e}"),
    }
}

/// A round hole: a point on its axis, and its radius.
#[derive(Clone, Copy, Debug)]
pub struct Hole {
    pub at: Point3<f64>,
    pub radius: f64,
}

/// What our plate needs to know of the bracket's motor flange.
#[derive(Debug)]
pub struct Flange {
    /// On the pilot's axis, in the mounting face. `w` is out of the
    /// face, away from the bracket, and `u` runs along one side of the
    /// screw pattern.
    pub frame: RigidMotion<f64>,
    pub pilot: Hole,
    pub screws: [Hole; 4],
    pub thickness: f64,
    /// From the pilot's axis to the nearest side of the flange.
    pub half_width: f64,
}

impl Flange {
    /// Reads the flange off the bracket.
    // No face of an imported body has a name, and the selectors read a
    // document, so the scene finds the flange by its shape
    // (`work/export/a-document-cannot-hold-an-imported-body.md`).
    pub fn read(body: &AtRestBody<f64>, tol: Tol) -> Self {
        // The faces beside `face` that are planes, and those that are
        // bores: a cylinder whose outward normal is toward its axis.
        let beside = |face| {
            all_faces(body)
                .into_iter()
                .filter(move |&g| edges_between(body, face, g).is_some_and(|e| !e.is_empty()))
        };
        let planes = |face| beside(face).filter_map(|g| face_plane(body, g));
        let bores = |face| -> Vec<(_, Hole)> {
            beside(face)
                .filter_map(|g| match face_carrier_desc(body, g)? {
                    CarrierDesc::Cylinder {
                        origin,
                        radius,
                        outward: false,
                        ..
                    } => Some((g, Hole { at: origin, radius })),
                    _ => None,
                })
                .collect()
        };

        // The mounting face has the four screw holes and the pilot in
        // it, and is the one of the flange's two sides that the foot
        // does not stand on: the bracket is all behind it.
        let behind = |plane: &PlaneDesc<f64>| {
            body.points()
                .all(|(_, p)| (*p - plane.origin).dot(plane.normal) <= tol.eps())
        };
        let (mount, plane) = all_faces(body)
            .into_iter()
            .filter_map(|f| Some((f, face_plane(body, f)?)))
            .find(|(f, plane)| bores(*f).len() == 5 && behind(plane))
            .expect("the bracket has a motor flange");

        let mut holes = bores(mount);
        holes.sort_by(|(_, a), (_, b)| a.radius.total_cmp(&b.radius));
        let (pilot_wall, pilot) = holes.pop().expect("five holes");
        let screws: [Hole; 4] = holes
            .into_iter()
            .map(|(_, h)| h)
            .collect::<Vec<_>>()
            .try_into()
            .expect("four screw holes");

        let normal = plane.normal;
        let centre = pilot.at - normal * (pilot.at - plane.origin).dot(normal);
        let neighbour = screws[1..]
            .iter()
            .min_by(|a, b| {
                let far = |h: &Hole| across(h.at - screws[0].at, normal);
                far(a).total_cmp(&far(b))
            })
            .expect("three more screws");
        Self {
            frame: axis_frame(centre, normal, neighbour.at - screws[0].at, tol),
            pilot,
            screws,
            thickness: planes(pilot_wall)
                .map(|p| (centre - p.origin).dot(normal))
                .fold(0.0, f64::max),
            half_width: planes(mount)
                .map(|p| (p.origin - centre).dot(p.normal))
                .fold(f64::INFINITY, f64::min),
        }
    }

    /// A world point in the mounting face's own coordinates.
    pub fn uv(&self, p: Point3<f64>) -> (f64, f64) {
        let d = p - self.frame.origin();
        (d.dot(self.frame.u().get()), d.dot(self.frame.v().get()))
    }

    /// Where the two dowels go: on the pilot's centre line, midway
    /// between its rim and the plate's edge.
    pub fn dowels(&self) -> [(f64, f64); 2] {
        let out = f64::midpoint(self.pilot.radius, self.half_width);
        [(0.0, out), (0.0, -out)]
    }

    /// `loops`, drawn on the mounting face and stood `start` in front
    /// of it, extruded `depth` further out (negative: back into the
    /// bracket).
    fn extruded(
        &self,
        loops: Vec<ConstructedLoop<f64>>,
        start: f64,
        depth: f64,
        tol: Tol,
    ) -> AtRestBody<f64> {
        let out = self.frame.w().get() * start;
        let plane = SketchPlane::from_frame(self.frame.translated(out).expect("a finite step"));
        let profile = validated(plane, loops, tol).expect("the section validates");
        let side = if depth > 0.0 {
            ExtrudeSide::Along
        } else {
            ExtrudeSide::Against
        };
        let body = extrude(&profile, Extrusion::straight(depth.abs(), side), tol)
            .expect("the section extrudes")
            .body;
        finished("our part", body, tol)
    }

    /// A pin or a drill of radius `r` at `(u, v)`, right through the
    /// plate and the flange.
    pub fn pin(&self, (u, v): (f64, f64), r: f64, tol: Tol) -> AtRestBody<f64> {
        let past = 2.0 * MM;
        let length = PLATE_T + self.thickness + 2.0 * past;
        self.extruded(vec![disc((u, v), r, tol)], PLATE_T + past, -length, tol)
    }
}

/// A distance square to `normal`.
fn across(d: Vec3<f64>, normal: Vec3<f64>) -> f64 {
    d.cross(normal).norm()
}

fn disc((u, v): (f64, f64), r: f64, tol: Tol) -> ConstructedLoop<f64> {
    circle(p2(u, v), r, tol).expect("a round section").into()
}

fn body_of(what: &str, result: Result<BooleanResult<f64>, BooleanError>) -> AtRestBody<f64> {
    match result {
        Ok(BooleanResult::Body(b)) => b.body,
        Ok(BooleanResult::Empty) => panic!("{what}: nothing is left"),
        Err(e) => panic!("{what}: {e}"),
    }
}

/// The bearing plate, before the dowels are drilled.
pub fn bearing_plate(flange: &Flange, tol: Tol) -> AtRestBody<f64> {
    let h = flange.half_width;
    let mut section =
        vec![polygon(&[(-h, -h), (h, -h), (h, h), (-h, h)], tol).expect("the plate's outline")];
    section.extend(
        flange
            .screws
            .iter()
            .map(|s| disc(flange.uv(s.at), s.radius, tol)),
    );
    let plate = flange.extruded(section, 0.0, PLATE_T, tol);

    let axis = (0.0, 0.0);
    let spigot = disc(axis, flange.pilot.radius - SPIGOT_GAP, tol);
    let spigot = flange.extruded(vec![spigot], 0.0, -flange.thickness, tol);
    let pocket = disc(axis, BEARING_OD / 2.0, tol);
    let pocket = flange.extruded(vec![pocket], PLATE_T, -BEARING_W, tol);

    let plate = body_of("plate + spigot", try_union(&plate, &spigot, tol));
    let plate = body_of("bearing pocket", try_subtract(&plate, &pocket, tol));
    body_of(
        "shaft bore",
        try_subtract(&plate, &flange.pin(axis, SHAFT_R, tol), tol),
    )
}

/// What the two dowel holes take out of the flange (m³): `2πr²t`, the
/// drawing's flange 3 mm thick.
pub fn flange_drilled_away() -> f64 {
    2.0 * PI * DOWEL_R.powi(2) * 3.0 * MM
}

/// The drilled plate's volume (m³), over the drawing's nominal sizes: a
/// flange 41 mm wide and 3 mm thick, a 32 mm pilot, 3.3 mm screw holes.
pub fn plate_volume() -> f64 {
    let disc = |r: f64| PI * r * r;
    let screws_and_dowels = 4.0 * disc(1.65 * MM) + 2.0 * disc(DOWEL_R);
    let plate = ((41.0 * MM).powi(2) - screws_and_dowels) * PLATE_T;
    let spigot = disc(16.0 * MM - SPIGOT_GAP) * 3.0 * MM;
    let behind_the_bearing = PLATE_T + 3.0 * MM - BEARING_W;
    plate + spigot - disc(BEARING_OD / 2.0) * BEARING_W - disc(SHAFT_R) * behind_the_bearing
}

/// A finished body's volume (m³).
pub fn volume(body: &AtRestBody<f64>, tol: Tol) -> f64 {
    pncad::topo::mass_properties(body, tol, crate::printed())
        .expect("the body measures")
        .enclosure
        .volume
}

/// Whether two parts share no material. Parts that only touch do not.
pub fn apart(a: &AtRestBody<f64>, b: &AtRestBody<f64>, tol: Tol) -> bool {
    match try_intersect(a, b, tol) {
        Ok(BooleanResult::Empty) => true,
        Ok(BooleanResult::Body(_)) => false,
        Err(e) => panic!("the interference check refuses: {e}"),
    }
}

/// The round walls of `body` of radius `r`.
fn walls(body: &AtRestBody<f64>, r: f64, tol: Tol) -> Side<'_, f64> {
    let of_radius = |f: &_| match face_carrier_desc(body, *f) {
        Some(CarrierDesc::Cylinder { radius, .. }) => (radius - r).abs() <= tol.eps(),
        _ => false,
    };
    let faces: Vec<_> = all_faces(body).into_iter().filter(of_radius).collect();
    assert!(!faces.is_empty(), "no wall of radius {r}");
    Side { body, faces }
}

/// Whether the pilot bore's wall in `bracket` and the spigot's in
/// `plate` are certified at least `gap` apart.
// A document asks this as one clearance assertion. Between two bodies
// it takes the engine's own sweep: windows, budgets and a verifier
// (`work/clear/two-bodies-outside-a-document-have-no-clearance-door.md`).
pub fn spigot_clears(
    bracket: &AtRestBody<f64>,
    plate: &AtRestBody<f64>,
    pilot: f64,
    gap: f64,
    tol: Tol,
) -> bool {
    let band = Band::linear(tol).expect("the run's tolerance forms a band");
    let (bore, spigot) = (
        walls(bracket, pilot, tol),
        walls(plate, pilot - SPIGOT_GAP, tol),
    );
    let sweep = Sweep {
        bound: ClearanceBound::at_least(gap),
        band,
        budgets: Budgets::MIN_SEPARATION,
    };
    let report = sweep.run(
        &bore.windows(Which::First).expect("a cylinder has a window"),
        &spigot
            .windows(Which::Second)
            .expect("a cylinder has a window"),
        false,
        |_| Err::<(), _>("no witness is asked for".to_owned()),
    );
    matches!(report.verdict, BoundVerdict::Holds)
}

/// The bracket and the plate as they bolt together, drilled for their
/// dowels.
pub struct Fitted {
    pub flange: Flange,
    pub bought: AtRestBody<f64>,
    pub bracket: AtRestBody<f64>,
    pub plate: AtRestBody<f64>,
}

/// Imports the bracket, makes the plate for it, and drills the two
/// together.
pub fn build(tol: Tol) -> Fitted {
    let bought = bracket(tol);
    let flange = Flange::read(&bought, tol);
    let (mut bracket, mut plate) = (bought.clone(), bearing_plate(&flange, tol));
    for at in flange.dowels() {
        let drill = flange.pin(at, DOWEL_R, tol);
        bracket = body_of(
            "a dowel hole in the bracket",
            try_subtract(&bracket, &drill, tol),
        );
        plate = body_of(
            "a dowel hole in the plate",
            try_subtract(&plate, &drill, tol),
        );
    }
    Fitted {
        flange,
        bought,
        bracket,
        plate,
    }
}

/// The stop: the fit checked, and then the plate drawn off the flange.
pub fn stop(tol: Tol) -> TourStop {
    let fit = build(tol);
    let flange = &fit.flange;
    let close = |what: &str, got: f64, want: f64, within: f64| {
        assert!(
            (got - want).abs() <= within,
            "{what}: {got:e}, not {want:e}"
        );
    };

    // The pattern as it is published: from any screw, two at the pitch
    // and one across the diagonal.
    let mut pitch = 0.0;
    for s in &flange.screws {
        let mut far: Vec<f64> = flange
            .screws
            .iter()
            .map(|t| across(t.at - s.at, flange.frame.w().get()))
            .collect();
        far.sort_by(f64::total_cmp);
        for (got, want) in far.iter().zip([0.0, 1.0, 1.0, SQRT_2]) {
            close("a screw's distance", *got, want * NEMA17_PITCH, 1e-9);
        }
        pitch = far[1];
    }

    // A cubic micron in volumes of cubic millimetres.
    let cubic_micron = 1e-18;
    let drilled = volume(&fit.bought, tol) - volume(&fit.bracket, tol);
    close(
        "the dowel holes",
        drilled,
        flange_drilled_away(),
        cubic_micron,
    );
    let plate = volume(&fit.plate, tol);
    close("the plate", plate, plate_volume(), cubic_micron);

    // The fit: the parts share no material, neither do the screws and
    // either part, and the spigot has its gap.
    assert!(
        apart(&fit.bracket, &fit.plate, tol),
        "the plate fouls the bracket"
    );
    for s in &flange.screws {
        let screw = flange.pin(flange.uv(s.at), M3_R, tol);
        assert!(
            apart(&screw, &fit.bracket, tol) && apart(&screw, &fit.plate, tol),
            "a screw does not pass"
        );
    }
    let clears = |gap| spigot_clears(&fit.bracket, &fit.plate, flange.pilot.radius, gap, tol);
    assert!(clears(0.99 * SPIGOT_GAP), "the spigot binds in the pilot");

    // Exploded: the plate drawn off along the flange's normal.
    let off =
        RigidMotion::translation(flange.frame.w().get() * (22.0 * MM)).expect("a finite move");
    let plate_off = fit
        .plate
        .moved_by(&Isometry::Proper(off), tol)
        .expect("the plate moves");
    let note = format!(
        "read off the file: a {:.1} mm pilot, four {:.1} mm holes {:.3} mm apart, a flange \
         {:.1} mm thick; the dowel holes took {:.4} mm³ out of it (2πr²t), and the plate is \
         {:.4} mm³; bracket, plate and screws share no material, and the spigot clears the \
         pilot by its {:.1} mm",
        2.0 * flange.pilot.radius / MM,
        2.0 * flange.screws[0].radius / MM,
        pitch / MM,
        flange.thickness / MM,
        drilled / MM.powi(3),
        plate / MM.powi(3),
        SPIGOT_GAP / MM,
    );
    TourStop {
        name: "bearingplate",
        caption: "bearing plate on a bought bracket (imported STEP)".to_string(),
        montage: true,
        story: "a NEMA 17 bracket somebody else drew, imported from STEP, drilled, and fitted \
                with a bearing plate made to its measurements",
        ops: "import_step; read the flange; extrude + union + subtract a plate to match; one \
              drill through both; intersect to check the fit",
        delta: 5e-5,
        note: Some(note),
        view: View {
            elev: 24.0,
            azim: -130.0,
            up: 'z',
        },
        bodies: vec![
            SceneBody::finished("bearingplate_bracket", [0.78, 0.58, 0.34], fit.bracket),
            SceneBody::finished("bearingplate_plate", [0.42, 0.58, 0.74], plate_off),
        ],
    }
}
