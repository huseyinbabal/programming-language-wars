use serde::{Deserialize, Serialize};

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

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (body, n): (Vec<u8>, u64) = (std::fs::read(&a[1]).unwrap(), a[2].parse().unwrap());
    let (t, mut bytes) = (std::time::Instant::now(), 0u64);
    for _ in 0..n {
        let o: Order = serde_json::from_slice(std::hint::black_box(&body)).unwrap();
        bytes += std::hint::black_box(serde_json::to_vec(&quote(&o)).unwrap()).len() as u64;
    }
    let s = t.elapsed().as_secs_f64();
    println!("rust  {:.0} orders/s, {bytes} bytes out", n as f64 / s);
}
