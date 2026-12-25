import http from "k6/http";
import { check } from "k6";

const {
  BASE_URL = "http://127.0.0.1:5101",
  ENDPOINT = "/b:hello",
  MAX_QPS = 1000
} = __ENV;

const maxQps = Number(MAX_QPS);
if (!Number.isSafeInteger(maxQps) || maxQps < 1) {
  throw new Error("MAX_QPS 必须是正整数");
}

const target = (ratio) => Math.max(1, Math.round(maxQps * ratio));

export const options = {
  scenarios: {
    api: {
      executor: "ramping-arrival-rate",
      startRate: target(0.02),
      timeUnit: "1s",
      preAllocatedVUs: 100,
      maxVUs: 1000,
      stages: [
        { target: target(0.1), duration: "30s" },
        { target: target(0.5), duration: "30s" },
        { target: maxQps, duration: "30s" },
        { target: maxQps, duration: "60s" },
        { target: 0, duration: "30s" },
      ],
    },
  },
  thresholds: {
    http_req_duration: ["p(95)<200"],
    http_req_failed: ["rate<0.01"],
    checks: ["rate>0.99"],
    dropped_iterations: ["count==0"],
  },
};

// 每次迭代发送一个 GET 请求，预期返回 HTTP 200。
export default function () {
  check(http.get(`${BASE_URL}${ENDPOINT}`, { redirects: 0, timeout: "5s" }), {
    "HTTP 200": ({ status }) => status === 200,
  });
}
