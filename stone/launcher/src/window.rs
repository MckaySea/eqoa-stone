//! The launcher's window on Windows: a slab with no frame of the system's, its edge and
//! its shadow the picture's own (`UpdateLayeredWindow`). It is moved by the stone, and
//! closed by its mark, by Escape or by its button.

use std::ffi::OsString;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use stone_launcher::game::{self, Home};
use stone_launcher::run::{End, Job, Stage};
use stone_launcher::view::{self, Bar, Look, Scene, Spot};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{CreateMutexW, WaitForSingleObject};
use windows_sys::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForSystem, SetProcessDpiAwarenessContext};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture, VK_ESCAPE, VK_RETURN, VK_TAB};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// The worker's word that its work is done: `wparam` is how (`End`).
const DONE: u32 = WM_APP + 1;
const TICK: usize = 1;

/// Where the work is, told by its thread.
struct Shared {
    stage: Stage,
    version: String,
}

struct Ui {
    /// the stone with the bar's socket, and without it once that is wanted
    scene: Scene,
    plain: Option<Scene>,
    k: f32,
    shared: Arc<Mutex<Shared>>,
    stop: Arc<AtomicBool>,
    born: Instant,
    over: Option<Spot>,
    held: Option<Spot>,
    /// the button Return presses
    pick: usize,
    args: Vec<OsString>,
    dc: HDC,
    bits: *mut u32,
    size: SIZE,
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

pub fn main() {
    let args: Vec<OsString> = std::env::args_os().skip(1).filter(|a| a != "--renewed").collect();
    let renewed = std::env::args_os().any(|a| a == "--renewed");
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let k = (GetDpiForSystem() as f32 / 96.0).clamp(1.0, 3.0);
        let instance = GetModuleHandleW(null());
        let class = wide("EQOAStoneLauncher");
        let icon = LoadIconW(instance, 1 as _);
        let wc = WNDCLASSEXW { cbSize: size_of::<WNDCLASSEXW>() as u32, style: 0, lpfnWndProc: Some(proc), cbClsExtra: 0, cbWndExtra: 0, hInstance: instance, hIcon: icon, hCursor: LoadCursorW(null_mut(), IDC_ARROW), hbrBackground: null_mut(), lpszMenuName: null(), lpszClassName: class.as_ptr(), hIconSm: icon };
        RegisterClassExW(&wc);
        let scene = Scene::new(k, true);
        let (w, h) = (scene.size().0 as i32, scene.size().1 as i32);
        let mut area: RECT = std::mem::zeroed();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &raw mut area as _, 0);
        let (x, y) = ((area.left + area.right - w) / 2, (area.top + area.bottom - h) / 2);
        let hwnd = CreateWindowExW(WS_EX_LAYERED | WS_EX_APPWINDOW, class.as_ptr(), wide("EQOA Stone UI").as_ptr(), WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX, x, y, w, h, null_mut(), null_mut(), instance, null());
        if hwnd.is_null() {
            return;
        }
        let dc = CreateCompatibleDC(null_mut());
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB, ..std::mem::zeroed() };
        let mut bits = null_mut();
        let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if bitmap.is_null() {
            return;
        }
        SelectObject(dc, bitmap);
        let ui = Box::new(Ui {
            scene,
            plain: None,
            k,
            shared: Arc::new(Mutex::new(Shared { stage: Stage::Checking, version: String::new() })),
            stop: Arc::default(),
            born: Instant::now(),
            over: None,
            held: None,
            pick: 0,
            args,
            dc,
            bits: bits.cast(),
            size: SIZE { cx: w, cy: h },
        });
        ui.work(hwnd, renewed);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(ui) as isize);
        if let Some(ui) = at(hwnd) {
            ui.paint(hwnd);
        }
        // (a test's comes up behind what is being done)
        if std::env::var_os("STONE_LAUNCHER_BEHIND").is_some() {
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        } else {
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
        }
        SetTimer(hwnd, TICK, 40, None);
        let mut m: MSG = std::mem::zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}

unsafe fn at<'a>(hwnd: HWND) -> Option<&'a mut Ui> {
    unsafe { (GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Ui).as_mut() }
}

impl Ui {
    /// The work on a thread of its own, from the check on.
    fn work(&self, hwnd: HWND, renewed: bool) {
        let (shared, stop, args, hwnd) = (self.shared.clone(), self.stop.clone(), self.args.clone(), hwnd as isize);
        stop.store(false, Ordering::Relaxed);
        std::thread::spawn(move || {
            let me = std::env::current_exe().ok();
            if let Some(me) = &me {
                game::tidy(me);
            }
            let end = match Home::usual() {
                Some(home) => {
                    // one launcher at the game's folder at a time; one started beside it
                    // waits its turn
                    let _turn = Turn::take(&stop);
                    let feed = std::env::var("STONE_LAUNCHER_FEED").unwrap_or_else(|_| game::FEED.into());
                    let job = Job { home, feed, args: args.clone(), me: me.clone().filter(|_| !renewed) };
                    job.run(&stop, &mut |s, v| *shared.lock().unwrap() = Shared { stage: s.clone(), version: v.into() })
                }
                None => {
                    shared.lock().unwrap().stage = Stage::Failed(game::Trouble::Disk);
                    End::Stuck
                }
            };
            if end == End::Again
                && let Some(me) = &me
            {
                let _ = std::process::Command::new(me).args(&args).arg("--renewed").spawn();
            }
            unsafe { PostMessageW(hwnd as HWND, DONE, (end != End::Stuck) as usize, 0) };
        });
    }

