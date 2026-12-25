# hunt.sh <bin> <count> <seed> <eps> <family> [least lean]
$1 dump $2 $3 $4 $5 $6 2> /home/user/h.$3.$4.$5.err | python3 "$(dirname "$0")/oracle.py" $4 > /home/user/h.$3.$4.$5.out 2>&1
