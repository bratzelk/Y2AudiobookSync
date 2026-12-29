//! One short-lived HTTPS listener per visit to the phone setup screen.
use openssl::{
    asn1::Asn1Time,
    bn::{BigNum, MsbOption},
    ec::{EcGroup, EcKey},
    hash::MessageDigest,
    nid::Nid,
    pkey::PKey,
    ssl::{SslAcceptor, SslMethod, SslVersion},
    x509::{extension::SubjectAlternativeName, X509NameBuilder, X509},
};
use reborn_core::AudiobookshelfRequest as Request;
use std::{
    io::{Read, Write},
    net::{Ipv4Addr, TcpListener},
    sync::mpsc::{self, Receiver, Sender},
    time::{Duration, Instant},
};

pub enum Update {
    Ready {
        url: String,
        pin: String,
        fingerprint: String,
    },
    Submit(Request),
    Failed(&'static str),
}

pub struct Pairing {
    events: Receiver<Update>,
    _cancel: Sender<()>,
}

impl Pairing {
    pub fn start() -> std::io::Result<Self> {
        let (tx, events) = mpsc::channel();
        let (cancel, stop) = mpsc::channel();
        std::thread::Builder::new()
            .name("abs-setup".into())
            .spawn(move || {
                if let Err(message) = serve(&tx, &stop, crate::share::own_address()) {
                    let _ = tx.send(Update::Failed(message));
                }
            })?;
        Ok(Self {
            events,
            _cancel: cancel,
        })
    }
    pub fn poll(&self) -> Option<Update> {
        match self.events.try_recv() {
            Ok(event) => Some(event),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => Some(Update::Failed("Phone setup stopped")),
        }
    }
}

fn identity(ip: Ipv4Addr) -> Result<(SslAcceptor, String, String), openssl::error::ErrorStack> {
    let group = EcGroup::from_curve_name(Nid::X9_62_PRIME256V1)?;
    let key = PKey::from_ec_key(EcKey::generate(&group)?)?;
    let mut cert = X509::builder()?;
    cert.set_version(2)?;
    let mut serial = BigNum::new()?;
    serial.rand(128, MsbOption::ONE, false)?;
    let number = serial.to_asn1_integer()?;
    cert.set_serial_number(&number)?;
    let mut name = X509NameBuilder::new()?;
    name.append_entry_by_text("CN", "Y2 Audiobookshelf")?;
    let name = name.build();
    cert.set_subject_name(&name)?;
    cert.set_issuer_name(&name)?;
    cert.set_pubkey(&key)?;
    let start = Asn1Time::days_from_now(0)?;
    let end = Asn1Time::days_from_now(1)?;
    cert.set_not_before(&start)?;
    cert.set_not_after(&end)?;
    let san = SubjectAlternativeName::new()
        .ip(&ip.to_string())
        .build(&cert.x509v3_context(None, None))?;
    cert.append_extension(san)?;
    cert.sign(&key, MessageDigest::sha256())?;
    let cert = cert.build();
    let digest = cert.digest(MessageDigest::sha256())?;
    let fingerprint = digest.iter().map(|b| format!("{b:02X}")).collect();
    let mut tls = SslAcceptor::mozilla_intermediate_v5(SslMethod::tls_server())?;
    tls.set_min_proto_version(Some(SslVersion::TLS1_2))?;
    tls.set_certificate(&cert)?;
    tls.set_private_key(&key)?;
    let mut random = [0; 4];
    openssl::rand::rand_bytes(&mut random)?;
    Ok((
        tls.build(),
        fingerprint,
        format!("{:06}", u32::from_be_bytes(random) % 1_000_000),
    ))
}

fn serve(
    tx: &Sender<Update>,
    stop: &Receiver<()>,
    ip: Option<Ipv4Addr>,
) -> Result<(), &'static str> {
    let ip = ip
        .filter(Ipv4Addr::is_private)
        .ok_or("Connect to a private Wi-Fi network")?;
    listen(tx, stop, ip)
}

