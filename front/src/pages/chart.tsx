import dayjs from "dayjs";
import { sumBy } from "lodash";
import prettyMilliseconds from "pretty-ms";
import { useState } from "react";
import { Bar, BarChart, CartesianGrid, XAxis, YAxis } from "recharts";
import { ChartContainer, ChartTooltip, ChartTooltipContent, type ChartConfig } from "@/components/ui/chart";
import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { useAppChartStat, useAppConfig } from "@/hooks/use-app";

const series = {
  protocol: {
    http: { label: "HTTP", color: "#748444" },
    sse: { label: "SSE", color: "#76b5ac" },
    websocket: { label: "WebSocket", color: "#637ca9" },
    grpc: { label: "gRPC", color: "#d6a45e" },
  },
  outcome: {
    completed: { label: "Completed", color: "#748444" },
    aborted: { label: "Aborted", color: "#d6a45e" },
    failed: { label: "Failed", color: "#ce655c" },
    unknown: { label: "Unknown", color: "#a1a1aa" },
  },
} satisfies Record<string, ChartConfig>;

export default function RequestStats() {
  const [days, setDays] = useState(1);
  const { data: points, error, mutate } = useAppChartStat(days);
  const { data: app } = useAppConfig();
  const retention = app?.log.expiration;
  const [group, setGroup] = useState<keyof typeof series>("protocol");
  const config = series[group];
  const chart = points?.map((point) => ({ hour: point.hour, ...point[group] }));

  return (
    <section aria-labelledby="request-activity" className="mt-6 space-y-5 text-xs">
      <header className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 id="request-activity" className="text-lg font-semibold tracking-tight">
            Request activity
          </h2>
          <p className="mt-1 text-muted-foreground">
            All users
            {retention != null && retention < days * 86400 && ` · Logs retained for ${prettyMilliseconds(retention * 1000)}`}
          </p>
        </div>
        <div className="flex flex-wrap gap-2">
          <Tabs value={days} onValueChange={(value) => setDays(Number(value))}>
            <TabsList aria-label="Time range">
              {[1, 3, 7].map((day) => (
                <TabsTrigger key={day} value={day}>
                  {day}d
                </TabsTrigger>
              ))}
            </TabsList>
          </Tabs>
          <Tabs value={group} onValueChange={(value) => setGroup(value as keyof typeof series)}>
            <TabsList aria-label="Group requests by">
              <TabsTrigger value="protocol">Protocol</TabsTrigger>
              <TabsTrigger value="outcome">Outcome</TabsTrigger>
            </TabsList>
          </Tabs>
        </div>
      </header>
      <div className="space-y-5">
        {!points ? (
          <div role="status" className="grid h-56 place-content-center text-muted-foreground">
            {error ? (
              <button className="underline" onClick={() => mutate()}>
                Couldn’t load statistics. Retry
              </button>
            ) : (
              "Loading statistics…"
            )}
          </div>
        ) : (
          <>
            {points.length ? (
              <ChartContainer config={config} className="aspect-auto h-56 w-full">
                <BarChart accessibilityLayer barCategoryGap={"5%"} data={chart} margin={{ top: 8, right: 8 }}>
                  <CartesianGrid vertical={false} strokeDasharray="3 3" />
                  <YAxis width="auto" axisLine={false} tickLine={false} allowDecimals={false} />
                  <XAxis
                    dataKey="hour"
                    tickLine={false}
                    tickMargin={10}
                    axisLine={false}
                    minTickGap={18}
                    tickFormatter={(hour) => dayjs(hour).format(days === 1 ? "HH:mm" : "MMM D HH:mm")}
                  />
                  <ChartTooltip
                    cursor={false}
                    content={<ChartTooltipContent labelFormatter={(_, items) => dayjs(items[0].payload.hour).format("MMM D, HH:mm")} />}
                  />
                  {Object.keys(config).map((key) => (
                    <Bar
                      isAnimationActive={false}
                      key={key}
                      stackId="requests"
                      dataKey={key}
                      fill={`var(--color-${key})`}
                      // radius={days === 1 ? [3, 3, 0, 0] : 0}
                      maxBarSize={32}
                    />
                  ))}
                </BarChart>
              </ChartContainer>
            ) : (
              <p className="grid h-36 place-items-center text-muted-foreground">No requests in this period.</p>
            )}
            <div className="flex flex-wrap justify-center gap-x-5 gap-y-2">
              {Object.entries(config).map(([key, { label, color }]) => (
                <div key={key} className="flex items-center gap-1.5 text-muted-foreground">
                  <span className="size-2.5 rounded-xs" style={{ backgroundColor: color }} />
                  {label}
                  <span className="font-medium text-foreground tabular-nums">{sumBy(points, (row) => row[group][key]).toLocaleString()}</span>
                </div>
              ))}
            </div>
          </>
        )}
      </div>
    </section>
  );
}
