# ML: the plain boundary door passes null scaffolding over too
from lib import *
sub(CV, "            None if past_scaffolding => None,", "            None if past_scaffolding || true => None,")
