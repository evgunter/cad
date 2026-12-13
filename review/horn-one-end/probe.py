import sys,re
path=sys.argv[1]
s=open(path).read()
a=s.index("    fn plane_horn(order: [u64; 2], parting: f64)")
b=s.index("    /// A plane horn at the far end `V′` of a short line")
fn=s[a:b]
fn=fn.replace("fn plane_horn(order: [u64; 2], parting: f64)","#[allow(clippy::too_many_arguments)]\n    fn plane_horn_probe(order: [u64; 2], parting: f64, bend: f64, nz: f64, sense: bool, cu: (f64, f64), cv: (f64, f64))")
fn=fn.replace("v3(0.0, 0.0, 1.0),\n                v3(1.0, 0.0, 0.0),","v3(0.0, 0.0, nz),\n                v3(1.0, 0.0, 0.0),")
fn=fn.replace("Point3::new(0.0, 0.5, 0.0),\n                Vec3::new(0.0, 0.0, 1.0),\n                Vec3::new(0.0, -1.0, 0.0),","Point3::new(0.0, 0.5 * bend, 0.0),\n                Vec3::new(0.0, 0.0, bend),\n                Vec3::new(0.0, -bend, 0.0),")
fn=fn.replace("let far = (0.5 * 1.0_f64.sin(), 0.5 * (1.0 - 1.0_f64.cos()));","let far = (0.5 * 1.0_f64.sin(), bend * 0.5 * (1.0 - 1.0_f64.cos()));")
fn=fn.replace("sense: true,","sense,")
fn=fn.replace("u: (-0.01, 0.05),\n            v: (-0.01, 0.01),","u: cu,\n            v: cv,")
fn=fn.replace("Presentation::Of(r) => Ok((r.y, matches!(r.zero, Zero::Side(Side::YLo, _)))),","Presentation::Of(r) => { eprintln!(\"   x={:?} y={:?}\", r.x, r.y); Ok((r.y, matches!(r.zero, Zero::Side(Side::YLo, _)))) }")
probe = fn + '''
    #[test]
    fn zz_probe_horn() {
        let small = ((-0.01, 0.05), (-0.01, 0.01));
        let smalldn = ((-0.01, 0.05), (-0.01, 0.01));
        let big = ((-0.01, 0.3), (-0.01, 0.3));
        let bigdn = ((-0.01, 0.3), (-0.3, 0.01));
        // (label, tie parting y, bend y, plane normal z, sense, cell)
        let cases: [(&str, f64, f64, f64, bool, ((f64,f64),(f64,f64))); 12] = [
            ("base: tie+y bend+y n+z sense", 1.0, 1.0, 1.0, true, small),
            ("arc other way, honest tie -y, face claimed +y", -1.0, -1.0, 1.0, true, smalldn),
            ("arc other way, lying tie +y", 1.0, -1.0, 1.0, true, smalldn),
            ("arc +y, lying tie -y", -1.0, 1.0, 1.0, true, small),
            ("normal reversed, sense false (same face)", 1.0, 1.0, -1.0, false, small),
            ("normal reversed, sense true (face other side)", 1.0, 1.0, -1.0, true, small),
            ("normal +z, sense false (face other side)", 1.0, 1.0, 1.0, false, small),
            ("mirror: bend -y tie -y normal +z sense false (face -y)", -1.0, -1.0, 1.0, false, smalldn),
            ("mirror: bend -y tie -y normal -z sense true (face -y)", -1.0, -1.0, -1.0, true, smalldn),
            ("cell holds both ends of O", 1.0, 1.0, 1.0, true, big),
            ("cell holds both ends, bend -y face -y", -1.0, -1.0, 1.0, false, bigdn),
            ("no tie, big cell", 0.0, 1.0, 1.0, true, big),
        ];
        for (label, parting, bend, nz, sense, (cu, cv)) in cases {
            // chart v flips with the normal: put the cell where the arc is.
            let cv = if nz < 0.0 { (-cv.1, -cv.0) } else { cv };
            let r = plane_horn_probe([1, 2], parting, bend, nz, sense, cu, cv);
            eprintln!("PROBE {label}: {r:?}");
        }
    }

    #[test]
    fn zz_probe_runs_one_end() {
        // one end, the loop coming back to the origin inside r
        let r = ((-0.2, 0.2), (-0.15, 0.05));
        eprintln!("PROBE one-end, hoop returns into r at its finish: {:?}", lens_runs(&hoop(0.1), (0.0, TURN), &ENDS[..1], [false; 2], r));
        let r = ((-1.2, 1.2), (-0.3, 0.05));
        eprintln!("PROBE one-end, hoop wholly in r: {:?}", lens_runs(&hoop(0.1), (0.0, TURN), &ENDS[..1], [false; 2], r));
        eprintln!("PROBE one-end, half hoop, leaves r: {:?}", lens_runs(&hoop(0.1), (0.0, TURN/2.0), &ENDS[..1], [false; 2], ((-0.2, 0.2), (-0.15, 0.05))));
        eprintln!("PROBE no ends: {:?}", lens_runs(&hoop(0.1), (0.0, TURN), &[], [false; 2], r));
    }

'''
s=s[:b]+probe+s[b:]
open(path,"w").write(s)
