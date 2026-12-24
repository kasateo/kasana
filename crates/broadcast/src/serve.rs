//! The web server behind the page. It speaks just enough HTTP for one page: `GET` of the page,
//! its fonts, the cover, and the stream of events a page listens to.

use std::fmt::Write as _;
use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Semaphore, watch};
use tokio::time::{sleep, timeout};

use crate::{Feed, Font};

const PAGE: &str = include_str!("../page/index.html");
/// How many connections are served at once. A page holds one and asks for its files on others.
const CONNECTIONS: usize = 48;
/// The longest request that is read, and how long one may take to arrive.
const LONGEST: usize = 8 * 1024;
const PATIENCE: Duration = Duration::from_secs(5);
/// How often a quiet stream is written to, so a page that went away is noticed.
const HEARTBEAT: Duration = Duration::from_secs(12);
/// How long the server rests after it could not take a connection.
const REST: Duration = Duration::from_millis(200);
/// How long a page waits before it connects again, in milliseconds.
const RETRY: u32 = 1_000;
/// The page runs its own script and style and reaches nothing but this server.
const POLICY: &str = "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; \
                      img-src 'self'; font-src 'self'; connect-src 'self'; base-uri 'none'; \
                      form-action 'none'";

type Fonts = Arc<[Font]>;

/// Serves every connection until the task is stopped, which closes them all.
pub(crate) async fn run(
    listener: TcpListener,
    port: u16,
    feed: watch::Receiver<Feed>,
    fonts: Fonts,
) {
    let room = Arc::new(Semaphore::new(CONNECTIONS));
    let mut open = tokio::task::JoinSet::new();
    loop {
        // finished connections are let go of as new ones come
        while open.try_join_next().is_some() {}
        let stream = match listener.accept().await {
            Ok((stream, _)) => stream,
            Err(error) => {
                log::warn!("broadcast: cannot take a connection: {error}");
                sleep(REST).await;
                continue;
            }
        };
        let Ok(place) = room.clone().try_acquire_owned() else {
            continue;
        };
        let (feed, fonts) = (feed.clone(), fonts.clone());
        open.spawn(async move {
            // a page that hangs up mid-answer is nothing to report
            let _ = answer(stream, port, feed, fonts).await;
            drop(place);
        });
    }
}

async fn answer(
    mut stream: TcpStream,
    port: u16,
    feed: watch::Receiver<Feed>,
    fonts: Fonts,
) -> std::io::Result<()> {
    stream.set_nodelay(true)?;
    let Ok(request) = timeout(PATIENCE, read(&mut stream)).await else {
        return Ok(());
    };
    let Some(request) = request? else {
        return refuse(&mut stream, "400 Bad Request").await;
    };
    // Another website that points a name of its own at this computer would send that name.
    if !request.names(port) {
        return refuse(&mut stream, "403 Forbidden").await;
    }
    if request.method != "GET" {
        return refuse(&mut stream, "405 Method Not Allowed").await;
    }
    let path = request.path.split(['?', '#']).next().unwrap_or_default();
    match path {
        "/" => {
            send(
                &mut stream,
                "text/html; charset=utf-8",
                false,
                PAGE.as_bytes(),
            )
            .await
        }
        "/events" => tell(stream, feed).await,
        _ if path.starts_with("/cover/") => {
            let cover = feed.borrow().cover.value.clone();
            match cover {
                Some(cover) => send(&mut stream, cover.kind, false, &cover.bytes).await,
                None => refuse(&mut stream, "404 Not Found").await,
            }
        }
        _ => {
            let name = path.strip_prefix("/font/").unwrap_or_default();
            match fonts.iter().find(|font| font.name == name) {
                Some(font) => send(&mut stream, "font/ttf", true, &font.bytes).await,
                None => refuse(&mut stream, "404 Not Found").await,
            }
        }
    }
}

/// The parts of a request that matter here.
struct Request {
    method: String,
    path: String,
    host: String,
}

impl Request {
    fn parse(head: &str) -> Option<Self> {
        let mut lines = head.split("\r\n");
        let mut first = lines.next()?.split(' ');
        let (method, path) = (first.next()?, first.next()?);
        first
            .next()
            .filter(|version| version.starts_with("HTTP/1."))?;
        let host = lines
            .filter_map(|line| line.split_once(':'))
            .find(|(name, _)| name.eq_ignore_ascii_case("host"))
            .map(|(_, host)| host.trim());
        Some(Self {
            method: method.to_owned(),
            path: path.to_owned(),
            host: host?.to_owned(),
        })
    }

