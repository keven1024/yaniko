import http from "k6/http";
import { check } from "k6";

export { options } from "./http.js";

const { BASE_URL = "http://127.0.0.1:5101" } = __ENV;

// 压测前只创建一次脚本，所有虚拟用户共用返回的 ID。
export function setup() {
  const response = http.post(
    `${BASE_URL}/script`,
    JSON.stringify({
      name: "k6-script",
      source: 'export default () => ({ status: 200, body: "hello" });',
    }),
    { headers: { "Content-Type": "application/json" }, redirects: 0 },
  );
  const id = response.status === 200 && response.json("data.id");
  if (!id) throw new Error(`创建脚本失败 (${response.status}): ${response.body}`);
  return id;
}

// 每次迭代执行一次脚本，预期返回 HTTP 200 和脚本指定的内容。
export default function (id) {
  check(http.get(`${BASE_URL}/s:${id}`, { redirects: 0, timeout: "5s" }), {
    "HTTP 200": ({ status }) => status === 200,
    "script body": ({ body }) => body === '"hello"',
  });
}
