export default function () {
  return {
    protocol: "ws",
    async *body() {
      yield { status: "queued" };
      await sleep(250);
      yield { status: "processing" };
      await sleep(250);
      yield { status: "complete" };
    },
  };
}
