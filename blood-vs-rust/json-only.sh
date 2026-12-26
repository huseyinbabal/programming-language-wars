#!/bin/bash
# JSON decode + total + JSON encode in a loop on one core, no network
cd "$(dirname "$0")"; . ./lib.sh; mkdir -p out
app 'cd /root/lab; for i in 1 2 3; do taskset -c 1 blood-loop/out/blood-loop order50.json 300000; taskset -c 1 rust-loop/target/release/rust-loop order50.json 300000; done' | tee out/json-only.txt
