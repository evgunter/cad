import sys
w=sys.argv[1]
p=w+"/crates/topo/src/validate.rs"
s=open(p).read()
a=s.index("    /// REVIEW r2 DELTA PROBE (E3)")
b=s.index("\n    }\n", s.index("fn probe_e3_a_horn_at_a_full_circle"))+len("\n    }\n")
# b is end of test fn; module closes with the next "    }\n"
b=s.index("    }\n", b)+len("    }\n")
probe=r'''    /// REVIEW r2 DELTA PROBE (E3): a square lamina less a circular
    /// segment whose arc, `phi` degrees of sweep, arrives at `P` on the
    /// bottom side tangent to it but for a turn `theta`; the horn between
    /// the side's line `P -> T` and the arc is the corner at `P`.
    mod review_r2_e3 {
        use super::*;

        fn horn(theta: f64, phi: f64, tol: Tol) -> (Body<f64>, VertexKey) {
            let p = Point3::new(0.0, 0.0, 0.0);
            let c = Point3::new(-theta.sin(), theta.cos(), 0.0);
            let ang = (-90.0_f64 + phi).to_radians() + theta;
            let q = Point3::new(c.x + ang.cos(), c.y + ang.sin(), 0.0);
            let poly = [
                p,
                Point3::new(3.0, 0.0, 0.0),
                Point3::new(3.0, 3.0, 0.0),
                Point3::new(-3.0, 3.0, 0.0),
                Point3::new(-3.0, 0.0, 0.0),
                Point3::new(-0.5, 0.25, 0.0),
                q,
            ];
            let mut body = Body::<f64>::new();
            let seed = body.mvfs(poly[0], true).unwrap();
            let e0 = body
                .mev_line(MevSite::Lone { r#loop: seed.r#loop }, poly[1], tol)
                .unwrap();
            let mut prev = e0;
            let mut vs = vec![seed.vertex, e0.vertex];
            for x in &poly[2..] {
                prev = body
                    .mev_line(
                        MevSite::Fan { he1: prev.he_minus, he2: prev.he_minus },
                        *x,
                        tol,
                    )
                    .unwrap();
                vs.push(prev.vertex);
            }
            let (vlast, vprev) = (vs[vs.len() - 1], vs[vs.len() - 2]);
            let he_close = body.find_half_edge(seed.face, vlast, vprev).unwrap();
            let closing = body
                .mef_chord(MefSite::Chords { he1: he_close, he2: e0.he_plus }, tol)
                .unwrap();
            let (vp, vq) = (vs[0], vs[5]);
            let keep = body.get_vertex(vp).unwrap().point;
            let gone = body.get_vertex(vq).unwrap().point;
            body.vertices.get_mut(vq).unwrap().point = keep;
            body.points.remove(gone);
            plane_every_face(&mut body, tol);
            let edges: Vec<EdgeKey> = body.edges.iter().map(|(k, _)| k).collect();
            for e in edges {
                if e == closing.edge {
                    recarry_as_sweep(&mut body, e, c, true, tol);
                } else {
                    recarry_line(&mut body, e, tol);
                }
            }
            (body, vp)
        }

        #[test]
        fn probe_e3_a_horn_at_an_arc_past_a_half_turn() {
            let tol = Tol::witness();
            let band = Band::linear(tol).unwrap();
            let eps = tol.eps();
            for phi in [185.0, 200.0, 225.0, 270.0, 315.0] {
                for sign in [1.0, -1.0] {
                    let mut line = String::new();
                    for i in 40..=80 {
                        let k = f64::from(i) / 10.0;
                        let (body, vp) = horn(sign * k * eps, phi, tol);
                        let star = crate::star::Star::walk(
                            &body,
                            vp,
                            &crate::sector_shape::SlitTips::of(&body),
                            band,
                        );
                        line.push(match &star {
                            Ok(s) => char::from_digit(s.bounds.len() as u32, 10).unwrap_or('?'),
                            Err(_) => '.',
                        });
                    }
                    eprintln!("R2E3 phi={phi} sign={sign} k=4.0..8.0 step 0.1: {line}");
                }
            }
        }
    }
'''
open(p,"w").write(s[:a]+probe+s[b:])
