import {
  Action,
  ActionPanel,
  Icon,
  List,
  showToast,
  Toast,
} from "@raycast/api";
import { useState } from "react";
import { api } from "./api";
import { mint } from "./presentation";
import { errorMessage } from "./use-data";

export default function JustPlay() {
  const [query, setQuery] = useState("");
  const [loading, setLoading] = useState(false);

  async function play() {
    if (!query.trim() || loading) return;
    setLoading(true);
    try {
      await api.justPlay(query);
      await showToast({
        style: Toast.Style.Success,
        title: "Starting playback",
        message: query,
      });
    } catch (e: unknown) {
      const is404 = e instanceof Error && e.message.includes("404");
      await showToast({
        style: Toast.Style.Failure,
        title: is404 ? "No tracks found" : errorMessage(e),
      });
    } finally {
      setLoading(false);
    }
  }

  return (
    <List
      isLoading={loading}
      filtering={false}
      searchBarPlaceholder="Song, artist, album… press Enter to play instantly"
      onSearchTextChange={setQuery}
    >
      {query.trim() ? (
        <List.Item
          icon={{ source: Icon.Play, tintColor: mint }}
          title={`Play "${query}"`}
          subtitle={loading ? "Finding a track…" : "Top result"}
          actions={
            <ActionPanel>
              <Action title="Just Play" icon={Icon.Play} onAction={play} />
            </ActionPanel>
          }
        />
      ) : (
        <List.EmptyView
          icon={{ source: Icon.Music, tintColor: mint }}
          title="Just Play"
          description="Type anything — Tuidal will find and play the best match."
        />
      )}
    </List>
  );
}
