#!/bin/bash
# Prints the colour variables a terminal gives its child and the raw reply to an OSC 11 background query.
echo "TERM=$TERM COLORTERM=[${COLORTERM-unset}] COLORFGBG=[${COLORFGBG-unset}]"
stty -echo raw min 0 time 10
printf '\033]11;?\007'
reply=$(dd bs=1 count=40 2>/dev/null | cat -v)
stty sane
echo "OSC 11 reply: [${reply}]"
sleep 8
