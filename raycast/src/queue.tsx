import { Action, ActionPanel, Icon, List } from "@raycast/api";
import { api } from "./api";
import { mint } from "./presentation";
import { TrackItem } from "./track-item";
import { useData } from "./use-data";

export default function Queue() {
  const { data: status, loading, error, refresh } = useData(api.status, 3000);
  const tracks = status?.queue ?? [];

  return (
    <List
      isLoading={loading}
      navigationTitle={`Queue (${tracks.length})`}
      searchBarPlaceholder="Filter queue…"
    >
      {!tracks.length && (
        <List.EmptyView
          icon={{
            source: error ? Icon.ExclamationMark : Icon.Music,
            tintColor: mint,
          }}
          title={
            error
              ? "Queue unavailable"
              : loading
                ? "Loading queue…"
                : "Queue is empty"
          }
          description={
            error ??
            (loading
              ? undefined
              : "Play a track from Search Tidal or Your Library.")
          }
          actions={
            <ActionPanel>
              <Action
                title="Refresh"
                icon={Icon.ArrowClockwise}
                shortcut={{ modifiers: ["cmd"], key: "r" }}
                onAction={refresh}
              />
            </ActionPanel>
          }
        />
      )}
      {tracks.map((track, i) => (
        <TrackItem
          key={`${track.id}-${i}`}
          index={i}
          track={track}
          playback={i === status?.queue_index ? status.state : undefined}
          refresh={refresh}
        />
      ))}
    </List>
  );
}
