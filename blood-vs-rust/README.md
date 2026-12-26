# Blood vs Rust: the same JSON service, same load

[Blood](https://github.com/anomalyco/blood) 0.0.23 with its own `http` package against Rust with hyper and serde_json.
Both services accept an order with 50 items as JSON, compute the line totals, tax and total, and return the quote as JSON.
Each runs one worker thread pinned to one CPU core.

| path | what it is |
|---|---|
| `blood-json/`, `rust-hyper/` | the two HTTP services (`POST /orders/quote`) |
| `blood-loop/`, `rust-loop/` | only the JSON work in a loop, no network |
| `load-test.js` | the k6 test: constant arrival rate, checks the total in every response |
| `results/` | raw k6 summaries, CPU and memory readings, tool versions |

## Results

DigitalOcean, two machines on a private network: the service on 4 vCPU (`c-4`), k6 on 16 vCPU (`c-16`), Intel Xeon Platinum 8280.
15 seconds per step, 3 rounds, median of the rounds. Latency in milliseconds.

| target req/s | server | answered req/s | median | P95 | P99 |
|---:|---|---:|---:|---:|---:|
| 5,000 | Blood | 5,000 | 0.28 | 0.37 | 0.44 |
| 5,000 | Rust | 5,000 | 0.29 | 0.38 | 0.47 |
| 10,000 | Blood | 9,999 | 0.27 | 0.37 | 0.52 |
| 10,000 | Rust | 9,999 | 0.29 | 0.39 | 0.53 |
| 15,000 | Blood | 14,999 | 0.28 | 0.66 | 3.19 |
| 15,000 | Rust | 14,999 | 0.31 | 1.81 | 5.86 |
| 20,000 | Blood | 19,990 | 0.29 | 3.96 | 9.15 |
| 20,000 | Rust | 19,254 | 0.37 | 22.50 | 23.84 |
| 30,000 | Blood | 27,408 | 1.35 | 16.36 | 23.52 |
| 30,000 | Rust | 24,131 | 9.96 | 22.51 | 23.48 |

6,791,224 requests in total, none failed. JSON only, one core: Blood about 106,000 orders/s, Rust about 60,000 (`results/json-only.txt`).

## Settings that matter

- Blood uses io_uring by default, tokio uses epoll. io_uring was turned off in the kernel (`kernel.io_uring_disabled=2`), so both use epoll.
- Blood checks integer overflow in release builds, so `overflow-checks = true` is set for Rust.
- Rust was built with `-C target-cpu=x86-64-v3`, `opt-level = 3` and thin LTO.

These numbers cover one workload on one core with these libraries and versions. Other work or other libraries can give a different result.

## Run it

Try it on one machine:

```sh
(cd blood-json && blood pkg fetch && blood build --release blood_json.main -o out/blood-json)
PORT=8091 ./blood-json/out/blood-json          # or: cd rust-hyper && PORT=8091 cargo run --release
k6 run -e RATE=1000 -e DUR=10s -e URL=http://127.0.0.1:8091/orders/quote load-test.js
```

The full test needs two Ubuntu 24.04 machines created with `cloud-init/app.yml` and `cloud-init/load.yml`:

```sh
export APP=<app public ip> APP_PRIVATE=<app private ip> LOAD=<k6 public ip>
./setup.sh       # k6 2.3.0, Rust, Blood 0.0.23, builds
./json-only.sh
./main.sh        # writes to out/
```

The published numbers came from `results/k6-as-run.js`, a compact version with the same orders, rates and total check as `load-test.js`.
The scripts here are cleaned-up versions of the ones used for that run.
