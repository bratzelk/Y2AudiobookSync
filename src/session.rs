//! `Y2Linux` program interface 1. Power and app switching belong to the session.
use std::{
    io::{self, BufRead, BufReader, Write},
    os::unix::net::UnixStream,
    sync::mpsc::{self, Receiver, TryRecvError},
};

pub struct Session {
    stream: UnixStream,
    events: Receiver<bool>,
    awake: bool,
}

impl Session {
    pub fn open(stream: UnixStream) -> io::Result<Self> {
        let reader = BufReader::new(stream.try_clone()?);
        let (send, events) = mpsc::sync_channel(8);
        std::thread::Builder::new()
            .name("session".into())
            .spawn(move || {
                for line in reader.lines().map_while(Result::ok) {
                    let Ok(message) = serde_json::from_str::<serde_json::Value>(&line) else {
                        continue;
                    };
                    let off = match message["event"].as_str() {
                        Some("screen_off") => true,
                        Some("screen_on") => false,
                        _ => continue,
                    };
                    if send.send(off).is_err() {
                        break;
                    }
                }
            })?;
        Ok(Self {
            stream,
            events,
            awake: false,
        })
    }

    pub fn ready(&mut self) -> io::Result<()> {
        writeln!(self.stream, "{{\"op\":\"ready\"}}")
    }

    pub fn poll(&self) -> Result<Option<bool>, String> {
        match self.events.try_recv() {
            Ok(off) => Ok(Some(off)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err("Player session closed".into()),
        }
    }

    pub fn released(&mut self) -> io::Result<()> {
        writeln!(self.stream, "{{\"op\":\"screen_is_off\"}}")
    }

    pub fn keep_awake(&mut self, on: bool) -> io::Result<()> {
        if self.awake != on {
            writeln!(self.stream, "{{\"op\":\"keep_awake\",\"on\":{on}}}")?;
            self.awake = on;
        }
        Ok(())
    }
}
