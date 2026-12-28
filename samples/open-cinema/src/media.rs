use crate::catalog::{FILMS, LIVE, asset};
use std::{
    fs,
    io::{self, Read},
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
    time::{SystemTime, UNIX_EPOCH},
};

pub const FPS: u32 = 24;

// Publish five one-second ranges starting at `first`, marking the seam when the video loops.
fn playlist(first: u64) -> String {
    let ranges: Vec<_> = include_str!("../assets/film/bunny.m3u8")
        .lines()
        .filter(|line| line.starts_with("#EXT-X-BYTERANGE:"))
        .collect();
    let len = ranges.len() as u64;
    let mut body = format!(
        "#EXTM3U\n#EXT-X-VERSION:4\n#EXT-X-TARGETDURATION:1\n#EXT-X-MEDIA-SEQUENCE:{first}\n#EXT-X-DISCONTINUITY-SEQUENCE:{}\n",
        first / len
    );
    for n in first..first + 5 {
        if n != first && n.is_multiple_of(len) {
            body.push_str("#EXT-X-DISCONTINUITY\n");
        }
        body.push_str("#EXTINF:1.0,\n");
        body.push_str(ranges[(n % len) as usize]);
        body.push_str("\nbunny.ts\n");
    }
    body
}

struct Broadcast {
    dir: tempfile::TempDir,
    sequence: u64,
}

impl Broadcast {
    fn start() -> io::Result<Self> {
        let dir = tempfile::tempdir()?;
        fs::copy(asset("film/bunny.ts"), dir.path().join("bunny.ts"))?;
        let mut channel = Self { dir, sequence: 0 };
        channel.update()?;
        Ok(channel)
    }

    fn update(&mut self) -> io::Result<()> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        if now != self.sequence {
            let base = self.dir.path();
            fs::write(base.join("next"), playlist(now))?;
            fs::rename(base.join("next"), base.join("live.m3u8"))?;
            self.sequence = now;
        }
        Ok(())
    }
}

#[cfg(riteui_ai_native)]
type Pixels = std::sync::Arc<memmap2::MmapMut>;
#[cfg(not(riteui_ai_native))]
type Pixels = Vec<u8>;

pub struct Decoder {
    child: Child,
    live: Option<Broadcast>,
    pub frames: Receiver<Pixels>,
    pub size: (u32, u32),
}

impl Decoder {
    pub fn open(id: usize, start: u32, viewport_width: i32) -> io::Result<Self> {
        let units = viewport_width.clamp(16, 960) as u32 / 16;
        let (width, height) = (units * 16, units * 9);
        let live = (id == LIVE).then(Broadcast::start).transpose()?;
        let mut cmd = Command::new("ffmpeg");
        cmd.args([
            "-nostdin",
            "-loglevel",
            "error",
            "-threads",
            "2",
            "-protocol_whitelist",
            "file",
        ]);
        if let Some(channel) = &live {
            cmd.args(["-live_start_index", "-2", "-i"])
                .arg(channel.dir.path().join("live.m3u8"));
        } else {
            let file = FILMS[id]
                .file
                .ok_or_else(|| io::Error::other("no local clip"))?;
            cmd.arg("-ss")
                .arg(start.to_string())
                .arg("-i")
                .arg(asset(&format!("film/{file}")));
        }
        let mut child = cmd.args(["-an", "-vf", &format!("scale={width}:{height}:force_original_aspect_ratio=decrease,pad={width}:{height}:(ow-iw)/2:(oh-ih)/2"),
                            "-pix_fmt", "rgba", "-f", "rawvideo", "pipe:1"])
            .stdin(Stdio::null()).stdout(Stdio::piped()).spawn()?;
        let mut out = child.stdout.take().unwrap();
        let (tx, frames) = mpsc::sync_channel(if cfg!(riteui_ai_native) { 1 } else { 2 });
        let decoder = Self {
            child,
            live,
            frames,
            size: (width, height),
        };
        thread::Builder::new().spawn(move || {
            let len = (width * height * 4) as usize;
            #[cfg(riteui_ai_native)]
            let mut pool = Vec::new();
            loop {
                #[cfg(riteui_ai_native)]
                let frame = {
                    use std::sync::Arc;
                    // Only reuse a mapping once both the queue and renderer have released it.
                    let slot = match pool.iter_mut().find(|p| Arc::strong_count(p) == 1) {
                        Some(slot) => slot,
                        None => {
                            let Ok(bytes) = memmap2::MmapMut::map_anon(len) else {
                                break;
                            };
                            pool.push(Arc::new(bytes));
                            pool.last_mut().unwrap()
                        }
                    };
                    if out.read_exact(Arc::get_mut(slot).unwrap()).is_err() {
                        break;
                    }
                    slot.clone()
                };
                #[cfg(not(riteui_ai_native))]
                let frame = {
                    let mut bytes = vec![0; len];
                    if out.read_exact(&mut bytes).is_err() {
                        break;
                    }
                    bytes
                };
                if tx.send(frame).is_err() {
                    break;
                }
            }
        })?;
        Ok(decoder)
    }

