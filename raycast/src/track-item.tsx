import {
  Action,
  ActionPanel,
  Icon,
  List,
  showToast,
  Toast,
} from "@raycast/api";
import { api, artistNames, formatDuration, playTrack } from "./api";
import {
  artwork,
  playbackTag,
  qualityTag,
  trackMarkdown,
} from "./presentation";
import type { Status, Track } from "./types";
import { errorMessage } from "./use-data";

interface TrackItemProps {
  track: Track;
  index?: number;
  playback?: Status["state"];
  refresh?: () => void;
  showDetail?: boolean;
  toggleDetail?: () => void;
}

export function TrackItem({
  track,
  index,
  playback,
  refresh,
  showDetail,
  toggleDetail,
}: TrackItemProps) {
  const artist = artistNames(track.artists);
  const album = track.album.title;
  const duration = formatDuration(track.duration);
  const quality = qualityTag(track.audio_quality);
  const state = playback && playbackTag(playback);
  const accessories: List.Item.Accessory[] = [];
  if (state) accessories.push({ tag: state });
  if (toggleDetail) accessories.push({ text: album, tooltip: album });
  if (quality) accessories.push({ tag: quality, tooltip: "Catalog quality" });
  accessories.push({ text: duration });

  async function play(radio = false) {
    try {
      if (radio) await api.startRadio(track.id);
      else await playTrack(track);
      await showToast({
        style: Toast.Style.Success,
        title: radio ? "Starting Radio" : track.title,
        message: radio ? track.title : artist,
      });
      refresh?.();
    } catch (error) {
      await showToast({
        style: Toast.Style.Failure,
        title: errorMessage(error),
      });
    }
  }

  return (
    <List.Item
      icon={artwork(track.album.cover_url)}
      title={
        index === undefined ? track.title : `${index + 1}.  ${track.title}`
      }
      subtitle={artist}
      keywords={[artist, album]}
      accessories={showDetail ? undefined : accessories}
      detail={
        showDetail ? (
          <List.Item.Detail
            markdown={trackMarkdown(
              track.title,
              artist,
              album,
              track.album.cover_url,
            )}
            metadata={
              <List.Item.Detail.Metadata>
                <List.Item.Detail.Metadata.Label
                  title="Duration"
                  text={duration}
                />
                {quality && (
                  <List.Item.Detail.Metadata.TagList title="Quality">
                    <List.Item.Detail.Metadata.TagList.Item
                      text={quality.value}
                      color={quality.color}
                    />
                  </List.Item.Detail.Metadata.TagList>
                )}
                {state && (
                  <List.Item.Detail.Metadata.Label
                    title="Status"
                    text={state.value}
                    icon={{ source: Icon.Waveform, tintColor: state.color }}
                  />
                )}
              </List.Item.Detail.Metadata>
            }
          />
        ) : undefined
      }
      actions={
        <ActionPanel>
          <Action title="Play" icon={Icon.Play} onAction={() => play()} />
          {toggleDetail && (
            <Action
              title={showDetail ? "Hide Details" : "Show Details"}
              shortcut={{ modifiers: ["cmd"], key: "d" }}
              icon={Icon.AppWindowSidebarRight}
              onAction={toggleDetail}
            />
          )}
          <Action
            title="Start Radio"
            icon={Icon.Speaker}
            shortcut={{
              modifiers: refresh ? ["cmd", "shift"] : ["cmd"],
              key: "r",
            }}
            onAction={() => play(true)}
          />
          {refresh && (
            <Action
              title="Refresh"
              icon={Icon.ArrowClockwise}
              shortcut={{ modifiers: ["cmd"], key: "r" }}
              onAction={refresh}
            />
          )}
        </ActionPanel>
      }
    />
  );
}
