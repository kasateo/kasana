# Privacy Policy

Kasana does not require a Kasana account. It does not collect or store users' music libraries, listening history, streaming credentials or personal profiles on any server of its own.

Kasana does reach the network on its own in a few cases: update checks, lyrics lookups and an anonymous usage ping. Everything else on this page happens only after the user does something that needs it, such as signing in to a service, turning a feature on, opening a shared link or opening the About page. This page lists every place Kasana sends data and what it sends.

## Anonymous usage ping

When Kasana starts and when it closes normally, it sends one HTTPS POST to kasana.kasateo.lol (/api/ping) with four fields: a random install id, the event ("start" or "stop"), the Kasana version and the operating system name. The install id is a random UUID made once on the first start and kept in a file called install-id next to settings.toml. It is not derived from the computer, the account or anything the user plays. No song data, paths, settings or accounts are sent. The server receives the request itself, so it sees the IP address like any web server does. The result is a simple counter of how many copies of Kasana are in use.

The ping is on by default and can be turned off with "Send anonymous usage ping" in the settings (About). With it off, nothing is sent. Failures are ignored, and the ping at close never holds the exit up by more than a second.

## Kasana Cloud

Kasana Cloud is an optional account at kasana.kasateo.lol. Nothing is sent to it until the user signs in or creates an account, which the first-launch step and the Kasana Cloud page of the settings offer. The account holds a username, a password the server keeps only as a hash, an optional 192x192 picture and, when the user syncs, a copy of settings.toml (up to 4 MB in all). Passwords, provider sign-ins and music libraries are never uploaded. The session token is kept in the same private folder as the providers' sign-ins and is never shown. The picture is cached on this device. Signing out deletes the token and the cached picture. Automatic sync is off by default.

## Update checks

Kasana asks GitHub (api.github.com) for the latest release when it starts and every six hours while it runs. With automatic updates on, it downloads the new release and its checksums from github.com. GitHub receives the request like it would from a web browser, along with the Kasana version.

Update checks are on by default on Windows and for copies that update themselves, such as the AppImage and the macOS app. They are off for copies installed through a package manager. They can be turned off with "Check for updates" in the settings. Switching the update channel checks once even when checks are off.

## Lyrics

Lyrics are on by default. While they are on, Kasana looks up lyrics for every song that plays and for the next one in the queue, whether or not the lyrics are on screen. Each enabled source receives the song's title and artist, and some also receive its album and length. Songs from local files are looked up too.

The sources on by default are:

- lrc.red, listed as "Apple Music" in the settings, which receives title, artist, album and length
- LRCLIB, which receives title and artist
- YouTube Music, searched as a guest with title and artist, even without a YouTube account
- Spotify, searched with title and artist through the signed-in account, only when a Spotify account is signed in

Kugou, NetEase and Genius are off by default. When turned on, they receive the title and artist. Subsonic, Jellyfin and Plex servers are asked only for lyrics of their own songs.

Lyrics can be turned off entirely, per source, or for local files alone in the settings. Offline mode stops all online lookups.

## Streaming and third-party services

When you use Spotify, Apple Music, YouTube Music, Deezer, Tidal, SoundCloud, Subsonic, Jellyfin, Plex or another online integration, Kasana communicates with that service as needed to provide what you asked for. Data handled by those services is subject to their own privacy policies and terms.

Some services are told what you play. Apple Music receives a report for every catalog song played. Subsonic, Jellyfin and Plex servers receive now-playing and stop reports with the playback position. To check that the network is up, Kasana opens a connection to the current service's host.

Plex and Jellyfin receive the computer's hostname as the device name with their requests, along with a random identifier Kasana keeps on the device. Plex sees the same identifier for every Plex account on the device, and Jellyfin gets a new one at each sign-in.

Signing in to YouTube Music, Apple Music, Deezer, SoundCloud or Plex opens the service's own sign-in page in a separate window that keeps no cookies or data after it closes. To play YouTube songs, Kasana may load a YouTube page in a hidden window of the same kind, where Google's own scripts check that playback comes from a real client.

## Protected playback

Apple Music songs and, on Linux, label releases on SoundCloud are encrypted, and playing them needs Google's Widevine module. When no browser on the device already has a copy, Kasana asks before downloading it from Google (update.googleapis.com), then shows Google's terms from the download and installs the module only once the user accepts them. Google receives the operating system and processor architecture. After Kasana installs the module, it asks Google for a newer version each time it starts.

Spotify plays through Spotify's own player program. Kasana asks before downloading it from Spotify (soloist-builds.spotifycdn.com) and afterwards downloads new versions without asking.

## Spotify Connect

When a Spotify account is signed in, Kasana shows up as a Spotify Connect device by default, so Spotify's apps can see what it plays and control it. To do this, Kasana sends Spotify a device name and a device identifier.

With the default naming, the device name contains the computer's hostname, as in "Kasana (my-laptop)". Every device signed in to the same Spotify account shows this name in its device list. The name can be changed to "Kasana" alone or to a custom name, and Spotify Connect can be turned off, in the settings.

The device identifier is created once and kept on the device, so Spotify sees the same identifier every time Kasana starts. Starting, joining or managing a Jam sends this identifier to Spotify too, or that of Spotify's player while it plays.

