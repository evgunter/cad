
    /// PROBE: a planar pair that glues beside pending faces.
    #[test]
    fn probe5_planar_pair_beside_pending() {
        let tol = Tol::witness();
        let (mut body, plane) = cube_with_one_described_face(tol);
        let key = surface_of(&body, plane);
        let next = body
            .adjacent_pairs()
            .find_map(|(_, a, b)| {
                (a.face == plane).then_some(b.face).or((b.face == plane).then_some(a.face))
            })
            .unwrap();
        body.set_face_surface(
            next,
            crate::euler::FaceSurface::Shared {
                key,
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        eprintln!("PROBE {:?}", body.merge_coplanar_faces(tol));
    }

    /// PROBE: the lane's pose, one cylinder run beside a pending face.
    #[test]
    fn probe5_cylinder_run_beside_pending() {
        let tol = Tol::witness();
        let mut body = curved_same_key_cube(tol);
        let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
        // One pending beside five, and two adjacent on the cylinder beside four pending.
        for keep in [5usize, 2] {
            let mut b = body.clone();
            for &f in &faces[keep..] {
                b.set_face_surface(
                    f,
                    crate::euler::FaceSurface::Pending { sense: geom_brep::FaceSense::ALONG },
                )
                .unwrap();
            }
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                b.merge_coplanar_faces(tol)
            }));
            eprintln!("PROBE keep {keep}: {:?}", r.map_err(|_| "PANIC"));
        }
        let _ = &mut body;
    }
