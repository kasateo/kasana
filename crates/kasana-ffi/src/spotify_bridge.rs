//! Spotify on Android, through the same crate the desktop plays it with. Sign-in, the library and
//! search are the desktop's own; playback hands the app an encrypted file and its key, which its
//! player decrypts as it reads.

use std::path::Path;
use std::sync::{Arc, OnceLock};

use music::{Album, MusicApi as _, MusicProvider as _, Playlist, SignInPrompt, Track};
use spotify::{SpotifyClient, SpotifyProvider};
use tokio::runtime::Runtime;

use crate::KasanaError;
use crate::auth::{AuthActionResult, StoredSession, save_session};
use crate::provider::{
    RemoteAlbum, RemoteArtist, RemoteArtistDetail, RemotePlaylist, RemoteSearchResults, RemoteTrack,
};

const PROVIDER: &str = "spotify";
const COVER_EDGE: u32 = 640;

/// Opens the sign-in page in the phone's browser.
#[uniffi::export(callback_interface)]
pub trait SpotifyBrowser: Send + Sync {
    fn open(&self, url: String);
}

/// What the player needs to stream a track: see [`spotify::Ticket`].
#[derive(uniffi::Record)]
pub struct SpotifyTicket {
    pub urls: Vec<String>,
    pub key: Vec<u8>,
    pub counter: Vec<u8>,
    pub header_bytes: u64,
}

/// Signs in with Spotify. Blocks until the browser comes back to this phone, or the attempt is
/// cancelled.
#[uniffi::export]
pub fn spotify_sign_in(data_dir: String, browser: Box<dyn SpotifyBrowser>) -> AuthActionResult {
    let signed = (|| {
        let provider = provider(&data_dir);
        let browser: Arc<dyn SpotifyBrowser> = Arc::from(browser);
        let prompt: music::PromptSink = Arc::new(move |prompt| {
            if let SignInPrompt::Url(url) = prompt {
                browser.open(url);
            }
        });
        runtime()?
            .block_on(provider.sign_in_account(prompt))
            .map_err(|error| format!("{error:#}"))?;
        // The rest of the app only asks whether a session is stored; the tokens are the crate's.
        let marker = StoredSession::Spotify {
            access_token: String::new(),
            refresh_token: String::new(),
            expires_at: 0,
        };
        save_session(&data_dir, PROVIDER, marker)
    })();
    AuthActionResult {
        ok: signed.is_ok(),
        error: signed.err(),
        pending: false,
        account_label: None,
    }
}

/// Stops a sign-in that is waiting for the browser.
#[uniffi::export]
pub fn spotify_cancel_sign_in(data_dir: String) {
    provider(&data_dir).abandon();
}

/// The keyed address of a track, for the phone's player. `quality` is the app's quality id.
#[uniffi::export]
pub fn spotify_ticket(
    data_dir: String,
    track_id: String,
    quality: String,
) -> Result<SpotifyTicket, KasanaError> {
    let quality = match quality.as_str() {
        "low" => music::Quality::Low,
        "normal" => music::Quality::Normal,
        _ => music::Quality::High,
    };
    let ticket = runtime()
        .map_err(network)?
        .block_on(provider(&data_dir).ticket(&track_id, quality))
        .map_err(|error| network(format!("{error:#}")))?;
    Ok(SpotifyTicket {
        urls: ticket.urls,
        key: ticket.key.to_vec(),
        counter: ticket.counter.to_vec(),
        header_bytes: ticket.header,
    })
}

pub(crate) fn sign_out(data_dir: &str) {
    provider(data_dir).sign_out();
}

pub(crate) fn library(data_dir: &str) -> Result<Vec<RemoteTrack>, KasanaError> {
    with_api(data_dir, async |api| Ok(tracks(api.saved_tracks().await?)))
}

pub(crate) fn playlists(data_dir: &str) -> Result<Vec<RemotePlaylist>, KasanaError> {
    with_api(data_dir, async |api| {
        Ok(api.playlists().await?.into_iter().map(playlist).collect())
    })
}

pub(crate) fn playlist_tracks(data_dir: &str, id: &str) -> Result<Vec<RemoteTrack>, KasanaError> {
    with_api(data_dir, async |api| {
        Ok(tracks(api.playlist_tracks(id).await?))
    })
}

pub(crate) fn album_tracks(data_dir: &str, id: &str) -> Result<Vec<RemoteTrack>, KasanaError> {
    with_api(data_dir, async |api| {
        Ok(tracks(api.album_tracks(id).await?))
    })
}

