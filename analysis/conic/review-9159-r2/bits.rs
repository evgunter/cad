//! Bit dump: circles, centre-held and vertex-anchored ellipses. Built on
//! base and head with SEMI_DIAM substituted; outputs diffed.
use geom::{Circle, Conic, Ellipse, Frame};
use geom_core::{Point3, Size, Vec3};
use std::fmt::Write;

fn dump<C: Conic<f64>>(o: &mut String, tag: &str, c: &C, vertex_anchored: bool) {
    let thetas = [-7.0, -3.1, -1.5707963267948966, -0.4, -1e-9, 0.0, 3e-12, 0.3, 1.1, 2.4, 3.14159, 5.0, 6.9];
    let sd = c.SEMI_DIAM();
    writeln!(o, "{tag} sd {:?} centre {:?} ax {:?}", sd, c.center(), c.semi_axes()).unwrap();
    let mf = c.major_frame();
    writeln!(o, "{tag} mf {:?} {:?} {:?} {:?}", mf.major, mf.minor, mf.major_dir, mf.phase).unwrap();
    let ns = [Vec3::new(0.3, -0.2, 0.9), Vec3::new(1.0, 0.0, 0.0), Vec3::new(1e-8, 1.0, 2.0)];
    let origins = [Point3::new(0.0, 0.0, 0.0), Point3::new(5.0, -3.0, 1e3)];
    let pos = c.position();
    for n in ns {
        writeln!(o, "{tag} along {:?}", c.along(n)).unwrap();
        for org in origins {
            for poly in [pos.height(org, n), pos.squared_distance(org, None), pos.squared_distance(org, Some(geom_core::UnitVec3::exact_z())), pos.squared_distance(org, Some(c.axis_unit()))] {
                write!(o, "{tag} poly deg {} terms {:?} sup {:?} noise {:?} fb {:?} rot {:?}", poly.degree(), poly.terms(), poly.sup(), poly.noise(), poly.fourth_bound(), poly.range_over_turn()).unwrap();
                for t in [-1.0, 0.0, 0.7, 2.5] {
                    let j = poly.jet_at(t);
                    write!(o, " j{t} {:?}", j.map(|r| (r.value, r.error))).unwrap();
                    write!(o, " h {:?}", poly.half_angle_about(t)).unwrap();
                }
                write!(o, " r {:?} {:?}", poly.range_over((-0.3, 1.2)), poly.derivative_over(2, (-0.3, 1.2))).unwrap();
                let (rest, x, y) = poly.split_second();
                writeln!(o, " split {:?} {:?} {:?} {:?}", x, y, rest.terms(), rest.noise()).unwrap();
            }
        }
    }
    for t in thetas {
        let p = c.point_at(t);
        let d = c.derivative_at(t);
        let dd = c.second_derivative_at(t);
        let rp = c.running_point(t);
        let az = c.azimuth(p).near(0.3);
        let az2 = c.azimuth(p + Vec3::new(0.25, -0.5, 0.125)).near(-2.0);
        let line = format!("{tag} t {t} p {:?} d {:?} dd {:?} rp {:?} az {:?} {:?} sp {:?} so {:?} pin {:?}",
            p, d, dd, rp.map(|r| (r.value, r.error)), az, az2, c.speed_at(t), c.speed_over((t, t + 0.3)), c.param_in(p, (t - 1.0, t + 1.0)));
        // on vertex-anchored ellipses only the evaluator rows are claimed: tag them
        let _ = vertex_anchored;
        writeln!(o, "{line}").unwrap();
    }
}

fn main() {
    let mut o = String::new();
    let centres = [Point3::new(0.0, 0.0, 0.0), Point3::new(3.5, -1.0, 2.0), Point3::new(1e9, 3e8, -7e8), Point3::new(-4e5, 1e-3, 2e6)];
    let normals = [Vec3::new(0.0, 0.0, 1.0), Vec3::new(2.0, 2.0, 1.0), Vec3::new(1e-7, 1.0, 1e-9), Vec3::new(-0.3, 0.8, 0.52)];
    let towards = [Vec3::new(1.0, 0.0, 0.0), Vec3::new(1.0, -2.0, 2.0), Vec3::new(0.3, 0.1, -0.7)];
    let sizes = [1e-2, 1.0, 37.0, 1e3, 1e6, 1e9];
    let ratios = [1.0, 0.37, 1e-3, 3.7];
    let mut k = 0;
    for c in centres { for n in normals { for tw in towards {
        let f = Frame::new(c, n, tw);
        for a in sizes {
            k += 1;
            let ci = Circle::new(f, Size::fixture(a));
            dump(&mut o, &format!("C{k}"), &ci, false);
            for s in [0.3, 1.4, 2.9, -1.5] {
                let _ = s;
            }
            for r in ratios {
                let b = a * r;
                let e = Ellipse::new(f, Size::fixture(a), Size::fixture(b));
                dump(&mut o, &format!("E{k}r{r}"), &e, false);
                for s in [0.3, 1.4, 2.9, -1.5, 4.6] {
                    writeln!(o, "E{k}r{r} seam {s} {:?}", e.seamed_near(s)).unwrap();
                    writeln!(o, "E{k}r{r} toward {s} {:?}", e.seamed_toward(s.cos(), s.sin())).unwrap();
                }
                writeln!(o, "E{k}r{r} q {:?} {:?}", e.quarter_turned_where(1.0), e.restatements()).unwrap();
                let v = Ellipse::anchored(c, n, tw, Size::fixture(a), Size::fixture(b));
                dump(&mut o, &format!("V{k}r{r}"), &v, true);
            }
        }
    }}}
    print!("{o}");
}
