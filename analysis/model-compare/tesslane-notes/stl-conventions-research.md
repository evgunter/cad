STL research: four questions. Access caveat first: this session could only reach GitHub directly. Everything quoted from GitHub-hosted source/docs I read myself (shallow clones, Dec 2026 HEADs). fabbers.com, Autodesk help, Blender manual, Wikipedia and loc.gov were NOT reachable; quotes from them are search-engine excerpts, not pages I read in full.

**Q1. Original STL spec and touching/overlapping shells** — confidence: likely (no primary source read)
- I could not find the 3D Systems "StereoLithography Interface Specification" (Oct 1989) itself online. The closest source is the fabbers.com reprint of Burns, *Automated Fabrication* §6.5, which cites it: https://www.fabbers.com/tech/STL_Format
- Rules it reports, and no others: facet orientation, vertex-to-vertex, all-positive octant, plus a recommended (not required) ascending-z sort.
  - Vertex rule: "Each triangle must share two vertices with each of its adjacent triangles. In other words, a vertex of one triangle cannot lie on the side of another."
  - Orientation: "The facets define the surface of a 3-dimensional object"; orientation is given redundantly by the outward normal and the vertex order, which must agree.
- No source I found reports any rule about the number of shells, overlapping volumes or self-intersection. The text speaks of "the object" (singular) and the ASCII grammar is one `solid … endsolid`. The spec appears silent rather than permissive or prohibitive.
- My inferences from the wording, not statements in the spec:
  - Two shells sharing a cut face with identical triangulation satisfy the vertex rule.
  - Independently tessellated shells that touch will generally put a vertex of one on an edge of the other, breaking the letter of the vertex rule.
  - An edge carrying four facets is not addressed by the rule as worded.
- Multiple `solid` blocks in one ASCII file: secondary sources only (VTK forum, Wikipedia) call it non-standard but widely tolerated. Forum-grade; unsure.

**Q2. Slicers** — confidence: sure for Cura / PrusaSlicer / Orca / Bambu (source read); unsure for Simplify3D
- Cura: `meshfix_union_all` "Union Overlapping Volumes", `default_value: true` (off only in surface mode). Description: "Ignore the internal geometry arising from overlapping volumes within a mesh and print the volumes as one. This may cause unintended internal cavities to disappear." https://github.com/Ultimaker/Cura/blob/main/resources/definitions/fdmprinter.def.json
  - Engine: `splitIntoParts(union_all)` uses `ClipperLib::pftNonZero` when on, Clipper's default fill otherwise (CuraEngine `src/layerPart.cpp`, `Shape.cpp`).
  - Cura Settings Guide: "this setting effectively changes the winding rule from Even-Odd to Nonzero"; when off, "the volume that is inside both volumes will normally not get filled". So on = union (default), off = the overlap becomes a void. https://github.com/Ghostkeeper/SettingsGuide/blob/master/resources/articles/meshfix/meshfix_union_all.md
  - It applies only within one mesh: "This only works for volumes within the same model." Separate meshes are handled by "Remove Mesh Intersection".
- PrusaSlicer: option `slicing_mode`, default Regular; tooltip: "Use \"Even-odd\" for 3DLabPrint airplane models. Use \"Close holes\" to close all holes in the model."
  - `TriangleMeshSlicer.hpp`: "Regular slicing, maintain all contours and their orientation. slice_mesh_ex() applies ClipperLib::pftNonZero rule"; EvenOdd: "For slicing 3DLabPrints plane models (aka to be compatible with S3D default strategy). slice_mesh_ex() applies ClipperLib::pftEvenOdd rule". https://github.com/prusa3d/PrusaSlicer
  - So the default is non-zero (overlap prints solid); Even-odd mode turns overlaps into voids.
- OrcaSlicer and Bambu Studio: identical `slicing_mode` option, tooltip and Regular default in their `PrintConfig.cpp`; Orca's header has the same pftNonZero comment. https://github.com/SoftFever/OrcaSlicer , https://github.com/bambulab/BambuStudio
- Simplify3D: no primary documentation found. The PrusaSlicer comment above calls even-odd the "S3D default strategy"; forum posts mention a "Merge all outlines into a single solid model" option. Hearsay.
- Do people rely on it? Likely yes, in both directions:
  - Union: the Blender manual says of intersecting faces "some slicer applications can deal with this, so it's not always required to resolve this issue"; ADMesh's doc says "Sometimes, the user of the CAD system that creates the mesh just puts several pieces together next to each other, and then outputs the mesh."
  - Even-odd: 3DLabPrint models depend on it, which is why the slicers carry that mode. The same file can therefore print differently per slicer and setting.

