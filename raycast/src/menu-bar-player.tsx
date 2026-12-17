import {
  Cache,
  environment,
  Icon,
  launchCommand,
  LaunchType,
  MenuBarExtra,
  showHUD,
} from "@raycast/api";
import { useEffect, useState } from "react";
import { api } from "./api";
import {
  artwork,
  audioFormat,
  mint,
  repeatLabels,
  timeline,
} from "./presentation";
import { usePlayback } from "./use-data";

const cache = new Cache();
const hiddenKey = "menu-bar-player-hidden";

function shorten(title: string, limit = 36) {
  const chars = Array.from(title);
  return chars.length > limit
    ? chars
        .slice(0, limit - 1)
        .join("")
        .trimEnd() + "…"
    : title;
}

async function openView(name: "queue" | "now-playing") {
  try {
    await launchCommand({ name, type: LaunchType.UserInitiated });
  } catch {
    await showHUD("Enable this Tuidal command in Raycast settings");
  }
}

export default function MenuBarPlayer() {
  // An explicit launch from Raycast search restores a previously hidden player.
  const [hidden, setHidden] = useState(
    () =>
      environment.launchType === LaunchType.Background && cache.has(hiddenKey),
  );

  useEffect(() => {
    if (
      environment.launchType === LaunchType.UserInitiated &&
      cache.has(hiddenKey)
    ) {
      cache.remove(hiddenKey);
    }
  }, []);

  function hide() {
    cache.set(hiddenKey, "true");
    setHidden(true);
  }

  return hidden ? null : <PlayerMenu onHide={hide} />;
}

function PlayerMenu({ onHide }: { onHide: () => void }) {
  const { status, loading, error, refresh, command } = usePlayback(10000);
  const playing = status?.state === "playing";
  const active = status?.title && status.state !== "stopped";
  const title = active
    ? [status.artist, status.title].filter(Boolean).join(" — ")
    : "";
  const icon = active ? (playing ? Icon.Waveform : Icon.Pause) : Icon.Music;

  return (
    <MenuBarExtra
      icon={icon}
      title={title ? shorten(title) : undefined}
      tooltip={title || "Tuidal"}
      isLoading={loading}
    >
      {active ? (
        <MenuBarExtra.Section>
          <MenuBarExtra.Item
            title={shorten(status.title ?? "", 48)}
            subtitle={shorten(status.artist ?? "")}
            icon={artwork(status.cover_url)}
            tooltip={[title, status.album].filter(Boolean).join("\n")}
            onAction={() => openView("now-playing")}
          />
          <MenuBarExtra.Item
            title={timeline(status, 12)}
            subtitle={audioFormat(status)}
          />
        </MenuBarExtra.Section>
      ) : (
        <MenuBarExtra.Item
          title={
            loading
              ? "Loading…"
              : error
                ? "Player unavailable"
                : "Nothing playing"
          }
          tooltip={error}
        />
      )}
      {status && (
        <MenuBarExtra.Section>
          {active && (
            <MenuBarExtra.Item
              title={playing ? "Pause" : "Play"}
              icon={playing ? Icon.Pause : Icon.Play}
              shortcut={{ modifiers: [], key: "space" }}
              onAction={() => command(api.playPause)}
            />
          )}
          <MenuBarExtra.Item
            title="Next Track"
            icon={Icon.Forward}
            shortcut={{ modifiers: [], key: "arrowRight" }}
            onAction={() => command(api.next)}
          />
          <MenuBarExtra.Item
            title="Previous Track"
            icon={Icon.Rewind}
            shortcut={{ modifiers: [], key: "arrowLeft" }}
            onAction={() => command(api.previous)}
          />
        </MenuBarExtra.Section>
      )}
      {status && (
        <MenuBarExtra.Section>
          <MenuBarExtra.Item
            title="Shuffle"
            subtitle={status.shuffle ? "On" : "Off"}
            icon={
              status.shuffle
                ? { source: Icon.Checkmark, tintColor: mint }
                : Icon.Shuffle
            }
            onAction={() => command(api.shuffle)}
          />
          <MenuBarExtra.Item
            title="Repeat"
            subtitle={repeatLabels[status.repeat]}
            icon={
              status.repeat === "off"
                ? Icon.Repeat
                : { source: Icon.Repeat, tintColor: mint }
            }
            onAction={() => command(api.repeat)}
          />
        </MenuBarExtra.Section>
      )}
      <MenuBarExtra.Section>
        <MenuBarExtra.Item
          title="Open Queue"
          icon={Icon.List}
          onAction={() => openView("queue")}
        />
        <MenuBarExtra.Item
          title="Now Playing"
          icon={Icon.Headphones}
          onAction={() => openView("now-playing")}
        />
        <MenuBarExtra.Item
          title="Refresh"
          icon={Icon.ArrowClockwise}
          shortcut={{ modifiers: ["cmd"], key: "r" }}
          onAction={refresh}
        />
        <MenuBarExtra.Item
          title="Hide Menu Bar Player"
          icon={Icon.EyeDisabled}
          tooltip="Run Menu Bar Player in Raycast to show it again"
          onAction={onHide}
        />
      </MenuBarExtra.Section>
    </MenuBarExtra>
  );
}