    /// Whether the request was meant for this computer's own address.
    fn names(&self, port: u16) -> bool {
        let Some((host, asked)) = self.host.rsplit_once(':') else {
            return false;
        };
        asked == port.to_string() && (host == "127.0.0.1" || host.eq_ignore_ascii_case("localhost"))
    }
}

/// Reads one request, `None` when what arrived is none or is too long.
async fn read(stream: &mut (impl AsyncRead + Unpin)) -> std::io::Result<Option<Request>> {
    let mut held = Vec::with_capacity(1024);
    let mut chunk = [0; 1024];
    loop {
        let count = stream.read(&mut chunk).await?;
        if count == 0 {
            return Ok(None);
        }
        held.extend_from_slice(&chunk[..count]);
        if let Some(end) = held.windows(4).position(|window| window == b"\r\n\r\n") {
            let head = std::str::from_utf8(&held[..end]);
            return Ok(head.ok().and_then(Request::parse));
        }
        if held.len() > LONGEST {
            return Ok(None);
        }
    }
}

async fn send(
    stream: &mut (impl AsyncWrite + Unpin),
    kind: &str,
    keeps: bool,
    body: &[u8],
) -> std::io::Result<()> {
    let cache = match keeps {
        true => "max-age=86400",
        false => "no-store",
    };
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: {cache}\r\n\
         Content-Security-Policy: {POLICY}\r\nX-Content-Type-Options: nosniff\r\n\
         Cross-Origin-Resource-Policy: same-origin\r\nX-Frame-Options: DENY\r\n\
         Connection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes()).await?;
    stream.write_all(body).await?;
    stream.shutdown().await
}

