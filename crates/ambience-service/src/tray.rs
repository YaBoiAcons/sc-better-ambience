//! The icon next to the clock. It shows what plays, opens the settings app and ends the player.
//!
//! Windows sends the clicks to a hidden window on a thread of its own. The thread sleeps until
//! somebody uses the icon or the music changes.

use std::{
    cell::RefCell,
    env, io, mem,
    process::{Command, Stdio},
    ptr,
    rc::Rc,
    sync::{Arc, Mutex, MutexGuard, PoisonError, mpsc},
    thread::{self, JoinHandle},
};

use ambience_core::{config::Language, ipc::Request};
use tokio::sync::mpsc::UnboundedSender;
use windows_sys::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, WPARAM},
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext},
            Shell::{
                NIF_ICON, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
                NIM_SETVERSION, NIN_SELECT, NOTIFY_ICON_MESSAGE, NOTIFYICON_VERSION_4,
                NOTIFYICONDATAW, Shell_NotifyIconW,
            },
            WindowsAndMessaging::{
                ASFW_ANY, AllowSetForegroundWindow, AppendMenuW, CreatePopupMenu, CreateWindowExW,
                DefWindowProcW, DestroyMenu, DestroyWindow, DispatchMessageW, FindWindowW,
                GetMessageW, GetSystemMetrics, HICON, IMAGE_ICON, LR_DEFAULTCOLOR, LoadImageW,
                MF_GRAYED, MF_SEPARATOR, MF_STRING, PostMessageW, PostQuitMessage, RegisterClassW,
                RegisterWindowMessageW, SM_CXSMICON, SM_CYSMICON, SetForegroundWindow,
                SetMenuDefaultItem, TPM_BOTTOMALIGN, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON,
                TrackPopupMenuEx, WM_APP, WM_CLOSE, WM_CONTEXTMENU, WM_DESTROY, WM_NULL, WNDCLASSW,
            },
        },
    },
    w,
};

const NAME: &str = "Better Ambience";
const SETTINGS_APP: &str = "better-ambience.exe";

const WM_ICON_USED: u32 = WM_APP;
const WM_STATE_CHANGED: u32 = WM_APP + 1;
/// The icon was chosen with the keyboard.
const NIN_KEYSELECT: u32 = NIN_SELECT + 1;
/// The icon that the build script puts into the program.
const ICON_RESOURCE: usize = 1;
/// Longest tooltip in UTF-16 units, without the zero at its end.
const MAX_TIP: usize = 127;

const OPEN: usize = 1;
const PAUSE: usize = 2;
const NEXT: usize = 3;
const QUIT: usize = 4;

/// What the icon tells about the player.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub language: Language,
    pub track: Option<String>,
    pub paused: bool,
}

/// The icon exists as long as this value.
pub struct Tray {
    /// The handle of the hidden window. A number, because handles can't move between threads.
    window: usize,
    state: Arc<Mutex<State>>,
    thread: Option<JoinHandle<()>>,
}

impl Tray {
    /// Shows the icon. Choices in its menu arrive as `requests`.
    pub fn new(requests: UnboundedSender<Request>) -> io::Result<Self> {
        let state = Arc::new(Mutex::new(State::default()));
        let shared = Arc::clone(&state);
        let (sender, window) = mpsc::channel();
        let thread = thread::Builder::new().name("tray".to_owned()).spawn(move || {
            let window = create(shared, requests);
            let created = window.is_ok();
            let _ = sender.send(window);
            if created {
                run();
            }
        })?;
        let window = window.recv().map_err(io::Error::other)??;
        Ok(Self { window, state, thread: Some(thread) })
    }

    pub fn update(&self, state: State) {
        let mut current = lock(&self.state);
        if *current != state {
            *current = state;
            self.post(WM_STATE_CHANGED);
        }
    }

    fn post(&self, message: u32) {
        // SAFETY: posting a message without data is safe, even if the window is already gone.
        unsafe {
            PostMessageW(self.window as HWND, message, 0, 0);
        }
    }
}

