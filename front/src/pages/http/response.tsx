export type HttpResponse = {
  status: number;
  statusText: string;
  url: string;
  duration: number;
  headers: [string, string][];
  body: string;
  error?: string;
};

type ResponseProps = {
  method: string;
  response: HttpResponse | null;
};

export default function Response({ method, response }: ResponseProps) {
  return (
    <section className="min-h-96 rounded-2xl border bg-background p-5 shadow-sm md:p-6">
      <div className="flex items-center justify-between border-b pb-4">
        <div>
          <h2 className="text-sm font-semibold">Response</h2>
          <p className="mt-1 text-xs text-muted-foreground">Your response details will appear here.</p>
        </div>
        <span className="rounded-full bg-muted px-2.5 py-1 text-xs text-muted-foreground">Ready</span>
      </div>
      {response ? (
        <div className="space-y-4 pt-5">
          <div className="flex items-center gap-3">
            <span className={`rounded-full px-2.5 py-1 text-xs font-medium ${response.error ? "bg-destructive/10 text-destructive" : response.status >= 400 ? "bg-amber-500/10 text-amber-700" : "bg-emerald-500/10 text-emerald-700"}`}>
              {response.error ? "Error" : `${response.status} ${response.statusText}`}
            </span>
            <span className="text-xs text-muted-foreground">{response.duration.toFixed(0)} ms</span>
          </div>
          <p className="break-all font-mono text-[11px] text-muted-foreground">{response.url}</p>
          {response.error ? (
            <p className="rounded-xl bg-destructive/10 p-3 text-sm text-destructive">{response.error}</p>
          ) : (
            <>
              <div className="space-y-2">
                <p className="text-xs font-medium text-muted-foreground">Response headers</p>
                <div className="rounded-xl bg-muted/60 p-3 font-mono text-xs">
                  {response.headers.length > 0 ? response.headers.map(([name, headerValue]) => (
                    <div key={name} className="break-all"><span className="text-muted-foreground">{name}:</span> {headerValue}</div>
                  )) : <span className="text-muted-foreground">No response headers</span>}
                </div>
              </div>
              <div className="space-y-2">
                <p className="text-xs font-medium text-muted-foreground">Response body</p>
                <pre className="max-h-96 overflow-auto whitespace-pre-wrap break-words rounded-xl bg-muted/60 p-3 font-mono text-xs leading-5">{response.body || "(empty body)"}</pre>
              </div>
            </>
          )}
        </div>
      ) : (
        <div className="flex min-h-72 flex-col items-center justify-center text-center">
          <span className="flex size-12 items-center justify-center rounded-2xl bg-muted font-mono text-sm text-muted-foreground">{method || "GET"}</span>
          <p className="mt-4 text-sm font-medium">Ready to send</p>
          <p className="mt-1 max-w-xs text-xs leading-5 text-muted-foreground">Send a request to see status, headers, timing, and response body.</p>
        </div>
      )}
    </section>
  );
}
