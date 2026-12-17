export interface Status {
  state: "playing" | "paused" | "stopped";
  track_id?: number | null;
  title?: string | null;
  artist?: string | null;
  album?: string | null;
  duration?: number | null;
  elapsed: number;
  volume: number;
  progress: number;
  bit_depth?: number | null;
  sample_rate?: number | null;
  codec?: string | null;
  cover_url?: string | null;
  shuffle: boolean;
  repeat: "off" | "one" | "all";
  authenticated: boolean;
  queue: Track[];
  queue_index?: number | null;
}

export interface Track {
  id: number;
  title: string;
  duration: number;
  track_number?: number;
  artists: Artist[];
  album: Album;
  audio_quality?: string | null;
  explicit?: boolean;
}

export interface Artist {
  id: number;
  name: string;
}

export interface Album {
  id: number;
  title: string;
  cover_url?: string | null;
}

export interface FavAlbum {
  id: number;
  title: string;
  numberOfTracks: number;
  duration: number;
  artists: Artist[];
  coverUrl?: string | null;
}

export interface Playlist {
  uuid: string;
  title: string;
  numberOfTracks: number;
  duration: number;
  type: string;
  publicPlaylist?: boolean;
}

export interface Mix {
  id: string;
  title: string;
  subTitle?: string;
}

export interface Library {
  playlists: Playlist[];
  mixes: Mix[];
}

export interface PlayTrackRequest {
  id: number;
  title: string;
  artist: string;
  album: string;
  duration: number;
  cover_url?: string | null;
  audio_quality?: string | null;
}
