# MD: the Zero decided at the reach from below (the greater reach replaced by the lesser)
from lib import *
sub(PF, "        Ok(Self { below, above })", "        Ok(Self { below, above: below })")
