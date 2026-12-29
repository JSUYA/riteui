//! Tizen MM Player owns decoding and timing. Only the UI thread touches MediaSource.
use super::yuv::{HEIGHT, WIDTH};
use super::*;
use std::{
    collections::BTreeMap,
    ffi::{CString, c_char, c_int, c_void},
    ptr,
    rc::Rc,
    sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};

type Handle = *mut c_void;
type Callback = Option<extern "C" fn(Handle)>;

#[link(name = "capi-media-player")]
unsafe extern "C" {
    fn player_create(out: *mut Handle) -> c_int;
    fn player_set_uri(p: Handle, uri: *const c_char) -> c_int;
    fn player_set_display(p: Handle, mode: c_int, display: Handle) -> c_int;
    fn player_set_media_packet_video_frame_decoded_cb(
        p: Handle,
        cb: extern "C" fn(Handle, Handle),
        data: Handle,
    ) -> c_int;
    fn player_prepare_async(p: Handle, cb: Callback, data: Handle) -> c_int;
    fn player_get_state(p: Handle, state: *mut c_int) -> c_int;
    fn player_set_looping(p: Handle, looping: bool) -> c_int;
    fn player_set_play_position(
        p: Handle,
        ms: c_int,
        accurate: bool,
        cb: Callback,
        data: Handle,
    ) -> c_int;
    fn player_get_play_position(p: Handle, ms: *mut c_int) -> c_int;
    fn player_start(p: Handle) -> c_int;
    fn player_pause(p: Handle) -> c_int;
    fn player_stop(p: Handle) -> c_int;
    fn player_unprepare(p: Handle) -> c_int;
    fn player_unset_media_packet_video_frame_decoded_cb(p: Handle) -> c_int;
    fn player_destroy(p: Handle) -> c_int;
}

#[link(name = "capi-media-tool")]
unsafe extern "C" {
    fn media_packet_get_format(packet: Handle, format: *mut Handle) -> c_int;
    fn media_format_get_video_info(
        format: Handle,
        mime: *mut c_int,
        w: *mut c_int,
        h: *mut c_int,
        avg: *mut c_int,
        max: *mut c_int,
    ) -> c_int;
    fn media_format_unref(format: Handle) -> c_int;
    fn media_packet_get_buffer_size(packet: Handle, size: *mut u64) -> c_int;
    fn media_packet_get_buffer_data_ptr(packet: Handle, data: *mut Handle) -> c_int;
    fn media_packet_get_tbm_surface(packet: Handle, surface: *mut Handle) -> c_int;
    fn media_packet_destroy(packet: Handle) -> c_int;
}

const TBM_SURF_PLANE_MAX: usize = 4;
const TBM_SURF_OPTION_READ: c_int = 1;

#[repr(C)]
#[derive(Clone, Copy)]
struct TbmSurfacePlane {
    ptr: *mut u8,
    size: u32,
    offset: u32,
    stride: u32,
    reserved1: Handle,
    reserved2: Handle,
    reserved3: Handle,
}

#[repr(C)]
struct TbmSurfaceInfo {
    width: u32,
    height: u32,
    format: u32,
    bpp: u32,
    size: u32,
    num_planes: u32,
    planes: [TbmSurfacePlane; TBM_SURF_PLANE_MAX],
    reserved4: Handle,
    reserved5: Handle,
    reserved6: Handle,
}

#[link(name = "tbm")]
unsafe extern "C" {
    fn tbm_surface_map(surface: Handle, opt: c_int, info: *mut TbmSurfaceInfo) -> c_int;
    fn tbm_surface_unmap(surface: Handle) -> c_int;
}

const Y_LUT: [i32; 256] = {
    let mut table = [0; 256];
    let mut i = 0;
    while i < 256 {
        let y = if i > 16 { (i as i32 - 16) * 298 } else { 0 };
        table[i] = y + 128;
        i += 1;
    }
    table
};

