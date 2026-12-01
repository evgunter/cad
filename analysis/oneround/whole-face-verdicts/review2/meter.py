# The second review's meter: one line per `normal_alignment` reading and per
# face-pair ladder reading, appended to $R2_METER. Applied alike to the base
# and the head worktree (the patch touches geom-brep only, which the unit
# does not).  usage: meter.py <worktree>
import sys
w = sys.argv[1]
p = f'{w}/crates/geom-brep/src/enters.rs'
s = open(p).read()
a = """    let sine = Margin::levered(outward_normal.vec().cross(dir).norm(), arm);
    Ok(
        match crate::dihedral::decide_magnitude_reported(name, sine, band)? {
            (Magnitude::Positive, margin) => NormalAlignment::Oblique(margin),
            (Magnitude::Zero, margin) => NormalAlignment::Parallel(ParallelNormal {
                dir,
                outward_normal,
                arm,
                band,
                margin,
            }),
        },
    )
}
"""
assert a in s
b = """    let sine = Margin::levered(outward_normal.vec().cross(dir).norm(), arm);
    let out = crate::dihedral::decide_magnitude_reported(name, sine, band).map(|read| match read {
        (Magnitude::Positive, margin) => NormalAlignment::Oblique(margin),
        (Magnitude::Zero, margin) => NormalAlignment::Parallel(ParallelNormal {
            dir,
            outward_normal,
            arm,
            band,
            margin,
        }),
    });
    r2_meter(|| {
        format!(
            "ALIGN\\t{name}\\t{}\\t{:e}\\t{:?}\\t{:?}\\t{:?}\\t{}\\n",
            std::any::type_name::<T>(),
            band.zero(),
            dir,
            outward_normal.vec(),
            arm.length(),
            match &out {
                Ok(NormalAlignment::Oblique(_)) => "Oblique",
                Ok(NormalAlignment::Parallel(_)) => "Parallel",
                Err(_) => "Refused",
            }
        )
    });
    out
}

/// METER (the second review's, not product code): appends a line to the
/// file `R2_METER` names.
pub(crate) fn r2_meter(line: impl FnOnce() -> String) {
    use std::io::Write;
    let Some(path) = std::env::var_os("R2_METER") else {
        return;
    };
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = f.write_all(line().as_bytes());
    }
}
"""
open(p, 'w').write(s.replace(a, b))
p = f'{w}/crates/geom-brep/src/carrier_eq.rs'
s = open(p).read()
a = """) -> Result<PairDoorReading, CarrierEqError> {
    match ladder_reading(c1, c2, extent, band)? {
        PairDoorReading::Verdict(CarrierVerdict::One { relation, margin }) => {"""
assert a in s
b = """) -> Result<PairDoorReading, CarrierEqError> {
    let out = pair_door_reading_unmetered(c1, c2, extent, band);
    crate::enters::r2_meter(|| {
        format!(
            "PAIR\\t{}\\t{:e}\\t{:?}\\t{:?}\\t{:?}\\t{:?}\\n",
            std::any::type_name::<T>(),
            band.zero(),
            c1,
            c2,
            extent,
            out
        )
    });
    out
}

/// [`pair_door_reading`], unmetered.
fn pair_door_reading_unmetered<T: Decide>(
    c1: &CarrierDesc<T>,
    c2: &CarrierDesc<T>,
    extent: &ConsumedExtent<T>,
    band: Band,
) -> Result<PairDoorReading, CarrierEqError> {
    match ladder_reading(c1, c2, extent, band)? {
        PairDoorReading::Verdict(CarrierVerdict::One { relation, margin }) => {"""
open(p, 'w').write(s.replace(a, b))
print("metered", w)