async fn refuse(stream: &mut (impl AsyncWrite + Unpin), status: &str) -> std::io::Result<()> {
    let head = format!("HTTP/1.1 {status}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    stream.write_all(head.as_bytes()).await?;
    stream.shutdown().await
}

/// The versions of the parts a page was last sent.
#[derive(Default)]
struct Sent {
    look: Option<u64>,
    song: Option<u64>,
    lines: Option<u64>,
    clock: Option<u64>,
    cover: Option<u64>,
    levels: Option<u64>,
}

impl Sent {
    /// The events for everything in `feed` the page has not seen, in the order it needs them.
    fn news(&mut self, feed: &Feed) -> String {
        let mut events = String::new();
        let mut put = |name: &str, seen: &mut Option<u64>, version: u64, data: &str| {
            if seen.replace(version) != Some(version) && !data.is_empty() {
                let _ = write!(events, "event: {name}\ndata: {data}\n\n");
            }
        };
        put("look", &mut self.look, feed.look.version, &feed.look.value);
        put("song", &mut self.song, feed.song.version, &feed.song.value);
        let cover = match &feed.cover.value {
            Some(_) => format!("\"/cover/{}\"", feed.cover.version),
            None => "null".to_owned(),
        };
        put("cover", &mut self.cover, feed.cover.version, &cover);
        put(
            "lines",
            &mut self.lines,
            feed.lines.version,
            &feed.lines.value,
        );
        let clock = feed.clock.value;
        let clock = format!(
            "{{\"playing\":{},\"at\":{}}}",
            clock.playing,
            clock.now().as_millis()
        );
        put("clock", &mut self.clock, feed.clock.version, &clock);
        let levels = &feed.levels;
        put("levels", &mut self.levels, levels.version, &levels.value);
        events
    }
}

/// Keeps a page told about every change until it goes away.
async fn tell(stream: TcpStream, mut feed: watch::Receiver<Feed>) -> std::io::Result<()> {
    let (mut from, mut to) = stream.into_split();
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\n\
         X-Content-Type-Options: nosniff\r\nCross-Origin-Resource-Policy: same-origin\r\n\
         Connection: close\r\n\r\nretry: {RETRY}\n\n"
    );
    to.write_all(head.as_bytes()).await?;
    let mut sent = Sent::default();
    let mut ignored = [0; 64];
    loop {
        let news = {
            let feed = feed.borrow_and_update();
            sent.news(&feed)
        };
        if !news.is_empty() {
            to.write_all(news.as_bytes()).await?;
        }
        tokio::select! {
            changed = feed.changed() => {
                if changed.is_err() {
                    return Ok(());
                }
            }
            read = from.read(&mut ignored) => {
                if read? == 0 {
                    return Ok(());
                }
            }
            () = sleep(HEARTBEAT) => to.write_all(b": \n\n").await?,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Look, Server, Song};

    async fn ask(port: u16, request: &str) -> Vec<u8> {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
        stream.write_all(request.as_bytes()).await.unwrap();
        let mut answer = Vec::new();
        stream.read_to_end(&mut answer).await.unwrap();
        answer
    }

    async fn get(port: u16, path: &str, host: &str) -> String {
        let request = format!("GET {path} HTTP/1.1\r\nHost: {host}:{port}\r\n\r\n");
        String::from_utf8_lossy(&ask(port, &request).await).into_owned()
    }

    /// Reads events until `wanted` came.
    async fn until(stream: &mut TcpStream, wanted: &str) -> String {
        let mut held = String::new();
        let mut chunk = [0; 1024];
        while !held.contains(wanted) {
            let read = timeout(PATIENCE, stream.read(&mut chunk)).await;
            let count = read
                .unwrap_or_else(|_| panic!("no {wanted:?} in {held}"))
                .unwrap();
            assert!(count > 0, "closed after {held}");
            held.push_str(&String::from_utf8_lossy(&chunk[..count]));
        }
        held
    }

    fn song(title: &str) -> Song {
        Song {
            title: title.to_owned(),
            artist: "Someone".to_owned(),
            length: 180_000,
        }
    }

    #[tokio::test]
    async fn only_this_computer_by_its_own_name_is_answered() {
        let server = Server::start(0, Vec::new()).await.unwrap();
        let port = server.port();
        assert!(
            get(port, "/?preview", "127.0.0.1")
                .await
                .starts_with("HTTP/1.1 200")
        );
        assert!(
            get(port, "/", "LOCALHOST")
                .await
                .starts_with("HTTP/1.1 200")
        );
        // a website that resolves its own name to this computer
        assert!(
            get(port, "/", "example.com")
                .await
                .starts_with("HTTP/1.1 403")
        );
        assert!(
            get(port, "/nothing", "127.0.0.1")
                .await
                .starts_with("HTTP/1.1 404")
        );
        assert!(
            get(port, "/cover/1", "127.0.0.1")
                .await
                .starts_with("HTTP/1.1 404")
        );
        let posted = format!("POST / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n");
        assert!(ask(port, &posted).await.starts_with(b"HTTP/1.1 405"));
        assert!(
            ask(port, "nonsense\r\n\r\n")
                .await
                .starts_with(b"HTTP/1.1 400")
        );
        let long = format!("GET /{} HTTP/1.1\r\n", "a".repeat(LONGEST * 2));
        assert!(!ask(port, &long).await.starts_with(b"HTTP/1.1 200"));
    }

    #[tokio::test]
    async fn a_page_hears_of_what_plays_and_of_every_change() {
        let server = Server::start(0, Vec::new()).await.unwrap();
        server.look(&Look::default());
        server.song(Some(&song("One")));
        server.cover(vec![0xFF, 0xD8, 0xFF, 1, 2, 3]);
        server.clock(true, Duration::from_secs(61));

        let mut page = TcpStream::connect(("127.0.0.1", server.port()))
            .await
            .unwrap();
        let request = format!(
            "GET /events HTTP/1.1\r\nHost: localhost:{}\r\n\r\n",
            server.port()
        );
        page.write_all(request.as_bytes()).await.unwrap();
        let first = until(&mut page, "event: clock").await;
        assert!(first.contains("\"style\":\"card\"") && first.contains("\"title\":\"One\""));
        let cover = first
            .split("\"/cover/")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        let answer = get(server.port(), &format!("/cover/{cover}"), "127.0.0.1").await;
        assert!(answer.contains("image/jpeg"));

        // a new song takes the cover and the lyrics of the last one away
        server.song(Some(&song("Two\nlines")));
        let next = until(&mut page, "event: lines").await;
        assert!(next.contains("Two\\nlines") && next.contains("event: cover\ndata: null"));
        assert!(!next.contains("event: look"));

        // the same levels again are nothing to tell
        server.levels([&[0.5, 2.], &[0., 0.254]]);
        until(&mut page, "event: levels\ndata: [[50,100],[0,25]]").await;
        server.levels([&[0.5, 2.], &[0., 0.254]]);
        server.clock(false, Duration::ZERO);
        let quiet = until(&mut page, "event: clock").await;
        assert!(!quiet.contains("event: levels"));
        assert_eq!(server.pages(), 1);
        drop(page);
    }

    #[tokio::test]
    async fn a_page_opened_late_gets_the_time_as_it_is_now() {
        let server = Server::start(0, Vec::new()).await.unwrap();
        server.clock(true, Duration::from_secs(10));
        sleep(Duration::from_millis(60)).await;
        let news = Sent::default().news(&server.feed.borrow());
        let at: u64 = news
            .split("\"at\":")
            .nth(1)
            .and_then(|rest| rest.split('}').next())
            .and_then(|at| at.parse().ok())
            .unwrap();
        assert!((10_050..12_000).contains(&at), "{at}");
    }
}
