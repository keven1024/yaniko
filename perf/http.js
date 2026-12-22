import http from "k6/http";
import { check } from "k6";

const {
  BASE_URL = "http://127.0.0.1:5101",
  ENDPOINT = "/hi",
} = __ENV;

export const options = {
  scenarios: {
    api: {
      executor: "ramping-arrival-rate",
      startRate: 20,
      timeUnit: "1s",
      preAllocatedVUs: 100,
      maxVUs: 1000,
      stages: [
        { target: 100, duration: "30s" },
        { target: 500, duration: "30s" },
        { target: 1000, duration: "30s" },
        { target: 1000, duration: "60s" },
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

export default function () {
  check(http.get(`${BASE_URL}${ENDPOINT}`, { redirects: 0, timeout: "5s" }), {
    "HTTP 200": ({ status }) => status === 200,
  });
}
