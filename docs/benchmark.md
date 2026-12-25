# Benchmark

All measured data in this document comes from the backend development mode (`dev`), including HTTP and script execution load tests.

## HTTP Load Test (`GET /b:hello`)

The old version wrote request logs synchronously. This change first places log events in a queue and has a background worker write them to the database asynchronously.

| Metric | Old (synchronous writes) | Current (async queue writes) |
| --- | ---: | ---: |
| Target peak (requests/sec) | 1,000 | 10,000 |
| Overall average throughput (requests/sec) | 543.69 | 3,835.85 |
| Planned iterations | 108,299 | 1,082,999 |
| Actual requests | 97,868 | 690,479 |
| Dropped iterations (`dropped_iterations`) | 10,431 | 392,520 |
| HTTP request failure rate | 0.00% | 0.00% |
| HTTP 200 check pass rate | 100.00% | 100.00% |
| Average latency | 740.43 ms | 115.95 ms |
| P50 latency | 1,080 ms | 112.45 ms |
| P90 latency | 1,220 ms | 205.73 ms |
| P95 latency | 1,270 ms | 244.64 ms |
| Max latency | 2,160 ms | 1,780 ms |
| Peak virtual users | 1,000 | 1,000 |

### Throughput Estimation and Optimization Effect

Using the same model, **synchronous writes are estimated at about 844 QPS and async queue writes at about 5,192 QPS, roughly 6.15 times higher**.

The estimate assumes a fixed throughput ceiling in each round: below the ceiling the service keeps up with the target rate, while everything above it is dropped. By integrating the number of requests exceeding the ceiling along the 3-minute load curve and setting it equal to that round's `dropped_iterations`, the ceiling can be derived. The model ignores queuing and virtual user scaling effects, so the result only estimates high-load throughput for the whole test environment.

The measured overall average throughput reached **7.06 times** the old version, average latency dropped **84.3%**, and P95 latency dropped **80.7%**. The async-write version processed more requests under a higher load and responded faster. The two target peaks differ by 10x, so not all improvements can be attributed to the log queue.

In the async-write version, 36.24% of iterations were dropped over the full test at a 10,000 QPS target peak, and P95 still exceeded 200 ms. To determine sustainable throughput, both versions need to be re-tested at the same fixed rate, and background log writes need to be confirmed to keep up with request volume continuously.

### Reproducing the Load

Run the following commands from the repository root. The log write mode is determined by the backend version; `MAX_QPS` only controls the target peak.

```sh
# Old load (default peak 1,000 requests/sec)
k6 run perf/http.js

# Current load (peak 10,000 requests/sec)
MAX_QPS=10000 pnpm perf:http
```

Each iteration sends one `GET http://127.0.0.1:5101/b:hello` request by default; use `BASE_URL` and `ENDPOINT` to override. The target rate starts at 2% of peak, rises every 30 seconds to 10%, 50%, and 100%, holds for 60 seconds, then ramps down to 0 over 30 seconds. Non-zero rates are rounded, with a minimum of 1. The table covers the full 3 minutes. `perf/script.js`, which reuses this configuration, also supports `MAX_QPS`.

## HTTP Capacity Test with Async Logging

The following is the follow-up capacity test plan. Use an isolated test database and a `release` build. Run each step at a fixed rate and review the summary for each step separately. Completing all steps below is expected to produce 2.28 million request log entries, so watch disk space.

```sh
for rate in 1000 2000 5000 10000 20000; do
  echo "Target $rate RPS"
  k6 run -e RPS="$rate" -e DURATION=1m -e VUS=300 perf/capacity.js || break
done
```

The default request is `GET /b:hello`, supporting `BASE_URL` and `ENDPOINT`. Each request checks HTTP 200 and the log ID, and uses `http_reqs` to measure throughput. It keeps the original HTTP thresholds and additionally requires every request to receive a log ID. After the first failure, re-test as follows.

1. If failures are only dropped iterations, double VUS and re-test the same step, checking k6 CPU and memory usage. When load testing on the same machine, move k6 to another machine if needed. If the first step still fails, drop to 500 RPS to establish a baseline.
2. Re-test at the midpoint between the passing and failing steps. If it passes completely, continue raising RPS. Re-test the highest passing step with `DURATION=5m` and observe whether actual throughput and P99 remain stable.
3. A regular HTTP request generates two events, create and update. The queue holds 10,000 events, and requests wait when it is full. The background worker merges by ID and writes to the database whenever 1,000 records accumulate or once per second. A log ID only proves the event was enqueued. Check whether the backend reports `failed to save request log batch`, and after the queue drains, compare the number of completed logs for the round with the number of successful requests. If database writes keep falling behind, do not treat that step as sustainable throughput.

## Script Execution Load Test (`GET /s:{id}`)

Run `k6 run perf/script.js` from the repository root. The default service address is `http://127.0.0.1:5101`; override it with `BASE_URL`. During setup, k6 creates one script via `POST /script`, then all virtual users share that script ID. Each iteration calls the script once and checks whether the HTTP status is 200 and the response body is `"hello"`.

This round reuses the 3-minute load curve above with a target peak of 1,000 calls per second. During the test, virtual users reached the limit and many requests timed out; all four thresholds failed.

| Metric | Measured value |
| --- | ---: |
| P95 latency | 5 s |
| Dropped iterations (`dropped_iterations`) | 65,273 |
| HTTP request failure rate | 25.51% |
| Overall pass rate for status code and body checks | 74.48% |
| Script invocations | 43,027 |
| Invocations returning HTTP 200 | 32,048 |
| Overall average throughput | 239.02 calls/sec |
| Average latency | 2.62 s |
| P50 latency | 2.18 s |
| P90 latency | 5 s |
| Max latency | 5.09 s |
| Peak virtual users | 1,000 |

k6's HTTP statistics include 1 create request and 43,027 script calls, for 43,028 requests total, of which 10,979 failed. Dropped iterations are not counted in the failure rate. The script call timeout is 5 seconds. After the test, calling the same script separately returned HTTP 200 in 5.29 ms.
