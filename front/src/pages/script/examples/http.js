export default async function ({ method, path }) {
  await sleep(1000);
  return {
    status: 200,
    body: { method, path },
  };
}