    pub fn refresh(&mut self) -> io::Result<()> {
        if let Some(channel) = &mut self.live {
            channel.update()?;
        }
        Ok(())
    }

    pub fn finished(&mut self) -> bool {
        self.child.wait().is_ok_and(|status| status.success())
    }
}

impl Drop for Decoder {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::SECONDS;
    use std::time::Duration;

    #[test]
    fn moving_window_handles_the_loop_boundary() {
        let n = SECONDS as u64;
        let end = playlist(n - 1);
        assert!(end.contains("#EXT-X-MEDIA-SEQUENCE:27\n"));
        assert_eq!(end.matches("#EXT-X-DISCONTINUITY\n").count(), 1);
        let next = playlist(n);
        assert!(next.contains("#EXT-X-DISCONTINUITY-SEQUENCE:1\n"));
        assert!(!next.contains("#EXT-X-ENDLIST"));
        assert_eq!(next.matches("bunny.ts").count(), 5);
        assert_eq!(
            end.split("#EXT-X-DISCONTINUITY\n").nth(1).unwrap(),
            next.splitn(6, '\n')
                .last()
                .unwrap()
                .rsplit_once("#EXTINF:")
                .unwrap()
                .0
        );
    }

    #[test]
    fn pip_decodes_at_the_displayed_width() {
        let decoder = Decoder::open(0, 0, 640).unwrap();
        assert_eq!(decoder.size, (640, 360));
        let first = decoder.frames.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(first.len(), 640 * 360 * 4);
    }

    #[cfg(riteui_ai_native)]
    #[test]
    fn decoder_reuses_released_mappings_without_overwriting_a_held_frame() {
        let decoder = Decoder::open(0, 0, 320).unwrap();
        let read = || decoder.frames.recv_timeout(Duration::from_secs(5)).unwrap();
        let first = read();
        let saved = first.to_vec();
        let mut addresses = std::collections::HashSet::new();
        for _ in 1..FPS {
            let frame = read();
            assert!(!std::sync::Arc::ptr_eq(&first, &frame));
            addresses.insert(frame.as_ptr());
        }
        assert_eq!(&first[..], saved);
        assert!(addresses.len() <= 3);
    }

    #[test]
    fn decode_seek_and_clean_up() {
        for id in 0..=LIVE {
            let mut decoder =
                Decoder::open(id, if id == LIVE { 0 } else { SECONDS - 1 }, crate::W).unwrap();
            assert_eq!(decoder.size, (960, 540));
            let path = decoder.live.as_ref().map(|c| c.dir.path().to_owned());
            let read = || decoder.frames.recv_timeout(Duration::from_secs(5)).unwrap();
            let first = read();
            assert!(first.as_chunks::<4>().0.iter().any(|pixel| pixel[0] > 30));
            let mut last = read();
            for _ in 2..FPS {
                last = read();
            }
            assert!(first[..] != last[..], "still frame in {id}");
            if id != LIVE {
                assert!(decoder.frames.recv_timeout(Duration::from_secs(3)).is_err());
                assert!(decoder.finished());
            }
            drop(decoder);
            assert!(path.is_none_or(|p| !p.exists()));
        }
    }
}