fn listen(tx: &Sender<Update>, stop: &Receiver<()>, ip: Ipv4Addr) -> Result<(), &'static str> {
    let (tls, fingerprint, pin) = identity(ip).map_err(|_| "Could not create secure connection")?;
    let error = "Cannot open phone setup";
    let listener = TcpListener::bind((ip, 0)).map_err(|_| error)?;
    listener.set_nonblocking(true).map_err(|_| error)?;
    let host = listener.local_addr().map_err(|_| error)?.to_string();
    tx.send(Update::Ready {
        url: format!("https://{host}"),
        pin: pin.clone(),
        fingerprint,
    })
    .map_err(|_| error)?;
    let deadline = Instant::now() + Duration::from_secs(180);
    let mut attempts = 5;
    while Instant::now() < deadline
        && stop.recv_timeout(Duration::from_millis(50)) == Err(mpsc::RecvTimeoutError::Timeout)
    {
        let (socket, peer) = match listener.accept() {
            Ok(pair) => pair,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => continue,
            Err(_) => return Err(error),
        };
        if !matches!(peer.ip(),std::net::IpAddr::V4(ip) if ip.is_private() || ip.is_loopback()) {
            continue;
        }
        let timeout = Some(Duration::from_millis(500));
        socket.set_read_timeout(timeout).map_err(|_| error)?;
        socket.set_write_timeout(timeout).map_err(|_| error)?;
        let Ok(mut stream) = tls.accept(Connection {
            socket,
            stop,
            until: deadline.min(Instant::now() + Duration::from_secs(6)),
        }) else {
            continue;
        };
        let Some(page) = read_request(&mut stream, &host, deadline) else {
            continue;
        };
        if Instant::now() >= deadline || stop.try_recv() != Err(mpsc::TryRecvError::Empty) {
            break;
        }
        match page {
            Page::Form => reply(&mut stream, include_str!("setup.html")),
            Page::Submit(body) => {
                match credentials(&body, &pin) {
                    Some(request) => {
                        drop(listener);
                        reply(&mut stream,"Sent. Check the player for the sign-in result. You can close this tab.");
                        let _ = tx.send(Update::Submit(request));
                        return Ok(());
                    }
                    None => {
                        attempts -= 1;
                        reply(
                            &mut stream,
                            "Check the pairing code and form. Go back to retry.",
                        );
                        if attempts == 0 {
                            return Err("Too many attempts. Start setup again.");
                        }
                    }
                }
            }
        }
    }
    Err("Phone setup expired. Try again.")
}

// Bound the entire TLS exchange, including clients that trickle handshake bytes.
struct Connection<'a> {
    socket: std::net::TcpStream,
    stop: &'a Receiver<()>,
    until: Instant,
}
impl Connection<'_> {
    fn check(&self) -> std::io::Result<()> {
        if Instant::now() >= self.until || self.stop.try_recv() != Err(mpsc::TryRecvError::Empty) {
            return Err(std::io::ErrorKind::TimedOut.into());
        }
        Ok(())
    }
}
impl Read for Connection<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        loop {
            self.check()?;
            match self.socket.read(buf) {
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
                    ) =>
                {
                    continue
                }
                result => return result,
            }
        }
    }
}
impl Write for Connection<'_> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.check()?;
        self.socket.write(buf)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.socket.flush()
    }
}

enum Page {
    Form,
    Submit(Vec<u8>),
}

fn read_request(input: &mut impl Read, host: &str, deadline: Instant) -> Option<Page> {
    let mut data = vec![0; 16384];
    let mut used = 0;
    while Instant::now() < deadline && used < data.len() {
        let n = input.read(&mut data[used..]).ok()?;
        if n == 0 {
            return None;
        }
        used += n;
        let mut headers = [httparse::EMPTY_HEADER; 40];
        let mut req = httparse::Request::new(&mut headers);
        let httparse::Status::Complete(offset) = req.parse(&data[..used]).ok()? else {
            continue;
        };
        let header = |key: &str| {
            req.headers
                .iter()
                .find(|h| h.name.eq_ignore_ascii_case(key))
                .and_then(|h| std::str::from_utf8(h.value).ok())
        };
        if header("host")? != host || req.path? != "/" || header("transfer-encoding").is_some() {
            return None;
        }
        match req.method? {
            "GET" => return Some(Page::Form),
            "POST"
                if header("origin")? == format!("https://{host}")
                    && header("content-type")? == "application/x-www-form-urlencoded" => {}
            _ => return None,
        }
        let length = header("content-length")?.parse::<usize>().ok()?;
        if length > data.len() - offset {
            return None;
        }
        if used >= offset + length {
            return Some(Page::Submit(data[offset..offset + length].to_vec()));
        }
    }
    None
}

