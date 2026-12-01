# MG: the glue never re-reads a verdict over the faces it moves
from lib import *
sub(GL, "        if census.moved.len() == 1 && census.moved.contains(&census.decided_face((fa, fb))) {", "        if true || census.moved.len() == 1 && census.moved.contains(&census.decided_face((fa, fb))) {")