    fn look(&self) -> Look {
        let s = self.shared.lock().unwrap();
        s.stage.look(&s.version)
    }

    fn paint(&mut self, hwnd: HWND) {
        let look = self.look();
        let scene = if look.bar == Bar::Hidden { self.plain.get_or_insert_with(|| Scene::new(self.k, false)) } else { &self.scene };
        let over = self.over.or((look.bar == Bar::Hidden).then_some(Spot::Button(self.pick)));
        let f = scene.draw(&look, self.born.elapsed().as_secs_f32(), over, self.held.is_some() && self.held == self.over);
        unsafe {
            let to = std::slice::from_raw_parts_mut(self.bits, f.w * f.h);
            for (d, p) in to.iter_mut().zip(f.rgba.as_chunks::<4>().0) {
                *d = u32::from_le_bytes([p[2], p[1], p[0], p[3]]);
            }
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
            UpdateLayeredWindow(hwnd, null_mut(), null(), &self.size, self.dc, &POINT { x: 0, y: 0 }, 0, &blend, ULW_ALPHA);
        }
    }

    fn spot(&self, l: LPARAM) -> Option<Spot> {
        let (x, y) = ((l & 0xFFFF) as i16 as f32, (l >> 16 & 0xFFFF) as i16 as f32);
        view::spot(&self.look(), x / self.k, y / self.k)
    }

    fn press(&mut self, hwnd: HWND, s: Spot) {
        match s {
            Spot::Button(0) => {
                self.shared.lock().unwrap().stage = Stage::Checking;
                self.over = None;
                self.work(hwnd, false);
            }
            _ => {
                // what came down is kept for the next time
                self.stop.store(true, Ordering::Relaxed);
                unsafe { DestroyWindow(hwnd) };
            }
        }
    }
}

/// The launcher's turn at the game's folder.
struct Turn(HANDLE);

impl Turn {
    fn take(stop: &AtomicBool) -> Turn {
        unsafe {
            let m = CreateMutexW(null(), 0, wide("Local\\EQOA-Stone-UI-Launcher").as_ptr());
            while !stop.load(Ordering::Relaxed) && WaitForSingleObject(m, 200) == WAIT_TIMEOUT {}
            Turn(m)
        }
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        unsafe {
            windows_sys::Win32::System::Threading::ReleaseMutex(self.0);
            CloseHandle(self.0);
        }
    }
}

unsafe extern "system" fn proc(hwnd: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        let Some(ui) = at(hwnd) else { return DefWindowProcW(hwnd, m, w, l) };
        match m {
            WM_TIMER => {
                if IsIconic(hwnd) == 0 {
                    ui.paint(hwnd);
                }
            }
            WM_MOUSEMOVE => {
                ui.over = ui.spot(l);
                if let Some(Spot::Button(i)) = ui.over {
                    ui.pick = i;
                }
            }
            WM_SETCURSOR if ui.over.is_some() && l & 0xFFFF == HTCLIENT as isize => {
                SetCursor(LoadCursorW(null_mut(), IDC_HAND));
                return 1;
            }
            WM_LBUTTONDOWN => {
                ui.held = ui.spot(l);
                if ui.held.is_some() {
                    SetCapture(hwnd);
                } else {
                    // by the stone: moved as by a title bar
                    ReleaseCapture();
                    SendMessageW(hwnd, WM_NCLBUTTONDOWN, HTCAPTION as usize, 0);
                }
            }
            WM_LBUTTONUP => {
                ReleaseCapture();
                let s = ui.spot(l);
                if let Some(s) = ui.held.take().filter(|&h| Some(h) == s) {
                    ui.press(hwnd, s);
                }
            }
            WM_KEYDOWN => {
                let buttons = ui.look().bar == Bar::Hidden;
                match w as u16 {
                    VK_ESCAPE => ui.press(hwnd, Spot::Close),
                    VK_TAB if buttons => ui.pick ^= 1,
                    VK_RETURN if buttons => ui.press(hwnd, Spot::Button(ui.pick)),
                    _ => {}
                }
            }
            WM_CLOSE => ui.press(hwnd, Spot::Close),
            DONE => {
                if w != 0 {
                    DestroyWindow(hwnd);
                }
            }
            WM_DESTROY => {
                ui.stop.store(true, Ordering::Relaxed);
                KillTimer(hwnd, TICK);
                PostQuitMessage(0);
            }
            _ => return DefWindowProcW(hwnd, m, w, l),
        }
        0
    }
}
