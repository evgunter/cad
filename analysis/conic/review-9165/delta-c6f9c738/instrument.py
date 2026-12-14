p='crates/sweep/src/blend/surgery.rs'
s=open(p).read()
a='''        Curve3::Ellipse(ref e) => Some(e.position().distance_over(c, (ta, tb))),
        _ => carrier.as_circle().map(|k| k.arc_distance((ta, tb), c)),
    }
}
'''
assert a in s
b='''        Curve3::Ellipse(ref e) => {
            let (lo, hi) = e.position().distance_over(c, (ta, tb));
            #[allow(clippy::disallowed_methods)]
            let (d, major) = ((e.frame().origin() - c).norm(), geom::Conic::speed_hi(e));
            let (on, of) = ((d - major).max(T::zero()), d + major);
            review_log(&format!("PD near old {:e} new {:e} far old {:e} new {:e}", on.lo(), lo.lo(), of.hi(), hi.hi()), false, String::new);
            Some((lo, hi))
        }
        _ => carrier.as_circle().map(|k| k.arc_distance((ta, tb), c)),
    }
}

/// REVIEW instrumentation.
pub(super) fn review_log(line: &str, geometry: bool, geo: impl FnOnce() -> String) {
    use std::io::Write;
    let Ok(path) = std::env::var("REVIEW_LOG") else { return };
    let name = std::thread::current().name().unwrap_or("?").to_string();
    let mut text = format!("{line} @{name}\\n");
    if geometry {
        text += &format!("GEO {} @{name}\\n", geo());
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().append(true).create(true).open(path) {
        let _ = f.write_all(text.as_bytes());
    }
}

/// REVIEW: the base's piece_distance.
#[allow(clippy::disallowed_methods)]
pub(super) fn old_piece_distance<T: Decide + Bounds>(
    carrier: &Curve3<T>,
    (ta, tb): (T, T),
    c: Point3<T>,
) -> Option<(T, T)> {
    match *carrier {
        Curve3::Line(ref line) => Some((
            line.distance_within(c, (ta.min(tb), ta.max(tb))),
            (line.at(ta) - c).norm().max((line.at(tb) - c).norm()),
        )),
        Curve3::Ellipse(ref e) => {
            let (d, major) = ((e.frame().origin() - c).norm(), geom::Conic::speed_hi(e));
            Some(((d - major).max(T::zero()), d + major))
        }
        _ => carrier.as_circle().map(|k| k.arc_distance((ta, tb), c)),
    }
}
'''
open(p,'w').write(s.replace(a,b))
p='crates/sweep/src/blend/open/end_face.rs'
s=open(p).read()
for idx,(kind,expr,sign) in enumerate([('DEPTH','T::one() - {r}','+'),('OUTSIDE','{r} - T::one()','-')]):
    a='''                Some(k) => self.scaled_over(k, (ta, tb), center).%d,
                None => unreachable!("a circle or an ellipse is a conic"),
            },''' % (1-idx)
    b='''                Some(k) => {
                    let new = self.scaled_over(k, (ta, tb), center).%d;
                    let old = self.scaled(k.frame().origin() - center) %s k.speed_hi() / self.minor();
                    let (o, n) = ((self.minor() * (%s)).lo(), (self.minor() * (%s)).lo());
                    crate::blend::surgery::review_log(&format!("%s old {o:e} new {n:e}"), (o > 0.0) != (n > 0.0) || n < o - 1e-9, || format!("{carrier:?} win {:?} center {center:?} section {:?} {:?} {:?}", (ta.lo(), tb.lo()), self.conic().semi_axes(), self.conic().u_ref(), self.conic().v_ref()));
                    new
                }
                None => unreachable!("a circle or an ellipse is a conic"),
            },''' % (1-idx, sign, expr.format(r='old'), expr.format(r='new'), kind)
    assert a in s; s=s.replace(a,b)
a='''    match (a.0.conic(), b.0.conic()) {
        (Some(_), Some(_)) => rounds_apart(a, b),'''
b='''    {
        let new = match (a.0.conic(), b.0.conic()) {
            (Some(k), None) => conic_off_segment(k, a.1, b),
            (None, Some(k)) => conic_off_segment(k, b.1, a),
            _ => None,
        };
        if let Some(new) = new {
            let round = |c: &Curve3<T>| c.conic().map(|k| (k.frame().origin(), k.speed_hi(), k.speed_lo()));
            let about = |(o, outer, inner): (Point3<T>, T, T), (carrier, window): Piece<'_, T>| {
                let (near, far) = crate::blend::surgery::old_piece_distance(carrier, window, o)?;
                Some((near - outer).max(inner - far))
            };
            let old = match (round(a.0), round(b.0)) {
                (Some(ra), None) => about(ra, b),
                (None, Some(rb)) => about(rb, a),
                _ => None,
            };
            if let Some(old) = old {
                let (o, nn) = (old.lo(), new.lo());
                crate::blend::surgery::review_log(&format!("APART old {o:e} new {nn:e}"), (o > 0.0) != (nn > 0.0) || nn < o - 1e-9, || format!("A {:?} win {:?} B {:?} win {:?}", a.0, (a.1.0.lo(), a.1.1.lo()), b.0, (b.1.0.lo(), b.1.1.lo())));
            }
        }
    }
    match (a.0.conic(), b.0.conic()) {
        (Some(_), Some(_)) => rounds_apart(a, b),'''
assert a in s; s=s.replace(a,b)
open(p,'w').write(s)
