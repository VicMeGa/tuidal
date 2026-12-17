import { Color, Icon, Image } from "@raycast/api";
import { formatDuration, progressBar } from "./api";
import type { Status } from "./types";

export const mint = { light: "#05775F", dark: "#7EF6CD" };
export const repeatLabels = { all: "All", one: "One", off: "Off" };

export function artwork(url?: string | null): Image {
  return url?.startsWith("https://")
    ? { source: url, fallback: Icon.Cd }
    : { source: Icon.Cd, tintColor: mint };
}

export function qualityTag(quality?: string | null) {
  switch (quality) {
    case "HI_RES":
    case "HI_RES_LOSSLESS":
      return { value: "Hi-Res", color: Color.Orange };
    case "LOSSLESS":
      return { value: "Lossless", color: mint };
    case "HIGH":
    case "LOW":
      return { value: "AAC", color: Color.Blue };
  }
}

export function playbackTag(state: Status["state"]) {
  switch (state) {
    case "playing":
      return { value: "Playing", color: mint };
    case "paused":
      return { value: "Paused", color: Color.Yellow };
    case "stopped":
      return undefined;
  }
}

export function currentId(status?: Status) {
  if (!status || status.state === "stopped") return;
  return status.track_id ?? status.queue[status.queue_index ?? -1]?.id;
}

export function audioFormat(status: Status) {
  return [
    status.codec?.toUpperCase(),
    status.bit_depth && `${status.bit_depth} bit`,
    status.sample_rate && `${status.sample_rate / 1000} kHz`,
  ]
    .filter(Boolean)
    .join(" · ");
}

export function timeline(status: Status, width = 24) {
  const elapsed = formatDuration(status.elapsed);
  if (!status.duration) return elapsed;
  return `${elapsed}  ${progressBar(status.progress, width)}  ${formatDuration(status.duration)}`;
}

function escapeMarkdown(value: string) {
  return value.replace(/[\\`*_{}[\]()<>#!|~]/g, "\\$&");
}

export function trackMarkdown(
  title: string,
  artist: string,
  album: string,
  url?: string | null,
) {
  const lines = [];
  if (url?.startsWith("https://") && URL.canParse(url)) {
    const cover = new URL(url);
    cover.searchParams.set("raycast-width", "210");
    cover.searchParams.set("raycast-height", "210");
    const source = cover.href.replace(/\(/g, "%28").replace(/\)/g, "%29");
    lines.push(`![Album cover](${source})`);
  }
  lines.push(
    `## ${escapeMarkdown(title)}`,
    `**${escapeMarkdown(artist)}**`,
    escapeMarkdown(album),
  );
  return lines.join("\n\n");
}
