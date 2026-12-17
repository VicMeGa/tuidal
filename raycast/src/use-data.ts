import { showToast, Toast } from "@raycast/api";
import { useCallback, useEffect, useRef, useState } from "react";
import { api } from "./api";

export function errorMessage(error: unknown) {
  return error instanceof TypeError
    ? "Tuidal is offline. Start it in your terminal and try again."
    : "Request failed. Check your Tidal session and try again.";
}

// Ignore older searches, in-flight polls and responses after leaving a view.
export function useData<T>(load: () => Promise<T>, interval?: number) {
  const [data, setData] = useState<T>();
  const [error, setError] = useState<string>();
  const request = useRef(0);

  const refresh = useCallback(async () => {
    const id = ++request.current;
    try {
      const result = await load();
      if (id !== request.current) return;
      setData(result);
      setError(undefined);
    } catch (e) {
      if (id !== request.current) return;
      setData(undefined);
      setError(errorMessage(e));
    }
  }, [load]);

  useEffect(() => {
    setData(undefined);
    setError(undefined);
    refresh();
    const timer = interval ? setInterval(refresh, interval) : undefined;
    return () => {
      request.current++;
      clearInterval(timer);
    };
  }, [refresh, interval]);

  return { data, error, loading: data === undefined && !error, refresh };
}

export function usePlayback(interval = 3000) {
  const { data: status, ...result } = useData(api.status, interval);
  async function command(action: () => Promise<void>) {
    try {
      await action();
      // The local API acknowledges the action before the player's next tick.
      await new Promise((resolve) => setTimeout(resolve, 300));
    } catch (error) {
      await showToast({
        style: Toast.Style.Failure,
        title: errorMessage(error),
      });
    }
    await result.refresh();
  }
  return { status, command, ...result };
}
