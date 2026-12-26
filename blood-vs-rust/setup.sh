#!/bin/bash
# Installs the tools and builds all four programs. Both machines must have finished cloud-init (/root/ready).
cd "$(dirname "$0")"; . ./lib.sh
load 'until [ -f /root/ready ]; do sleep 2; done; curl -fsSL https://github.com/grafana/k6/releases/download/v2.3.0/k6-v2.3.0-linux-amd64.tar.gz | tar xz -C /usr/local/bin --strip-components=1; k6 version'
scp -q -o LogLevel=ERROR load-test.js root@"$LOAD":/root/
tar cz --exclude target --exclude out --exclude .blood blood-json rust-hyper blood-loop rust-loop order50.json | app 'mkdir -p /root/lab && tar xz -C /root/lab'
app 'until [ -f /root/ready ]; do sleep 2; done; sysctl -w kernel.io_uring_disabled=2
curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal; . /root/.cargo/env; export RUSTFLAGS="-C target-cpu=x86-64-v3"
for d in rust-hyper rust-loop; do (cd /root/lab/$d && cargo build --release); done
curl -fsSLO https://github.com/anomalyco/blood/raw/v0.0.23/tools/install/install.sh && sh install.sh --version 0.0.23; export PATH=/root/.blood/bin:$PATH
cd /root/lab/blood-json && blood pkg fetch && blood build --release blood_json.main -o out/blood-json
cd /root/lab/blood-loop && blood build --release blood_loop.main -o out/blood-loop'
