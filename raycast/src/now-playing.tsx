import { Action, ActionPanel, Color, Detail, Icon } from "@raycast/api";
import { api } from "./api";
import {
  mint,
  playbackTag,
  repeatLabels,
  timeline,
  trackMarkdown,
} from "./presentation";
import { usePlayback } from "./use-data";

export default function NowPlaying() {
  const { status, loading, error, refresh, command } = usePlayback();
  const state = status && playbackTag(status.state);

  if (!status?.title || !state) {
    const message =
      error ??
      (status?.authenticated
        ? "Play a track from Search Tidal or Your Library."
        : "Press L in Tuidal to sign in.");
    return (
      <Detail
        isLoading={loading}
        markdown={
          loading
            ? "Loading playback…"
            : `## ${error ? "Player unavailable" : "Nothing playing"}\n\n${message}`
        }
        actions={
          <ActionPanel>
            <Action
              title="Refresh"
              icon={Icon.ArrowClockwise}
              onAction={refresh}
              shortcut={{ modifiers: ["cmd"], key: "r" }}
            />
            {!!status?.queue.length && (
              <Action
                title="Next Track"
                icon={Icon.Forward}
                onAction={() => command(api.next)}
                shortcut={{ modifiers: [], key: "arrowRight" }}
              />
            )}
          </ActionPanel>
        }
      />
    );
  }
  const position = status.queue_index;
  const queued = position != null ? status.queue[position] : undefined;
  const cover = status.cover_url ?? queued?.album.cover_url;
  const track = trackMarkdown(
    status.title,
    status.artist ?? "",
    status.album ?? "",
    cover,
  );
  const codec = status.codec?.toUpperCase();
  const hiRes =
    (status.bit_depth ?? 0) > 16 || (status.sample_rate ?? 0) > 48000;
  const quality = codec === "FLAC" && hiRes ? "Hi-Res FLAC" : codec;

  return (
    <Detail
      navigationTitle="Now Playing"
      markdown={`${track}\n\n${timeline(status)}`}
      metadata={
        <Detail.Metadata>
          <Detail.Metadata.TagList title="Playback">
            <Detail.Metadata.TagList.Item
              text={state.value}
              color={state.color}
              icon={status.state === "playing" ? Icon.Play : Icon.Pause}
            />
          </Detail.Metadata.TagList>
          {quality && (
            <Detail.Metadata.TagList title="Quality">
              <Detail.Metadata.TagList.Item
                text={quality}
                color={
                  hiRes ? Color.Orange : codec === "AAC" ? Color.Blue : mint
                }
              />
            </Detail.Metadata.TagList>
          )}
          {!!status.sample_rate && (
            <Detail.Metadata.Label
              title="Audio"
              icon={Icon.Waveform}
              text={`${status.bit_depth ? status.bit_depth + " bit · " : ""}${status.sample_rate / 1000} kHz`}
            />
          )}
          <Detail.Metadata.Label
            title="Volume"
            icon={Icon.Speaker}
            text={`${status.volume}%`}
          />
          <Detail.Metadata.Separator />
          <Detail.Metadata.Label
            title="Shuffle"
            text={status.shuffle ? "On" : "Off"}
            icon={Icon.Shuffle}
          />
          <Detail.Metadata.Label
            title="Repeat"
            text={repeatLabels[status.repeat]}
            icon={Icon.Repeat}
          />
          <Detail.Metadata.Label
            title="Queue"
            icon={Icon.List}
            text={
              queued && position != null
                ? `${position + 1} / ${status.queue.length}`
                : `${status.queue.length} tracks`
            }
          />
        </Detail.Metadata>
      }
      actions={
        <ActionPanel>
          <ActionPanel.Section title="Playback">
            <Action
              title={status.state === "playing" ? "Pause" : "Play"}
              icon={status.state === "playing" ? Icon.Pause : Icon.Play}
              onAction={() => command(api.playPause)}
            />
            <Action
              title="Next Track"
              icon={Icon.Forward}
              onAction={() => command(api.next)}
              shortcut={{ modifiers: [], key: "arrowRight" }}
            />
            <Action
              title="Previous Track"
              icon={Icon.Rewind}
              onAction={() => command(api.previous)}
              shortcut={{ modifiers: [], key: "arrowLeft" }}
            />
            <Action
              title="Start Radio"
              icon={Icon.Speaker}
              onAction={() => command(() => api.startRadio())}
              shortcut={{ modifiers: ["cmd", "shift"], key: "r" }}
            />
          </ActionPanel.Section>
          <ActionPanel.Section title="Modes">
            <Action
              title="Toggle Shuffle"
              icon={Icon.Shuffle}
              onAction={() => command(api.shuffle)}
            />
            <Action
              title="Cycle Repeat"
              icon={Icon.Repeat}
              onAction={() => command(api.repeat)}
            />
          </ActionPanel.Section>
          <ActionPanel.Section>
            <Action
              title="Refresh"
              icon={Icon.ArrowClockwise}
              onAction={refresh}
              shortcut={{ modifiers: ["cmd"], key: "r" }}
            />
          </ActionPanel.Section>
        </ActionPanel>
      }
    />
  );
}
