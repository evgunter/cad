# M6 (first review's): the definite sign read from above only
from lib import *
sub(PF, "        NormalAlignment::Oblique(upper) => upper,", "        NormalAlignment::Oblique(upper) => return Ok(FaceAlignment::Oblique(upper)),")
