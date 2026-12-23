export default function ({ method, path }) {
  return {
    status: 200,
    body: { method, path },
  };
}