fn convert_i420_planes(
    y_plane: &[u8],
    y_stride: usize,
    u_plane: &[u8],
    u_stride: usize,
    v_plane: &[u8],
    v_stride: usize,
    w: usize,
    h: usize,
    dst: &mut [u8],
) -> bool {
    let uv_w = w / 2;
    let uv_h = h / 2;
    if w == 0
        || h == 0
        || y_stride < w
        || u_stride < uv_w
        || v_stride < uv_w
        || y_plane.len() < (h - 1) * y_stride + w
        || u_plane.len() < (uv_h - 1) * u_stride + uv_w
        || v_plane.len() < (uv_h - 1) * v_stride + uv_w
        || dst.len() < w * h * 4
    {
        return false;
    }
    for uv_row in 0..uv_h {
        let row0 = uv_row * 2;
        let y0 = &y_plane[row0 * y_stride..row0 * y_stride + w];
        let y1 = &y_plane[(row0 + 1) * y_stride..(row0 + 1) * y_stride + w];
        let u_row = &u_plane[uv_row * u_stride..uv_row * u_stride + uv_w];
        let v_row = &v_plane[uv_row * v_stride..uv_row * v_stride + uv_w];
        let (out0, out1) = dst[row0 * w * 4..(row0 + 2) * w * 4].split_at_mut(w * 4);
        for uv_col in 0..uv_w {
            let u = i32::from(u_row[uv_col]) - 128;
            let v = i32::from(v_row[uv_col]) - 128;
            let cr_r = 409 * v;
            let cb_cr_g = -100 * u - 208 * v;
            let cb_b = 516 * u;
            let c0 = uv_col * 2;
            for (y_row, out_row) in [(y0, &mut *out0), (y1, &mut *out1)] {
                for dx in 0..2 {
                    let y = Y_LUT[usize::from(y_row[c0 + dx])];
                    let off = (c0 + dx) * 4;
                    out_row[off] = ((y + cr_r) >> 8).clamp(0, 255) as u8;
                    out_row[off + 1] = ((y + cb_cr_g) >> 8).clamp(0, 255) as u8;
                    out_row[off + 2] = ((y + cb_b) >> 8).clamp(0, 255) as u8;
                    out_row[off + 3] = 255;
                }
            }
        }
    }
    true
}

fn convert_nv12_planes(
    y_plane: &[u8],
    y_stride: usize,
    uv_plane: &[u8],
    uv_stride: usize,
    w: usize,
    h: usize,
    dst: &mut [u8],
) -> bool {
    let uv_w = w / 2;
    let uv_h = h / 2;
    if w == 0
        || h == 0
        || y_stride < w
        || uv_stride < w
        || y_plane.len() < (h - 1) * y_stride + w
        || uv_plane.len() < (uv_h - 1) * uv_stride + w
        || dst.len() < w * h * 4
    {
        return false;
    }
    for uv_row in 0..uv_h {
        let row0 = uv_row * 2;
        let y0 = &y_plane[row0 * y_stride..row0 * y_stride + w];
        let y1 = &y_plane[(row0 + 1) * y_stride..(row0 + 1) * y_stride + w];
        let uv_row_data = &uv_plane[uv_row * uv_stride..uv_row * uv_stride + w];
        let (out0, out1) = dst[row0 * w * 4..(row0 + 2) * w * 4].split_at_mut(w * 4);
        for uv_col in 0..uv_w {
            let c0 = uv_col * 2;
            let u = i32::from(uv_row_data[c0]) - 128;
            let v = i32::from(uv_row_data[c0 + 1]) - 128;
            let cr_r = 409 * v;
            let cb_cr_g = -100 * u - 208 * v;
            let cb_b = 516 * u;
            for (y_row, out_row) in [(y0, &mut *out0), (y1, &mut *out1)] {
                for dx in 0..2 {
                    let y = Y_LUT[usize::from(y_row[c0 + dx])];
                    let off = (c0 + dx) * 4;
                    out_row[off] = ((y + cr_r) >> 8).clamp(0, 255) as u8;
                    out_row[off + 1] = ((y + cb_cr_g) >> 8).clamp(0, 255) as u8;
                    out_row[off + 2] = ((y + cb_b) >> 8).clamp(0, 255) as u8;
                    out_row[off + 3] = 255;
                }
            }
        }
    }
    true
}

fn convert_yuv_to_rgba(fourcc: u32, src: &[u8], w: usize, h: usize, dst: &mut [u8]) -> bool {
    let y_len = w * h;
    let uv_w = w / 2;
    let uv_h = h / 2;
    if src.len() < y_len + y_len / 2 {
        return false;
    }
    if fourcc == u32::from_le_bytes(*b"IYUV") {
        let u_len = uv_w * uv_h;
        convert_i420_planes(
            &src[..y_len],
            w,
            &src[y_len..y_len + u_len],
            uv_w,
            &src[y_len + u_len..y_len + 2 * u_len],
            uv_w,
            w,
            h,
            dst,
        )
    } else if fourcc == u32::from_le_bytes(*b"NV12") {
        convert_nv12_planes(&src[..y_len], w, &src[y_len..], w, w, h, dst)
    } else {
        false
    }
}

const DISPLAY_NONE: i32 = 4;
const READY: i32 = 2;
const PLAYING: i32 = 3;
const PAUSED: i32 = 4;

// A fresh token per playback keeps late packets out of other windows and seeks.
static PICTURES: Mutex<BTreeMap<usize, Option<Vec<u8>>>> = Mutex::new(BTreeMap::new());

