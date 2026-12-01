# ME (the first head's defect): the apex graze levered at the face's reach
from lib import *
sub(RU, "                let reading = apex_reading(plane, &apex, bounds, band).map_err(sliver)?;", "                let reading = apex_reading(plane, &apex, bounds, extent, band).map_err(sliver)?;")
sub(RU, "    bounds: [&Bound<T>; 2],\n    band: Band,\n) -> Result<WallReading<T>, Indeterminate> {", "    bounds: [&Bound<T>; 2],\n    face_reach: geom_core::Lever<T>,\n    band: Band,\n) -> Result<WallReading<T>, Indeterminate> {")
sub(RU, "            bound.reach.lever(),", "            { let _ = bound.reach.lever(); face_reach },")