fn credentials(body: &[u8], pin: &str) -> Option<Request> {
    let fields = form_urlencoded::parse(body).collect::<std::collections::HashMap<_, _>>();
    let field = |key: &str| {
        fields
            .get(key)
            .map(|s| s.as_ref())
            .filter(|s| !s.is_empty())
    };
    let code = field("pin")?;
    if code.len() != pin.len() || !openssl::memcmp::eq(code.as_bytes(), pin.as_bytes()) {
        return None;
    }
    let server = field("server")?.trim().to_owned();
    super::Server::new(&server).ok()?;
    match field("method")? {
        "key" => Some(Request::ApiKey {
            server,
            key: field("key")?.trim().to_owned(),
        }),
        "password" => Some(Request::SignIn {
            server,
            username: field("username")?.trim().to_owned(),
            password: field("password")?.to_owned(),
        }),
        _ => None,
    }
}

fn reply(out: &mut impl Write, body: &str) {
    let _=write!(out,"HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; frame-ancestors 'none'; form-action 'self'; base-uri 'none'\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",body.len());
    let _ = out.flush();
}

#[cfg(test)]
mod tests {
    use super::*;
    use openssl::ssl::{SslConnector, SslVerifyMode};
    use std::net::TcpStream;

    #[test]
    fn form_requires_code_https_and_preserves_password() {
        let body=b"method=password&server=https%3A%2F%2Fbooks.test&username=reader&password=+a%26b+&pin=012345";
        assert!(credentials(body, "012346").is_none());
        assert!(
            matches!(credentials(body,"012345"),Some(Request::SignIn{password,..}) if password==" a&b ")
        );
        assert!(credentials(
            b"method=key&server=http://books.test&key=abc&pin=012345",
            "012345"
        )
        .is_none());
        let mut request=&b"POST / HTTP/1.1\r\nHost: player\r\nOrigin: https://other\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: 0\r\n\r\n"[..];
        assert!(read_request(
            &mut request,
            "player",
            Instant::now() + Duration::from_secs(1)
        )
        .is_none());
    }

    #[test]
    fn https_accepts_one_submission_with_the_displayed_certificate() {
        let (tx, rx) = mpsc::channel();
        let (_cancel, stop) = mpsc::channel();
        let thread = std::thread::spawn(move || listen(&tx, &stop, Ipv4Addr::LOCALHOST));
        let Update::Ready {
            url,
            pin,
            fingerprint,
        } = rx.recv_timeout(Duration::from_secs(5)).unwrap()
        else {
            panic!()
        };
        let host = url.strip_prefix("https://").unwrap();
        let mut client = SslConnector::builder(SslMethod::tls_client()).unwrap();
        client.set_verify_callback(SslVerifyMode::PEER, move |_, ctx| {
            let digest = ctx
                .current_cert()
                .unwrap()
                .digest(MessageDigest::sha256())
                .unwrap();
            digest
                .iter()
                .map(|b| format!("{b:02X}"))
                .collect::<String>()
                == fingerprint
        });
        let client = client.build();
        for code in ["wrong", &pin] {
            let socket = TcpStream::connect(host).unwrap();
            let mut tls = client.connect("127.0.0.1", socket).unwrap();
            let body = format!("method=key&server=https://books.test&key=testkey&pin={code}");
            write!(tls,"POST / HTTP/1.1\r\nHost: {host}\r\nOrigin: {url}\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\n\r\n{body}",body.len()).unwrap();
            let mut response = [0; 1024];
            let count = tls.read(&mut response).unwrap();
            assert!(std::str::from_utf8(&response[..count])
                .unwrap()
                .starts_with("HTTP/1.1 200"));
        }
        assert!(
            matches!(rx.recv_timeout(Duration::from_secs(3)).unwrap(),Update::Submit(Request::ApiKey{key,..}) if key=="testkey")
        );
        thread.join().unwrap().unwrap();
        assert!(TcpStream::connect(host).is_err());
    }
}