extern "C" fn decoded(packet: Handle, token: Handle) {
    if packet.is_null() {
        return;
    }
    let mut pictures = PICTURES.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(slot) = pictures.get_mut(&token.addr()) {
        // SAFETY: MM Player transfers this packet to the callback until destroy.
        *slot = unsafe { pixels(packet) };
    }
    unsafe { media_packet_destroy(packet) };
}

unsafe fn pixels(packet: Handle) -> Option<Vec<u8>> {
    let (mut fmt, mut data, mut tbm) = (ptr::null_mut(), ptr::null_mut(), ptr::null_mut());
    let (mut mime, mut w, mut h, mut avg, mut max, mut size) = (0, 0, 0, 0, 0, 0);
    // SAFETY: out parameters are writable. Handle both padded TBM hardware surfaces (e.g. RPi5 vc4)
    // and tightly packed CPU packets (e.g. emulator).
    unsafe {
        if media_packet_get_format(packet, &mut fmt) != 0 || fmt.is_null() {
            return None;
        }
        let rc = media_format_get_video_info(fmt, &mut mime, &mut w, &mut h, &mut avg, &mut max);
        media_format_unref(fmt);
        if rc != 0 {
            return None;
        }
        let (input, top) = yuv::format_and_top(mime, w, h)?;
        let (uw, uh) = (w as usize, h as usize);
        let mut rgba = vec![0u8; (WIDTH * HEIGHT * 4) as usize];

        if media_packet_get_tbm_surface(packet, &mut tbm) == 0 && !tbm.is_null() {
            let mut info: TbmSurfaceInfo = std::mem::zeroed();
            if tbm_surface_map(tbm, TBM_SURF_OPTION_READ, &mut info) == 0 {
                let ok = if input == u32::from_le_bytes(*b"IYUV") && info.num_planes >= 3 {
                    let (p0, p1, p2) = (info.planes[0], info.planes[1], info.planes[2]);
                    if !p0.ptr.is_null() && !p1.ptr.is_null() && !p2.ptr.is_null() {
                        let y = std::slice::from_raw_parts(p0.ptr, p0.size as usize);
                        let u = std::slice::from_raw_parts(p1.ptr, p1.size as usize);
                        let v = std::slice::from_raw_parts(p2.ptr, p2.size as usize);
                        convert_i420_planes(
                            y,
                            p0.stride as usize,
                            u,
                            p1.stride as usize,
                            v,
                            p2.stride as usize,
                            uw,
                            uh,
                            &mut rgba[top..],
                        )
                    } else {
                        false
                    }
                } else if input == u32::from_le_bytes(*b"NV12") && info.num_planes >= 2 {
                    let (p0, p1) = (info.planes[0], info.planes[1]);
                    if !p0.ptr.is_null() && !p1.ptr.is_null() {
                        let y = std::slice::from_raw_parts(p0.ptr, p0.size as usize);
                        let uv = std::slice::from_raw_parts(p1.ptr, p1.size as usize);
                        convert_nv12_planes(
                            y,
                            p0.stride as usize,
                            uv,
                            p1.stride as usize,
                            uw,
                            uh,
                            &mut rgba[top..],
                        )
                    } else {
                        false
                    }
                } else {
                    false
                };
                tbm_surface_unmap(tbm);
                if ok {
                    return Some(rgba);
                }
            }
        }

        if media_packet_get_buffer_size(packet, &mut size) != 0 {
            return None;
        }
        let (input, top) = yuv::layout(mime, w, h, size)?;
        if media_packet_get_buffer_data_ptr(packet, &mut data) != 0 || data.is_null() {
            return None;
        }
        let src = std::slice::from_raw_parts(data.cast::<u8>(), size as usize);
        let ok = convert_yuv_to_rgba(input, src, uw, uh, &mut rgba[top..]);
        ok.then_some(rgba)
    }
}

#[derive(PartialEq)]
struct PlayerHandle(Handle);

impl Drop for PlayerHandle {
    fn drop(&mut self) {
        // SAFETY: the last owner releases the player on the UI thread.
        unsafe { player_destroy(self.0) };
    }
}

#[derive(Clone, PartialEq)]
pub(crate) struct MmPlayer(Result<Rc<PlayerHandle>, i32>);

impl MmPlayer {
    // Tizen 11 must load the MM display module before SDL initializes its window.
    pub(crate) fn open() -> Self {
        let mut handle = ptr::null_mut();
        let result = check(unsafe { player_create(&mut handle) }).and_then(|()| {
            if handle.is_null() {
                Err(-1)
            } else {
                Ok(Rc::new(PlayerHandle(handle)))
            }
        });
        Self(result)
    }

    pub(super) async fn stream(
        self,
        t: Transport,
        source: Rc<MediaSource>,
        id: usize,
        start: u32,
    ) -> Phase {
        let result = match self.0 {
            Ok(player) => t.play_mm(&player, source, id, start).await,
            Err(code) => Err(code),
        };
        match result {
            Ok(()) => Phase::Ended,
            Err(code) => {
                eprintln!("MM Player failed for {} ({code})", FILMS[id].slug);
                Phase::Error("Tizen 플레이어에서 영상을 열 수 없습니다. 다시 시도하세요.")
            }
        }
    }
}

