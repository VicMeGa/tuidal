import { Action, ActionPanel, Icon, List } from "@raycast/api";
import { useCallback, useState } from "react";
import { api } from "./api";
import { currentId, mint } from "./presentation";
import { TrackItem } from "./track-item";
import { useData } from "./use-data";

export default function Search() {
  const [query, setQuery] = useState("");
  const [showDetail, setShowDetail] = useState(false);
  const search = useCallback(
    () => (query ? api.search(query) : Promise.resolve([])),
    [query],
  );
  const { data: results, error, loading, refresh } = useData(search);
  const { data: status } = useData(api.status, 3000);
  const playing = currentId(status);

  return (
    <List
      isLoading={loading}
      searchBarPlaceholder="Search by song, artist or album…"
      onSearchTextChange={(text) => setQuery(text.trim())}
      filtering={false}
      throttle
      isShowingDetail={showDetail && !!results?.length}
    >
      {results?.map((track) => (
        <TrackItem
          key={track.id}
          track={track}
          playback={playing === track.id ? status?.state : undefined}
          showDetail={showDetail}
          toggleDetail={() => setShowDetail(!showDetail)}
        />
      ))}
      {!results?.length && (
        <List.EmptyView
          icon={{
            source: error ? Icon.ExclamationMark : Icon.MagnifyingGlass,
            tintColor: mint,
          }}
          title={
            error
              ? "Search unavailable"
              : loading
                ? "Searching…"
                : query
                  ? "No tracks found"
                  : "Search Tidal"
          }
          description={
            error ??
            (loading
              ? undefined
              : query
                ? "Try another title or artist."
                : "Type a song, artist or album to find tracks.")
          }
          actions={
            error ? (
              <ActionPanel>
                <Action
                  title="Retry"
                  icon={Icon.ArrowClockwise}
                  onAction={refresh}
                />
              </ActionPanel>
            ) : undefined
          }
        />
      )}
    </List>
  );
}