impl Drop for Tray {
    /// Removes the icon. Windows would keep it until the mouse touches it.
    fn drop(&mut self) {
        self.post(WM_CLOSE);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}

struct Icon {
    window: HWND,
    image: HICON,
    /// The taskbar sends this message when it starts again and has lost all icons.
    taskbar_created: u32,
    state: Arc<Mutex<State>>,
    requests: UnboundedSender<Request>,
}

thread_local! {
    static ICON: RefCell<Option<Rc<Icon>>> = const { RefCell::new(None) };
}

fn create(state: Arc<Mutex<State>>, requests: UnboundedSender<Request>) -> io::Result<usize> {
    let class = w!("BetterAmbienceTray");
    // SAFETY: all names end with a zero, the window procedure has the expected signature, and the
    // handles are used only on this thread. The icon comes from the program itself.
    let icon = unsafe {
        // Without this, Windows scales a tiny icon up on sharp screens.
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let module = GetModuleHandleW(ptr::null());
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(handle),
            hInstance: module,
            lpszClassName: class,
            ..mem::zeroed()
        });
        let window = CreateWindowExW(
            0,
            class,
            class,
            0,
            0,
            0,
            0,
            0,
            ptr::null_mut(),
            ptr::null_mut(),
            module,
            ptr::null(),
        );
        if window.is_null() {
            return Err(io::Error::last_os_error());
        }
        let image = LoadImageW(
            module,
            ICON_RESOURCE as *const u16,
            IMAGE_ICON,
            GetSystemMetrics(SM_CXSMICON),
            GetSystemMetrics(SM_CYSMICON),
            LR_DEFAULTCOLOR,
        );
        Icon {
            window,
            image,
            taskbar_created: RegisterWindowMessageW(w!("TaskbarCreated")),
            state,
            requests,
        }
    };
    // This fails while the taskbar is still starting. Its message brings the icon then.
    icon.add();
    let window = icon.window as usize;
    ICON.set(Some(Rc::new(icon)));
    Ok(window)
}

fn run() {
    // SAFETY: `message` is a plain structure that Windows fills in.
    unsafe {
        let mut message = mem::zeroed();
        while GetMessageW(&mut message, ptr::null_mut(), 0, 0) > 0 {
            DispatchMessageW(&message);
        }
    }
}

/// The window procedure of the hidden window.
///
/// # Safety
/// Only Windows calls it, with the values that belong to `message`.
unsafe extern "system" fn handle(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // An open menu handles messages while it waits, so nothing may stay borrowed.
    let icon = ICON.with_borrow(Clone::clone);
    match (message, icon) {
        (WM_ICON_USED, Some(icon)) => match low_word(lparam as usize) {
            NIN_SELECT | NIN_KEYSELECT => open_settings(),
            WM_CONTEXTMENU => icon.show_menu(signed(wparam), signed(wparam >> 16)),
            _ => {}
        },
        (WM_STATE_CHANGED, Some(icon)) => icon.send(NIM_MODIFY),
        (WM_CLOSE, Some(icon)) => {
            icon.send(NIM_DELETE);
            // SAFETY: the window belongs to this thread.
            unsafe {
                DestroyWindow(window);
            }
        }
        // SAFETY: ends the message loop of this thread.
        (WM_DESTROY, _) => unsafe { PostQuitMessage(0) },
        (message, Some(icon)) if message == icon.taskbar_created => icon.add(),
        // SAFETY: passes on what Windows sent.
        _ => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
    0
}

fn low_word(value: usize) -> u32 {
    (value & 0xffff) as u32
}

/// Coordinates are negative on a screen to the left of the main one.
fn signed(value: usize) -> i32 {
    i32::from(value as u16 as i16)
}

impl Icon {
    fn add(&self) {
        self.send(NIM_ADD);
        self.send(NIM_SETVERSION);
    }

    fn send(&self, message: NOTIFY_ICON_MESSAGE) {
        // SAFETY: the structure consists of numbers and handles, so zeros are valid.
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.window,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP,
            uCallbackMessage: WM_ICON_USED,
            hIcon: self.image,
            ..unsafe { mem::zeroed() }
        };
        data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
        let tip = tip(&lock(&self.state));
        data.szTip[..tip.len()].copy_from_slice(&tip);
        // SAFETY: `data` is complete and carries its size.
        unsafe {
            Shell_NotifyIconW(message, &data);
        }
    }

    fn show_menu(&self, x: i32, y: i32) {
        let state = lock(&self.state).clone();
        let texts = Texts::of(state.language);
        let pause = if state.paused { texts.resume } else { texts.pause };
        let next = if state.track.is_some() { MF_STRING } else { MF_GRAYED };
        // SAFETY: the menu is destroyed once and its texts live until each call returns. The
        // window belongs to this thread.
        let choice = unsafe {
            let menu = CreatePopupMenu();
            for (flags, id, text) in [
                (MF_STRING, OPEN, texts.open),
                (MF_SEPARATOR, 0, ""),
                (MF_STRING, PAUSE, pause),
                (next, NEXT, texts.next),
                (MF_SEPARATOR, 0, ""),
                (MF_STRING, QUIT, texts.quit),
            ] {
                let text: Vec<u16> = text.encode_utf16().chain([0]).collect();
                AppendMenuW(menu, flags, id, text.as_ptr());
            }
            SetMenuDefaultItem(menu, OPEN as u32, 0);
            // Without this, the menu stays open when the user clicks somewhere else.
            SetForegroundWindow(self.window);
            let flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN;
            let choice = TrackPopupMenuEx(menu, flags, x, y, self.window, ptr::null());
            PostMessageW(self.window, WM_NULL, 0, 0);
            DestroyMenu(menu);
            choice as usize
        };
        let request = match choice {
            OPEN => return open_settings(),
            PAUSE => Request::SetPaused { paused: !state.paused },
            NEXT => Request::NextTrack,
            QUIT => {
                close_settings();
                Request::Quit
            }
            _ => return,
        };
        let _ = self.requests.send(request);
    }
}

