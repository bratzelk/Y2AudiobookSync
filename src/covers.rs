//! Fetch one visible cover at a time. Decode off the input thread.
use crate::ui::App;
use reborn_graphics::{Renderer, THUMB_SIZE};
use reborn_platform::audiobookshelf::worker::{Command, Worker};
use std::{fs::File, io::Write, os::fd::AsRawFd, path::PathBuf, thread::JoinHandle};

fn decode(bytes: &[u8]) -> Option<Vec<u8>> {
    let fd = rustix::fs::memfd_create("audiobook-cover", rustix::fs::MemfdFlags::CLOEXEC).ok()?;
    let mut file = File::from(fd);
    file.write_all(bytes).ok()?;
    let path = PathBuf::from(format!("/proc/self/fd/{}", file.as_raw_fd()));
    let mut pixels = reborn_media::external_artwork(&path, u32::try_from(THUMB_SIZE).ok()?).ok()?;
    reborn_ui::art::round_corners(&mut pixels, THUMB_SIZE);
    Some(pixels)
}

#[derive(Default)]
pub struct Covers {
    sequence: u64,
    fetching: bool,
    decoding: Option<(String, JoinHandle<Option<Vec<u8>>>)>,
}

impl Covers {
    pub fn received(&mut self, item: String, result: Result<Vec<u8>, String>) {
        self.fetching = false;
        if let Ok(bytes) = result {
            if let Ok(job) = std::thread::Builder::new()
                .name("cover".into())
                .spawn(move || decode(&bytes))
            {
                self.decoding = Some((item, job));
            }
        }
    }

    pub fn tick(&mut self, app: &mut App, worker: &Worker, renderer: &mut Renderer) -> bool {
        if self.fetching {
            return false;
        }
        if self
            .decoding
            .as_ref()
            .is_some_and(|(_, job)| !job.is_finished())
        {
            return false;
        }
        let mut dirty = false;
        if let Some((item, job)) = self.decoding.take() {
            if let Ok(Some(pixels)) = job.join() {
                if app.ui.audiobookshelf.cover_requested.contains(&item)
                    && renderer.upload_thumb(self.sequence, &pixels).is_ok()
                {
                    app.attach(item, self.sequence);
                    app.ui.set_resident_thumbs(renderer.resident_thumbs());
                    dirty = true;
                }
            }
        }
        if let Some(item) = app.next_cover() {
            self.sequence = self.sequence.wrapping_add(1);
            if worker
                .submit(Command::ListCover {
                    request: self.sequence,
                    item: item.clone(),
                })
                .is_ok()
            {
                self.fetching = true;
                app.ui.audiobookshelf.cover_requested.insert(item);
            }
        }
        dirty
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires Reborn's FFmpeg library (enable reborn-media/build-media on Linux)"]
    fn decode_server_images_in_memory() {
        let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/fixtures");
        for ext in ["jpg", "png", "webp"] {
            let data = std::fs::read(fixtures.join(format!("artwork-external.{ext}"))).unwrap();
            let pixels = decode(&data).unwrap();
            assert_eq!(pixels.len(), THUMB_SIZE * THUMB_SIZE * 4);
            assert_eq!(pixels[3], 0);
            assert_eq!(
                pixels[(THUMB_SIZE / 2 * THUMB_SIZE + THUMB_SIZE / 2) * 4 + 3],
                255
            );
        }
        assert!(decode(&[1, 2, 3]).is_none());
    }
}
