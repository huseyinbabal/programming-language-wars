#!/bin/bash
# 3 rounds x 2 servers x 5 rates, 15 s each. Writes to out/, needs jq locally.
cd "$(dirname "$0")"; . ./lib.sh; R=out; mkdir -p $R
for round in 1 2 3; do order="blood-json rust-hyper"; [ $round = 2 ] && order="rust-hyper blood-json"
for s in $order; do start $s || { echo "FAILED start $s"; exit 1; }
for r in 5000 10000 15000 20000 30000; do n=$s-$r-$round
app "mpstat -P 1 12 1 | awk '/Average.*  *1 /{print \"core1_idle\", \$NF}'; ps -o rss= -C $s | awk '{print \"rss_kb\", \$1}'" > $R/$n.app & 
load "mpstat 12 1 | awk '/Average/{print \"load_idle\", \$NF}' > /root/li & k6 run -q --summary-export=/root/o.json -e DUR=15s -e RATE=$r -e URL=http://$APP_PRIVATE:8080/orders/quote load-test.js >/root/k6.log 2>&1; wait; cat /root/o.json" > $R/$n.json; load 'cat /root/li; grep -E "wrong|abort" /root/k6.log' >> $R/$n.app; wait
echo "$n $(jq -r '.metrics as $m|"rps \($m.http_reqs.rate|floor) med \($m.http_req_duration.med) p95 \($m.http_req_duration["p(95)"]) p99 \($m.http_req_duration["p(99)"]) failed \($m.http_req_failed.passes) reqs \($m.http_reqs.count)"' $R/$n.json) $(tr '\n' ' ' < $R/$n.app)"
done; done; done
echo MAIN DONE
