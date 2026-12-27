"""Frames every public operation (`O`) and every question a user would name (`U`),
by rewriting a function's body as a closure: doors.py <root of the checkout>"""
import re, sys
root = sys.argv[1] + '/crates/'
V = 'topo/src/validate.rs'; P = 'topo/src/props.rs'; B = 'topo/src/boolean/ops.rs'; S = 'geom-brep/src/ssi.rs'
O = [(B, 'union intersect subtract boolean_op_with boolean_placed'), ('topo/src/boolean/nary.rs', 'nary_boolean nary_boolean_apart nary_placed'),
     ('topo/src/shell.rs', 'shell shell_open'), ('topo/src/splitting/mod.rs', 'split split_reduce'), ('topo/src/splitting/section.rs', 'plane_section'),
     (V, 'validate validate_closed validate_geometric validate_geometric_certificate geometric validate_geometric_structural validate_geometric_certificate_structural contact_marks contact_marks_structural validate_pseudomanifold validate_pseudomanifold_structural validate_pseudomanifold_certificate validate_pseudomanifold_certificate_structural .measure .validate_pseudomanifold .moved_by'),
     (P, 'mass_properties mass_properties_structural classify_shells classify_shells_structural classify_shells_of'),
     ('topo/src/clearance.rs', 'embedded min_separation'), ('topo/src/solid_contain.rs', 'point_in_solid point_in_solid_of point_in_solid_faces'),
     ('topo/src/transform.rs', 'transform_rigid'), ('topo/src/mirror.rs', 'mirror_body'), ('topo/src/merge_faces.rs', '.merge_coplanar_faces'),
     ('topo/src/replace_face.rs', 'replace_face_offset replace_faces_offset'), ('topo/src/offset_axial.rs', 'offset_charts_together'),
     ('topo/src/offset_general.rs', 'offset_surfaces_together'), ('topo/src/offset_together.rs', 'offset_planes_together'), ('topo/src/draft.rs', 'draft_faces'),
     ('topo/src/finish.rs', 'finish finish_assembled take'), ('sweep/src/loft.rs', 'loft_body loft_profiles sweep_body'), ('sweep/src/path_sweep.rs', 'path_sweep'),
     ('sweep/src/extrude.rs', 'extrude'), ('sweep/src/revolve/mod.rs', 'revolve'), ('sweep/src/revolve/tube.rs', 'tube_along_arc tube_along_arc_hollow'),
     ('sweep/src/blend/build.rs', 'fillet_edges chamfer_edges')]
U = [('section', S, 'cylinder_sphere_ssi sphere_torus_ssi march_sphere_torus cylinder_torus_ssi march_cylinder_torus plane_torus_ssi march_plane_torus torus_torus_ssi march_torus_torus cone_torus_ssi march_cone_torus cone_ruled_ssi march_cone_ruled march_cylinder_sphere march_cylinder_cylinder plane_nurbs_ssi'),
     ('section', 'geom-brep/src/pair_section.rs', 'pair_section spline_pair_section .carry'), ('section', 'topo/src/boolean/section_cert.rs', 'classify_known'),
     ('offset fit', 'geom-brep/src/offset_fit.rs', 'fit_offset_at certify_offset_at'), ('volume', P, 'mass_properties mass_properties_structural'), ('volume', V, '.measure'),
     ('embedding', 'topo/src/clearance.rs', 'embedded'),
     ('validity', V, 'validate_geometric validate_geometric_certificate validate_geometric_structural validate_geometric_certificate_structural validate_composed'),
     ('validity', 'topo/src/finish.rs', 'finish finish_assembled')]
n = 0
def frame(file, fn, kind, name):
    global n
    s = open(root + file).read(); dot = fn[0] == '.'; fn = fn.lstrip('.'); ind = '    ' if dot else ''
    m = re.findall(rf'(?m)^{ind}(?:pub(?:\([^)]*\))? )?fn {fn}\b', s)
    assert len(m) == 1, (file, fn, len(m))
    i = re.search(rf'(?m)^{ind}(?:pub(?:\([^)]*\))? )?fn {fn}\b', s).start()
    a = re.compile(r'\{\n').search(s, i).end() - 2; z = s.index(f'\n{ind}}}\n', a)
    sig = s[i:a]; ret = sig.rsplit('->', 1)[1].split('where')[0].strip() if '->' in sig else ''
    call = 'within_res' if ret.startswith('Result<') else 'within'
    why = '' if call == 'within_res' else ', |_| None'
    if 'EmbeddingReport' in ret: why = ', |r| match &r.verdict { Embedding::Refused(e) => Some(geom_core::steplog::head(e)), _ => None }'
    if fn == 'classify_known': why = ', |r| match r { Section::Components { .. } | Section::Unmarched => None, r => Some(geom_core::steplog::head(r)) }'
    s = s[:a + 1] + f"\n{ind}geom_core::steplog::{call}('{kind}', \"{name}\", \"\", || {{" + s[a + 1:z] + f'\n{ind}}}{why})' + s[z:]
    open(root + file, 'w').write(s); n += 1
for name, file, fns in U:
    for f in fns.split(): frame(file, f, 'U', name)
for file, fns in O:
    for f in fns.split(): frame(file, f, 'O', f.strip('.'))
print(n, 'framed')
