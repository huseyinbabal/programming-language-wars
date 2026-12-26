use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::{body::Incoming, header, service::service_fn, Method, Request, Response};
use serde::{Deserialize, Serialize};
use socket2::{Domain, Socket, Type};
use std::net::SocketAddr;

#[derive(Deserialize)]
struct Item { sku: u64, name: String, qty: u64, price_cents: u64 }
#[derive(Deserialize)]
struct Order { customer: String, items: Vec<Item> }
#[derive(Serialize)]
struct Line { sku: u64, name: String, qty: u64, total_cents: u64 }
#[derive(Serialize)]
struct Quote { customer: String, lines: Vec<Line>, subtotal_cents: u64, tax_cents: u64, total_cents: u64 }

// Synchronous work, same steps as the Blood version (including the clones).
fn quote(order: &Order) -> Quote {
    let mut lines = Vec::with_capacity(order.items.len());
    let mut subtotal = 0u64;
    for item in &order.items {
        let total = item.qty * item.price_cents;
        subtotal += total;
        lines.push(Line { sku: item.sku, name: item.name.clone(), qty: item.qty, total_cents: total });
    }
    let tax = subtotal * 21 / 100;
    Quote { customer: order.customer.clone(), lines, subtotal_cents: subtotal, tax_cents: tax, total_cents: subtotal + tax }
}

fn env(name: &str, fallback: u64) -> u64 { std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(fallback) }

async fn handle(req: Request<Incoming>) -> Result<Response<Full<Bytes>>, hyper::Error> {
    let r = match (req.method(), req.uri().path()) {
        (&Method::GET, "/ping") => Response::new(Full::from("pong")),
        (&Method::POST, "/orders/quote") => {
            let body = req.into_body().collect().await?.to_bytes();
            match serde_json::from_slice::<Order>(&body) {
                Ok(o) => Response::builder().header(header::CONTENT_TYPE, "application/json")
                    .body(Full::from(serde_json::to_vec(&quote(&o)).unwrap())).unwrap(),
                Err(_) => Response::builder().status(422).body(Full::default()).unwrap(),
            }
        }
        _ => Response::builder().status(404).body(Full::default()).unwrap(),
    };
    Ok(r)
}

// One worker: its own listener on the shared port and its own single-thread event loop.
fn serve_worker(addr: SocketAddr) {
    let s = Socket::new(Domain::IPV4, Type::STREAM, None).unwrap();
    s.set_reuse_address(true).unwrap();
    s.set_reuse_port(true).unwrap();
    s.set_nonblocking(true).unwrap();
    s.bind(&addr.into()).unwrap();
    s.listen(1024).unwrap();
    tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(async {
        let l = tokio::net::TcpListener::from_std(s.into()).unwrap();
        tokio::task::LocalSet::new().run_until(async move { loop {
            let Ok((c, _)) = l.accept().await else { continue };
            let _ = c.set_nodelay(true);
            tokio::task::spawn_local(async move {
                let _ = hyper::server::conn::http1::Builder::new().serve_connection(hyper_util::rt::TokioIo::new(c), service_fn(handle)).await;
            });
        } }).await;
    });
}

fn main() {
    let (workers, port) = (env("WORKERS", 1), env("PORT", 8092) as u16);
    let ip = if env("PUBLIC", 0) == 1 { [0, 0, 0, 0] } else { [127, 0, 0, 1] };
    eprintln!("rust: port {port}, {workers} workers");
    let t: Vec<_> = (0..workers).map(|_| std::thread::spawn(move || serve_worker((ip, port).into()))).collect();
    for h in t { h.join().unwrap(); }
}
