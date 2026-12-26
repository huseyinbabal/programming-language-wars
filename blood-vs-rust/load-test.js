import http from 'k6/http';
import exec from 'k6/execution';

export const options = {
  scenarios: {
    orders: {
      executor: 'constant-arrival-rate',
      rate: Number(__ENV.RATE),
      timeUnit: '1s',
      duration: __ENV.DUR,
      preAllocatedVUs: 400,
      maxVUs: 400,
    },
  },
  summaryTrendStats: ['med', 'p(95)', 'p(99)'],
};

const orders = createOrders(200);
let n = 0;

export default function () {
  const order = orders[(exec.vu.idInTest * 7 + n++) % 200];
  const headers = { 'Content-Type': 'application/json' };
  const res = http.post(__ENV.URL, order.json, { headers });

  if (!res.body.includes(`"total_cents":${order.total}}`)) {
    exec.test.abort('wrong total');
  }
}

// 50 items per order; the expected total is known in advance
function createOrders(count) {
  return Array.from({ length: count }, (_, k) => {
    const items = Array.from({ length: 50 }, (_, i) => ({
      sku: k * 100 + i,
      name: `Wireless Keyboard Model ${k}-${i}`,
      qty: ((k + i) % 5) + 1,
      price_cents: 1999 + k * 31 + i * 137,
    }));
    const sum = items.reduce((s, x) => s + x.qty * x.price_cents, 0);
    const json = JSON.stringify({ customer: `Customer ${k}`, items });
    return { json, total: sum + Math.floor((sum * 21) / 100) };
  });
}
