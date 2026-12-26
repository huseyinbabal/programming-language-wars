# Blood vs Rust

The same JSON service in [Blood](https://github.com/anomalyco/blood) 0.0.23 and in Rust (hyper + serde_json). It takes an order with 50 items, computes the total and returns JSON. One thread, one CPU core each.

## Run

```sh
# Blood
cd blood && blood pkg fetch && blood build --release blood_json.main -o out/blood-json
PORT=8080 ./out/blood-json

# or Rust
cd rust && PORT=8080 cargo run --release

# load test, from this folder in another terminal
k6 run -e RATE=1000 -e DUR=10s -e URL=http://127.0.0.1:8080/orders/quote load-test.js
```

## Results

Two DigitalOcean machines, one for the service and one for k6. 15 seconds per step, median of 3 rounds, milliseconds.

| req/s | Blood median | Rust median | Blood P95 | Rust P95 | Blood P99 | Rust P99 |
|---:|---:|---:|---:|---:|---:|---:|
| 5,000 | 0.28 | 0.29 | 0.37 | 0.38 | 0.44 | 0.47 |
| 10,000 | 0.27 | 0.29 | 0.37 | 0.39 | 0.52 | 0.53 |
| 15,000 | 0.28 | 0.31 | 0.66 | 1.81 | 3.19 | 5.86 |
| 20,000 | 0.29 | 0.37 | 3.96 | 22.50 | 9.15 | 23.84 |
| 30,000 | 1.35 | 9.96 | 16.36 | 22.51 | 23.52 | 23.48 |

At 30,000 neither kept up: Blood answered 27,408 per second, Rust 24,131. Every round is in [results.txt](results.txt).

io_uring was turned off on the server so both use epoll, and Rust was built with `RUSTFLAGS="-C target-cpu=x86-64-v3"`.