pub(crate) fn search(data_dir: &str, query: &str) -> Result<RemoteSearchResults, KasanaError> {
    with_api(data_dir, async |api| {
        let found = api.search_all(query).await;
        Ok(RemoteSearchResults {
            tracks: tracks(found.tracks?),
            albums: found
                .albums
                .unwrap_or_default()
                .into_iter()
                .map(album)
                .collect(),
            artists: found
                .artists
                .unwrap_or_default()
                .into_iter()
                .map(|artist| RemoteArtist {
                    id: artist.id.to_string(),
                    name: artist.name,
                    subtitle: String::new(),
                    artwork_url: artist.cover.map(cover),
                    provider: PROVIDER.to_owned(),
                })
                .collect(),
            playlists: found
                .playlists
                .unwrap_or_default()
                .into_iter()
                .map(playlist)
                .collect(),
        })
    })
}

pub(crate) fn artist(data_dir: &str, id: &str) -> Result<RemoteArtistDetail, KasanaError> {
    with_api(data_dir, async |api| {
        let artist = api.artist(id).await?;
        Ok(RemoteArtistDetail {
            artist: RemoteArtist {
                id: id.to_owned(),
                name: artist.name,
                subtitle: String::new(),
                artwork_url: artist.cover_large.map(cover),
                provider: PROVIDER.to_owned(),
            },
            top_tracks: tracks(artist.top_tracks),
            albums: artist.albums.into_iter().map(album).collect(),
            appears_on: Vec::new(),
            biography: artist.biography,
        })
    })
}

fn runtime() -> Result<&'static Runtime, String> {
    static RUNTIME: OnceLock<Option<Runtime>> = OnceLock::new();
    RUNTIME
        .get_or_init(|| {
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .ok()
        })
        .as_ref()
        .ok_or_else(|| "cannot start the Spotify runtime".to_owned())
}

/// The one provider, which keeps its sign-in under the app's own folder.
fn provider(data_dir: &str) -> &'static SpotifyProvider {
    static PROVIDER: OnceLock<SpotifyProvider> = OnceLock::new();
    PROVIDER.get_or_init(|| {
        folders::settle(Path::new(data_dir).join("spotify-home"));
        SpotifyProvider::from_env()
    })
}

fn with_api<T>(
    data_dir: &str,
    call: impl AsyncFnOnce(Arc<SpotifyClient>) -> anyhow::Result<T>,
) -> Result<T, KasanaError> {
    let provider = provider(data_dir);
    runtime().map_err(network)?.block_on(async {
        let api = provider
            .library()
            .await
            .map_err(|error| network(format!("{error:#}")))?
            .ok_or_else(|| KasanaError::NotSignedIn {
                provider: PROVIDER.to_owned(),
            })?;
        call(api)
            .await
            .map_err(|error| network(format!("{error:#}")))
    })
}

fn network(reason: String) -> KasanaError {
    KasanaError::Network { reason }
}

fn cover(cover: impl AsRef<str>) -> String {
    let cover = cover.as_ref();
    SpotifyProvider::thumbnail_at(cover, COVER_EDGE).unwrap_or_else(|| cover.to_owned())
}

fn tracks(tracks: Vec<Track>) -> Vec<RemoteTrack> {
    tracks
        .into_iter()
        .filter(|track| track.playable)
        .filter_map(|track| {
            Some(RemoteTrack {
                id: track.id?.to_string(),
                title: track.name,
                artist: track.artists.to_string(),
                album: track.album.to_string(),
                duration_ms: track.duration.as_millis() as u64,
                artwork_url: track.cover.map(cover),
                provider: PROVIDER.to_owned(),
            })
        })
        .collect()
}

fn album(album: Album) -> RemoteAlbum {
    RemoteAlbum {
        id: album.id.to_string(),
        title: album.name,
        artist: album.artists,
        year: u32::try_from(album.year).ok().filter(|year| *year > 0),
        artwork_url: album.cover.map(cover),
        provider: PROVIDER.to_owned(),
        release_type: format!("{:?}", album.release_type).to_lowercase(),
    }
}

fn playlist(playlist: Playlist) -> RemotePlaylist {
    RemotePlaylist {
        id: playlist.id.to_string(),
        title: playlist.name,
        subtitle: playlist.owner,
        track_count: playlist.track_count,
        artwork_url: playlist.cover.map(cover),
        provider: PROVIDER.to_owned(),
    }
}