/// Opens the settings app, which lies next to this program. An open window comes to the front.
fn open_settings() {
    // SAFETY: the call has no preconditions. It passes on the right that the click gave us.
    unsafe {
        AllowSetForegroundWindow(ASFW_ANY);
    }
    run_settings(&[]);
}

/// Closes an open settings window. It would start the player again if it got a normal request.
fn close_settings() {
    // SAFETY: both names end with a zero.
    let window = unsafe { FindWindowW(w!("Tauri Window"), w!("Better Ambience")) };
    if !window.is_null() {
        run_settings(&[ambience_core::QUIT_ARGUMENT]);
    }
}

fn run_settings(arguments: &[&str]) {
    let Ok(path) = env::current_exe() else { return };
    let _ = Command::new(path.with_file_name(SETTINGS_APP))
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

/// The name of the app and, below it, what plays.
fn tip(state: &State) -> Vec<u16> {
    let texts = Texts::of(state.language);
    let detail = if state.paused { Some(texts.paused) } else { state.track.as_deref() };
    let text = match detail {
        Some(detail) => format!("{NAME}\n{detail}"),
        None => NAME.to_owned(),
    };
    let mut tip = Vec::new();
    for character in text.chars() {
        if tip.len() + character.len_utf16() > MAX_TIP {
            break;
        }
        tip.extend_from_slice(character.encode_utf16(&mut [0; 2]));
    }
    tip
}

/// The few texts of the player. The settings app has its own.
struct Texts {
    open: &'static str,
    pause: &'static str,
    resume: &'static str,
    next: &'static str,
    quit: &'static str,
    paused: &'static str,
}

impl Texts {
    fn of(language: Language) -> Self {
        match language.spoken() {
            Language::De => Self {
                open: "Better Ambience öffnen",
                pause: "Pause",
                resume: "Fortsetzen",
                next: "Nächster Titel",
                quit: "Beenden",
                paused: "Pausiert",
            },
            Language::Es => Self {
                open: "Abrir Better Ambience",
                pause: "Pausar",
                resume: "Reanudar",
                next: "Pista siguiente",
                quit: "Salir",
                paused: "En pausa",
            },
            Language::Fr => Self {
                open: "Ouvrir Better Ambience",
                pause: "Pause",
                resume: "Reprendre",
                next: "Titre suivant",
                quit: "Quitter",
                paused: "En pause",
            },
            Language::It => Self {
                open: "Apri Better Ambience",
                pause: "Pausa",
                resume: "Riprendi",
                next: "Brano successivo",
                quit: "Esci",
                paused: "In pausa",
            },
            Language::En | Language::System => Self {
                open: "Open Better Ambience",
                pause: "Pause",
                resume: "Resume",
                next: "Next track",
                quit: "Quit",
                paused: "Paused",
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(track: Option<&str>, paused: bool) -> String {
        let track = track.map(str::to_owned);
        String::from_utf16(&tip(&State { language: Language::De, track, paused }))
            .expect("is valid")
    }

    #[test]
    fn the_tooltip_tells_what_plays() {
        assert_eq!(text(None, false), "Better Ambience");
        assert_eq!(text(Some("Song.mp3"), false), "Better Ambience\nSong.mp3");
        assert_eq!(text(None, true), "Better Ambience\nPausiert");
    }

    #[test]
    fn a_long_tooltip_ends_between_two_characters() {
        // Each of these characters needs two units, and one unit is left after 111 of them.
        let tip = tip(&State { track: Some("🎵".repeat(200)), ..State::default() });
        assert!(tip.len() == MAX_TIP || tip.len() == MAX_TIP - 1);
        assert!(String::from_utf16(&tip).is_ok());
    }

    #[test]
    fn coordinates_can_be_negative() {
        assert_eq!(signed(0xffff), -1);
        assert_eq!(signed(0x0001_0002), 2);
    }
}
