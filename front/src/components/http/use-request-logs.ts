import { useState } from "react";
import { useInterval } from "react-use";
import { useAppLogList } from "@/hooks/use-app";

export function useRequestLogs() {
  const [start] = useState(Date.now);
  const {
    data = [],
    mutate,
    error,
    isLoading,
  } = useAppLogList({
    filter: new URLSearchParams({ start_time: String(start) }),
    pageSize: 100,
  });
  const [refreshUntil, setRefreshUntil] = useState(0);
  useInterval(
    () => {
      void mutate();
      if (Date.now() >= refreshUntil) setRefreshUntil(0);
    },
    refreshUntil ? 1000 : null,
  );

  function onComplete() {
    void mutate();
    setRefreshUntil(Date.now() + 5000);
  }

  return { onComplete, data, error, isLoading, onRefresh: () => mutate() };
}
