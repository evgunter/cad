# The first Sym<Interval> ask of a gate log: its lines alone.
BEGIN { FS = "\t" }
$2 == "ASKBOX" { if (on) exit; on = ($3 ~ /Sym/) }
on
