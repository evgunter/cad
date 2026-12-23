//! **The door meter's census** (feature `door-tier3-meter`): the full
//! tier-3′ census over one result against that result's own contact
//! records, and a dump of each body it refuses.
//!
//! The door does not run this census. Its finish confirms the records it
//! holds and searches for no other meeting
//! ([`crate::AtRestBody`]'s gate), so what it would refuse if it did is
//! read here, off the caller's logs ([`geom_core::k_stats::trial`]), and
//! changes no result.

use std::fmt::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};

use geom_core::{Band, Bounds, Decide, Point3, Tol};

use crate::body::Body;
use crate::boolean::ContactRecords;
use crate::props::AtRestPolicy;
use crate::validate::ValidationError;

/// The samples taken along each edge of a dumped body.
const EDGE_SAMPLES: u32 = 32;

/// What the census says of one result.
pub(super) enum CensusReading {
    /// No finding.
    Clean,
    /// Its findings, and the body they are about as one JSON object.
    Refused {
        /// Each finding's `Debug`, in the census's order.
        findings: Vec<String>,
        /// [`dump`].
        body: String,
    },
    /// The census panicked.
    Panicked,
}

/// The census over `body` against `contacts`, with the lanes
/// [`crate::validate_pseudomanifold`] hands it: this scalar's own.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: reaches census::census_and_certify;
// the brackets read here go to a dump, never to a verdict
pub(super) fn read<T: Decide + Bounds + AtRestPolicy>(
    body: &Body<T>,
    contacts: &ContactRecords,
    tol: Tol,
) -> CensusReading {
    let run = || {
        let band = match Band::linear(tol) {
            Ok(band) => band,
            Err(error) => return vec![ValidationError::Band { error }],
        };
        crate::census::census_and_certify(body, contacts, band, tol, T::region_lane())
    };
    let errors =
        geom_core::k_stats::trial(&[0x6465_7465_7233], || catch_unwind(AssertUnwindSafe(run)));
    match errors {
        Err(_) => CensusReading::Panicked,
        Ok(errors) if errors.is_empty() => CensusReading::Clean,
        Ok(errors) => CensusReading::Refused {
            findings: errors.iter().map(|e| format!("{e:?}")).collect(),
            body: dump(body, contacts),
        },
    }
}

/// `text` as a JSON string.
pub(super) fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if u32::from(c) < 0x20 => out.push(' '),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// `items` as a JSON array.
pub(super) fn array(items: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", items.into_iter().collect::<Vec<_>>().join(","))
}

/// A `Debug` rendering as a JSON string.
fn name(x: impl core::fmt::Debug) -> String {
    quoted(&format!("{x:?}"))
}

/// The bracket's midpoint, or `null`.
fn number<T: Bounds>(x: T) -> String {
    let (lo, hi) = (x.lo(), x.hi());
    let mid = if lo == hi { lo } else { lo + (hi - lo) / 2.0 };
    if mid.is_finite() {
        format!("{mid:e}")
    } else {
        "null".to_string()
    }
}

/// A point's three numbers.
fn point<T: Bounds>(p: Point3<T>) -> String {
    array([number(p.x), number(p.y), number(p.z)])
}

/// The body as one JSON object: its faces (solid, shell, surface, sense,
/// loops of half-edges), its edges (carrier, interval, samples), its
/// vertices (point key, place) and its contact records.
fn dump<T: Bounds + AtRestPolicy>(body: &Body<T>, contacts: &ContactRecords) -> String {
    let faces = body.faces().map(|(key, face)| {
        let slot = body.surface_slot(face.surface);
        let kind = slot
            .and_then(|slot| slot.described().ok())
            .map(geom::Surface::kind);
        // The body passed the finish, so its links hold and the checked
        // walk reads it whole.
        let loops = body.face(key).into_iter().flat_map(|view| {
            view.cycles().map(|(_, cycle)| {
                array(cycle.into_iter().filter_map(|he| {
                    let half = body.get_half_edge(he)?;
                    Some(array([name(half.edge), name(half.start)]))
                }))
            })
        });
        format!(
            "{{\"key\":{},\"solid\":{},\"shell\":{},\"kind\":{},\"sense\":{},\"surface\":{},\
             \"surface_key\":{},\"loops\":{}}}",
            name(key),
            name(body.solid_of_face(key)),
            name(face.shell),
            name(kind),
            name(face.sense),
            name(slot),
            name(face.surface),
            array(loops),
        )
    });
    let edges = body.edges().map(|(key, _)| {
        let curve = body.edge(key).and_then(|e| e.certified());
        let samples = curve.map_or_else(
            || "[]".to_string(),
            |c| {
                let (t0, t1) = c.params();
                array((0..=EDGE_SAMPLES).map(|k| {
                    let s = T::from_f64(f64::from(k) / f64::from(EDGE_SAMPLES));
                    point(c.carrier().eval(t0 + (t1 - t0) * s))
                }))
            },
        );
        format!(
            "{{\"key\":{},\"kind\":{},\"ends\":{},\"carrier\":{},\"params\":{},\"samples\":{}}}",
            name(key),
            name(curve.map(|c| c.carrier().kind())),
            array(
                body.edge_vertices(key)
                    .into_iter()
                    .flat_map(|(a, b)| [name(a), name(b)])
            ),
            name(curve.map(|c| c.carrier())),
            array(curve.into_iter().flat_map(|c| {
                let (t0, t1) = c.params();
                [number(t0), number(t1)]
            })),
            samples,
        )
    });
    let vertices = body.vertices().map(|(key, vertex)| {
        let place = body
            .get_point(vertex.point)
            .map_or_else(|| "null".to_string(), |p| point(*p));
        format!(
            "{{\"key\":{},\"point\":{},\"at\":{place}}}",
            name(key),
            name(vertex.point),
        )
    });
    let records = contacts
        .rows()
        .iter()
        .map(|row| array(row.cells().iter().map(name)));
    let mut out = String::from("{");
    let _ = write!(
        out,
        "\"faces\":{},\"edges\":{},\"vertices\":{},\"records\":{}}}",
        array(faces),
        array(edges),
        array(vertices),
        array(records),
    );
    out
}
