#!/bin/sh
set -eu

uname -mrs
for program in /ariane/*-*; do
  "$program" < /dev/null
done