When Spotify's player is paired with an account, it announces itself on the local network.

## Google Cast

While YouTube Music is the current service, Kasana looks for Google Cast devices on the local network and asks each one it finds whether it can play YouTube. Casting to a device gives that device and YouTube a random identifier that Kasana keeps on the device. This is controlled by the same setting as Spotify Connect and is on by default.

## Kasana Sessions

Kasana Sessions lets people listen together. Kasana runs no Sessions server of its own, so a session works only through a server whose address the user types in the settings, and nothing is contacted until the user starts or joins a session.

While in a session, Kasana sends the server and every other member:

- the display name of the signed-in account, and its profile picture link when the service's pictures are public
- which services the user is signed in to
- the playing song and up to 100 upcoming songs, with their title, artists, album, length and ISRC, and their cover link when the service's covers are public
- whether playback is paused and where it is in the song

Local files are never shared with a session. Covers from Subsonic, Jellyfin and Plex are never sent, since their links carry the server's address, and for Subsonic and Plex its sign-in. Each member loads them through their own account instead.

## Shared links

Opening a spotify.link or Deezer short link (link.deezer.com, deezer.page.link or dzr.page.link), or a YouTube channel link written with an @ handle, makes Kasana fetch that link from its host to find out where it points. The host receives the request like it would from a web browser.

## SponsorBlock

SponsorBlock is off by default. When it is on, Kasana asks SponsorBlock (sponsor.ajay.app) which parts of a YouTube video to skip. The request carries only the first four characters of a hash of the video's ID, and SponsorBlock answers with every video it knows whose hash starts the same way. SponsorBlock can only narrow the video down to those, and it can tell which one it was when no other video shares the prefix.

## Discord rich presence

Discord rich presence is off by default. When it is turned on and Discord is running on the same computer, Kasana sends Discord the title, artist and album of the playing song, a link to its cover, and when it started. Discord shows this on the user's profile. By default the status also carries a button linking to the song on its provider. The settings can hide the song details, so the status only says that music is playing.

Discord can only show a cover it can download. When the song's own cover is not public, as for local files and Subsonic, Jellyfin or Plex songs, Kasana can upload a copy of the cover, at most 512 pixels wide, to a cover server whose address the user types in the settings. Kasana runs no cover server of its own, so nothing is uploaded until an address is set, and uploading can be turned off there too.

When the upload is off or fails, Kasana searches public catalogs for a cover by the song's artist and album, or its title when it has no album. It asks Deezer first, then iTunes, then MusicBrainz and the Cover Art Archive. For local files this search can be turned off in the settings.

## Scrobbling

Scrobbling is off until an account is linked in the settings. Kasana can scrobble to Last.fm, Libre.fm, ListenBrainz, a self-hosted Maloja server and teal.fm. A linked service receives the artist, title, album and length of each song played long enough to count, and when it was played. Last.fm, Libre.fm, ListenBrainz and teal.fm are also told which song is playing right now.

teal.fm has no server of its own to send listens to. Kasana signs in to the user's ATProto account, usually on Bluesky, with an app password and writes each listen and the current song as records in that account's repository. Those records are public, like posts, and teal.fm and any other ATProto app can read them. To find the account's server, Kasana looks the handle up on the handle's own domain, then on Bluesky's public API, and reads the account's identity document from the PLC directory or the domain of a `did:web` identity. To link each listen to a recording, Kasana also looks the song up on MusicBrainz by its ISRC, or by its title and artist.

The keys, tokens and app passwords that link these accounts are stored in Kasana's accounts folder next to the streaming sign-ins, in files on Linux and macOS only the user can read.

## About page

The About section of the settings loads the author's profile picture from kasateo.lol when it is opened.

## Authentication credentials

Authentication credentials used by Kasana are stored locally on the user's device.

Kasana does not transmit Spotify, Apple Music, YouTube Music, Deezer, Tidal, SoundCloud, or other provider credentials to Kasana-operated servers.

Credentials are sent only to the relevant third-party service when required for authentication or API requests.

## Local data

Kasana stores application data locally on the user's device, including settings, playback state, provider credentials, local-library information, and other application state required for the application to function correctly.

By default, Kasana keeps the songs you play on disk, so playing them again downloads nothing. This cache takes up to 2 GB, which can be changed in the settings, and Spotify keeps up to 1 GB more of its own files. Songs you download are kept until you remove them. Played and downloaded songs are encrypted with a key held in the operating system's keychain, or in a key file only the user can read when no keychain is available. Downloads from Subsonic, Jellyfin and Plex servers are the exception and are kept as ordinary audio files. Spotify's files stay encrypted under Spotify's own key. Turning off "Keep played songs" deletes the played songs and leaves downloads alone.

## Logs

Kasana may write diagnostic logs locally on the user's device.

These logs are not uploaded to Kasana-operated servers.

Users may choose to share logs manually when reporting bugs or requesting support.

## Changes to this policy

Material changes to this privacy policy will be published in the Kasana source repository.

## Contact

Privacy-related questions may be submitted through the Kasana GitHub repository:

https://github.com/kasateo/kasana