struct Session<'a> {
    player: &'a PlayerHandle,
    token: usize,
}

impl Session<'_> {
    fn take_frame(&self) -> Option<Vec<u8>> {
        PICTURES.lock().unwrap().get_mut(&self.token)?.take()
    }
}

impl Drop for Session<'_> {
    fn drop(&mut self) {
        let p = self.player.0;
        // SAFETY: stop delivery before draining outstanding packets and resetting the player.
        unsafe {
            let mut state = 0;
            if player_get_state(p, &mut state) == 0 && matches!(state, PLAYING | PAUSED) {
                player_stop(p);
            }
            player_unset_media_packet_video_frame_decoded_cb(p);
        }
        PICTURES.lock().unwrap().remove(&self.token);
        unsafe { player_unprepare(p) };
    }
}

fn check(code: i32) -> Result<(), i32> {
    if code == 0 { Ok(()) } else { Err(code) }
}

impl Transport {
    async fn play_mm(
        self,
        player: &PlayerHandle,
        source: Rc<MediaSource>,
        id: usize,
        start: u32,
    ) -> Result<(), i32> {
        let p = player.0;
        let file = FILMS[id].file.ok_or(-1)?;
        let path = asset(&format!("film/{file}"));
        let uri = CString::new(path.as_os_str().as_encoded_bytes()).map_err(|_| -1)?;
        static NEXT: AtomicUsize = AtomicUsize::new(1);
        let token = NEXT
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .map_err(|_| -1)?;
        PICTURES.lock().unwrap().insert(token, None);
        let session = Session { player, token };
        let live = id == LIVE;
        unsafe {
            check(player_set_uri(p, uri.as_ptr()))?;
            check(player_set_display(p, DISPLAY_NONE, ptr::null_mut()))?;
            check(player_set_media_packet_video_frame_decoded_cb(
                p,
                decoded,
                ptr::without_provenance_mut(token),
            ))?;
            check(player_prepare_async(p, None, ptr::null_mut()))?;
        }
        let timeout = Duration::from_secs(8);
        let began = Instant::now();
        loop {
            let mut state = 0;
            check(unsafe { player_get_state(p, &mut state) })?;
            if state == READY {
                break;
            }
            if began.elapsed() > timeout {
                return Err(-1);
            }
            sleep(Duration::from_millis(15)).await;
        }
        let offset = if live {
            (SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs()
                % SECONDS as u64) as u32
        } else {
            start
        };
        unsafe {
            check(player_set_looping(p, live))?;
            check(player_start(p))?;
            if offset > 0 {
                check(player_set_play_position(
                    p,
                    (offset * 1000) as i32,
                    true,
                    None,
                    ptr::null_mut(),
                ))?;
                session.take_frame();
            }
        }
        let clock = Instant::now();
        let mut last = clock;
        let mut next_position = clock;
        let mut paused = false;
        loop {
            let hold = self.phase.get() == Phase::Paused;
            if paused != hold {
                check(unsafe {
                    if hold {
                        player_pause(p)
                    } else {
                        player_start(p)
                    }
                })?;
                paused = hold;
                last = Instant::now();
            }
            if !paused {
                if let Some(bytes) = session.take_frame() {
                    source.submit(
                        rgba_frame(
                            WIDTH as u32,
                            HEIGHT as u32,
                            bytes,
                            MediaFrameTransform::Identity,
                        )
                        .ok_or(-1)?,
                    );
                    if self.phase.get() == Phase::Loading {
                        self.phase.set(if self.request.get().2 {
                            Phase::Paused
                        } else {
                            Phase::Playing
                        });
                    }
                    last = Instant::now();
                }
                if last.elapsed() > timeout {
                    return Err(-1);
                }
            }
            if !paused && Instant::now() >= next_position {
                next_position = Instant::now() + Duration::from_millis(100);
                let seconds = if live {
                    clock.elapsed().as_secs() as u32
                } else {
                    let mut ms = 0;
                    check(unsafe { player_get_play_position(p, &mut ms) })?;
                    // shortcut: SDL has no GLib completion dispatch, use the known 28 s clip ends.
                    if ms >= (SECONDS * 1000) as i32 - 40
                        && last.elapsed() > Duration::from_millis(150)
                    {
                        self.position.set(SECONDS);
                        return Ok(());
                    }
                    ms.max(0) as u32 / 1000
                };
                if seconds != self.position.get() {
                    self.position.set(seconds);
                }
            }
            sleep(Duration::from_millis(if paused { 50 } else { 16 })).await;
        }
    }
}
