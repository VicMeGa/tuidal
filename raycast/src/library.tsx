import { Action, ActionPanel, Color, Grid, Icon, List } from "@raycast/api";
import { api, artistNames } from "./api";
import { artwork, mint } from "./presentation";
import { TrackItem } from "./track-item";
import type { Track } from "./types";
import { useData } from "./use-data";

function retryActions(refresh: () => void) {
  return (
    <ActionPanel>
      <Action title="Retry" icon={Icon.ArrowClockwise} onAction={refresh} />
    </ActionPanel>
  );
}

function TrackList({
  title,
  load,
}: {
  title: string;
  load: () => Promise<Track[]>;
}) {
  const { data: tracks, loading, error, refresh } = useData(load);
  return (
    <List
      navigationTitle={title}
      isLoading={loading}
      searchBarPlaceholder="Filter tracks…"
    >
      {!tracks?.length && (
        <List.EmptyView
          icon={{
            source: error ? Icon.ExclamationMark : Icon.Music,
            tintColor: mint,
          }}
          title={
            error
              ? "Tracks unavailable"
              : loading
                ? "Loading tracks…"
                : "No tracks here yet"
          }
          description={error ?? title}
          actions={error ? retryActions(refresh) : undefined}
        />
      )}
      {tracks?.map((track, i) => (
        <TrackItem key={`${track.id}-${i}`} track={track} />
      ))}
    </List>
  );
}

function FavoriteAlbums() {
  const { data: albums, loading, error, refresh } = useData(api.favoriteAlbums);
  return (
    <Grid
      navigationTitle="Favorite Albums"
      columns={4}
      aspectRatio="1"
      inset={Grid.Inset.Zero}
      isLoading={loading}
      searchBarPlaceholder="Filter albums or artists…"
    >
      {!albums?.length && (
        <Grid.EmptyView
          icon={{
            source: error ? Icon.ExclamationMark : Icon.Cd,
            tintColor: mint,
          }}
          title={
            error
              ? "Albums unavailable"
              : loading
                ? "Loading albums…"
                : "No favorite albums"
          }
          description={
            error ??
            (loading ? undefined : "Save an album in Tidal to see it here.")
          }
          actions={error ? retryActions(refresh) : undefined}
        />
      )}
      {albums?.map((album) => (
        <Grid.Item
          key={album.id}
          content={{
            value: artwork(album.coverUrl),
            tooltip: `${album.numberOfTracks} tracks`,
          }}
          title={album.title}
          subtitle={artistNames(album.artists)}
          keywords={album.artists.map((artist) => artist.name)}
          actions={
            <ActionPanel>
              <Action.Push
                title="Open Album"
                icon={Icon.ChevronRight}
                target={
                  <TrackList
                    title={album.title}
                    load={() => api.albumTracks(album.id)}
                  />
                }
              />
            </ActionPanel>
          }
        />
      ))}
    </Grid>
  );
}

export default function Library() {
  const { data, loading, error, refresh } = useData(api.library);
  return (
    <List
      isLoading={loading}
      navigationTitle="Your Library"
      searchBarPlaceholder="Filter your library…"
    >
      {error && (
        <List.Item
          icon={Icon.ExclamationMark}
          title="Playlists and mixes unavailable"
          subtitle={error}
          actions={retryActions(refresh)}
        />
      )}
      <List.Section title="Collection">
        <List.Item
          icon={{ source: Icon.Heart, tintColor: Color.Red }}
          title="Favorite Tracks"
          actions={
            <ActionPanel>
              <Action.Push
                title="Open Favorite Tracks"
                icon={Icon.ChevronRight}
                target={
                  <TrackList title="Favorite Tracks" load={api.favorites} />
                }
              />
            </ActionPanel>
          }
        />
        <List.Item
          icon={{ source: Icon.Cd, tintColor: mint }}
          title="Favorite Albums"
          actions={
            <ActionPanel>
              <Action.Push
                title="Browse Albums"
                icon={Icon.AppWindowGrid2x2}
                target={<FavoriteAlbums />}
              />
            </ActionPanel>
          }
        />
        <List.Item
          icon={{ source: Icon.Stars, tintColor: Color.Orange }}
          title="New Releases"
          actions={
            <ActionPanel>
              <Action.Push
                title="Open New Releases"
                icon={Icon.ChevronRight}
                target={
                  <TrackList title="New Releases" load={api.newReleases} />
                }
              />
            </ActionPanel>
          }
        />
      </List.Section>
      {data && (
        <List.Section
          title="Playlists"
          subtitle={String(data.playlists.length)}
        >
          {data.playlists.map((playlist) => (
            <List.Item
              key={playlist.uuid}
              icon={{ source: Icon.List, tintColor: mint }}
              title={playlist.title}
              accessories={[{ text: `${playlist.numberOfTracks} tracks` }]}
              actions={
                <ActionPanel>
                  <Action.Push
                    title="Open Playlist"
                    icon={Icon.ChevronRight}
                    target={
                      <TrackList
                        title={playlist.title}
                        load={() => api.playlistTracks(playlist.uuid)}
                      />
                    }
                  />
                </ActionPanel>
              }
            />
          ))}
        </List.Section>
      )}
      {data && (
        <List.Section title="Mixes" subtitle={String(data.mixes.length)}>
          {data.mixes.map((mix) => (
            <List.Item
              key={mix.id}
              icon={{ source: Icon.Waveform, tintColor: Color.Blue }}
              title={mix.title}
              subtitle={mix.subTitle}
              actions={
                <ActionPanel>
                  <Action.Push
                    title="Open Mix"
                    icon={Icon.ChevronRight}
                    target={
                      <TrackList
                        title={mix.title}
                        load={() => api.mixTracks(mix.id)}
                      />
                    }
                  />
                </ActionPanel>
              }
            />
          ))}
        </List.Section>
      )}
    </List>
  );
}