**Q3. ADMesh** — confidence: sure on the checks and absence of intersection detection; likely on the four-facet behaviour (read from source, not run)
- Checks, per `admesh-doc.txt`: "By default, ADMesh performs all processes (exact, nearby, remove_unconnected, fill-holes, normal-directions, and normals-values)". https://github.com/admesh/admesh/blob/master/admesh-doc.txt
  - Exact: "A facet is only considered a neighbor if two of its vertices EXACTLY match two of the vertices of another facet"; degenerate facets are removed.
  - Nearby: snaps almost-matching vertices within a tolerance.
  - Normal-directions: winding consistency only; "it doesn't explicitly check to find which direction is inside and which is outside."
  - Volume and "Number of parts" are reported statistics, not checks.
- No self-intersection detection. A search of `src/`, the man page and README for "intersect" or "overlap" returns nothing. The only mention in the doc is under `--merge`: "no warnings will be given if one part intersects with the other." A mesh with all edges paired and consistent normals reports clean however much it self-intersects.
- Edge shared by four facets (`src/connect.c`, `insert_hash_edge`): edges are hashed by an unordered vertex pair; the first match is recorded and "Delete the matched edge from the list". Pairing is therefore greedy in file order: facets 1+2, then 3+4. No non-manifold-edge count or warning exists.
  - Shells written one after another pair within themselves and report clean, as two parts.
  - Interleaved facets can pair across shells; a same-direction pair is flagged as oppositely oriented and `--normal-directions` (on by default) would reverse facets or report "Backwards edges". This is my reading of the code.
- The doc treats touching parts as a non-error: "It is possible to place one part against another, with no space in between, but you will still end up with two separately defined parts."

**Q4. Who treats self-intersection or overlap as an error**
- 3MF core spec — sure. https://github.com/3MFConsortium/spec_core/blob/master/3MF%20Core%20Specification.md
  - Not an error, but defined: "Producers SHOULD NOT produce self-intersections or overlapping objects; consumers MUST accept self-intersecting meshes and overlapping objects, but treat \"model\" and \"solidsupport\" types as if filled with a Positive fill rule".
  - Fill rule (§4.1.1): "In 3MF, the fill rule applied is always the Positive fill rule … if the result is one or greater, then the point is globally inside the volume". Also "Meshes with negative volume will not be printed (or will become voids)".
  - Build items: "Items SHOULD NOT overlap, but if they do, 3D manufacturing devices MUST unite the final geometry."
  - What is a MUST: "Manifold Edges: Every triangle edge in the mesh shares common vertex endpoints with the edge of exactly 1 other triangle" (by vertex index), consistent orientation, outward normals. A four-triangle edge is invalid in 3MF unless the vertices are duplicated; the spec anticipates this: "SHOULD NOT include duplicate vertices unless coalescing duplicates would create non-manifold edges".
- Autodesk Netfabb — likely (search excerpt of Autodesk help): a printable mesh "must be valid, closed, oriented and generally free from self-intersections"; "it is essential to remove self-intersections during the preparation of files." Strictest wording found. https://help.autodesk.com/cloudhelp/2024/ENU/NETF/files/GUID-CCEA9C88-4647-4598-9F4D-07454389F34F.htm
- CGAL — sure. Self-intersection is a precondition violation for booleans: `corefinement.h` has `\pre !does_self_intersect(tm1)` and `\pre does_bound_a_volume(tm1)`; `orientation.h` has error codes `SURFACE_WITH_SELF_INTERSECTIONS` and `VOLUME_INTERSECTION` ("The set of faces intersects another surface connected component"). https://github.com/CGAL/cgal/blob/v6.0.1/Polygon_mesh_processing/include/CGAL/Polygon_mesh_processing/corefinement.h
- Blender 3D-Print Toolbox — sure on the source, likely on the manual. A separate check, "Check geometry for self intersections", reports "Intersect Face: N"; the Solid check reports non-manifold and non-contiguous edges. The manual treats intersections as advisory (quote in Q2). https://github.com/blender/blender-addons/blob/main/object_print3d_utils/operators.py
- MeshLab — sure. It offers a query, not a verdict: filter "Select Self Intersecting Faces" ("Select only self intersecting faces."). https://github.com/cnr-isti-vclab/meshlab/blob/main/src/meshlabplugins/filter_select/meshselect.cpp
- Materialise Magics — unsure. Tutorials list "intersecting triangles" and "overlapping triangles" as Fix Wizard diagnostic categories; I found no primary definition page.
- Microsoft 3D Builder — not researched beyond the 3MF spec; no primary source found.

Summary of disagreement: slicers (non-zero by default) and 3MF (positive fill, consumers MUST accept) define overlap as union; Netfabb and CGAL treat intersection as a defect; ADMesh does not look; the original STL spec, as far as secondary sources show, is silent.

No project files were written; downloads and clones are in the session scratchpad only.
