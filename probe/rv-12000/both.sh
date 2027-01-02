#!/bin/bash
for w in main head; do ./one.sh $w box $1 > out/$w.$1; done
