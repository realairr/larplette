#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Larplette: small, portable, offline iced frontend for the Larplette core.
//!
//! All user data (launcher settings, logs, game data and caches) lives in one
//! folder the user picks. Nothing is written next to the executable or into
//! Program Files.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use iced::font::Weight;
use iced::widget::{
    Space, button, checkbox, column, container, pick_list, row, scrollable, text, text_input,
};
use iced::{Alignment, Background, Border, Color, Element, Font, Length, Task, Theme};

const CONSOLES: &[&str] = &["series-s", "series-x"];
const RESOLUTIONS: &[&str] = &[
    "1920x1080",
    "2560x1440",
    "3840x2160",
    "2560x1600",
    "3440x1440",
    "1920x1200",
    "1280x720",
    "1280x800",
    "1680x1050",
];
const FRAME_RATES: &[&str] = &["60", "120", "40", "30", "20"];
const UPSCALERS: &[&str] = &["dlss", "fsr", "off"];
const UPSCALER_MODES: &[&str] = &[
    "quality",
    "balanced",
    "performance",
    "ultra performance",
    "native",
    "ultra quality",
];
const FRAME_GENERATIONS: &[&str] = &["off", "2x", "3x", "4x"];
/// "f10" sends nothing: the option stays free in the in-game F10 menu.
/// Any other value is sent and locks that F10 option for the session.
const LEAVE_TO_F10: &str = "f10";
const DRAW_SCALES: &[&str] = &[LEAVE_TO_F10, "50%", "60%", "70%", "80%", "90%", "100%", "125%"];
const DENSITIES: &[&str] = &[LEAVE_TO_F10, "25%", "40%", "50%", "65%", "75%", "100%"];
const TEXTURE_DETAILS: &[&str] = &[LEAVE_TO_F10, "full", "1 level down", "2 levels down"];
const REFLEX_MODES: &[&str] = &["on", "off", "boost"];
const OVERLAY_MODES: &[&str] = &["off", "graph", "compact", "full"];
const PANEL_POSITIONS: &[&str] = &["top-left", "top-right", "bottom-left", "bottom-right"];
const PANEL_SCALES: &[&str] = &["75", "100", "125", "150", "200"];
const MENU_SCALES: &[&str] = &["75", "85", "100", "110", "115"];
const OVERLAY_OPACITIES: &[&str] = &["40", "60", "80", "100"];

const MONO: Font = Font::with_name("Consolas");
const MONO_BOLD: Font = Font { weight: Weight::Bold, ..MONO };

const BG: Color = Color::from_rgb8(0x0b, 0x0e, 0x11);
const CARD: Color = Color::from_rgb8(0x12, 0x17, 0x1d);
const FIELD: Color = Color::from_rgb8(0x0d, 0x12, 0x17);
const BORDER: Color = Color::from_rgb8(0x23, 0x2c, 0x35);
const ACCENT: Color = Color::from_rgb8(0x4a, 0xde, 0x80);
const ACCENT_DIM: Color = Color::from_rgb8(0x14, 0x2b, 0x20);
const TEXT: Color = Color::from_rgb8(0xd7, 0xde, 0xe5);
const MUTED: Color = Color::from_rgb8(0x75, 0x83, 0x90);
const DANGER: Color = Color::from_rgb8(0xf8, 0x71, 0x71);

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct Config {
    game_path: String,
    console: String,
    resolution: String,
    frame_rate: String,
    upscaler: String,
    upscaler_mode: String,
    frame_generation: String,
    frame_generator: String,
    reflex: String,
    perf_overlay: String,
    panel_position: String,
    panel_scale: String,
    menu_scale: String,
    overlay_opacity: String,
    hide_pipeline_banner: bool,
    mods_enabled: bool,
    draw_scale: String,
    crowd_density: String,
    traffic_density: String,
    texture_detail: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            game_path: String::new(),
            console: "series-s".into(),
            resolution: "1920x1080".into(),
            frame_rate: "60".into(),
            upscaler: "dlss".into(),
            upscaler_mode: "quality".into(),
            frame_generation: "2x".into(),
            frame_generator: "dlss".into(),
            reflex: "on".into(),
            perf_overlay: "off".into(),
            panel_position: "top-left".into(),
            panel_scale: "75".into(),
            menu_scale: "75".into(),
            overlay_opacity: "60".into(),
            hide_pipeline_banner: true,
            mods_enabled: false,
            draw_scale: LEAVE_TO_F10.into(),
            crowd_density: LEAVE_TO_F10.into(),
            traffic_density: LEAVE_TO_F10.into(),
            texture_detail: LEAVE_TO_F10.into(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Preset {
    MaxFps,
    Performance,
    Balanced,
    Quality,
}

/// What a preset sets, after VODKA's launcher presets (graphics-presets.ts),
/// with DLSS for both upscaling and frame generation (RTX 40/50).
struct PresetValues {
    upscaler_mode: &'static str,
    draw_scale: &'static str,
    density: &'static str,
    texture_detail: &'static str,
}

fn preset_values(preset: Preset) -> PresetValues {
    let (upscaler_mode, draw_scale, density, texture_detail) = match preset {
        Preset::MaxFps => ("performance", "50%", "40%", "1 level down"),
        Preset::Performance => ("balanced", "70%", "50%", "full"),
        Preset::Balanced => ("quality", "80%", "75%", "full"),
        Preset::Quality => ("quality", "100%", "100%", "full"),
    };
    PresetValues { upscaler_mode, draw_scale, density, texture_detail }
}

/// `LARP_UPSCALER_SCALE` is a number from 0.33 to 1.0; the core ignores
/// a mode name. The same ratios as the F10 menu's choices.
fn upscaler_scale(mode: &str) -> Option<&'static str> {
    Some(match mode.trim().to_ascii_lowercase().as_str() {
        "native" => "1.0",
        "ultra quality" => "0.77",
        "quality" => "0.6667",
        "balanced" => "0.58",
        "performance" => "0.5",
        "ultra performance" => "0.3333",
        _ => return None,
    })
}

/// The value to send for an option that may be left to F10.
fn sent(value: &str) -> Option<&str> {
    let value = value.trim();
    (!value.is_empty() && !value.eq_ignore_ascii_case(LEAVE_TO_F10)).then_some(value)
}

#[derive(Debug, Clone)]
enum Message {
    GamePathChanged(String),
    BrowseGame,
    ChangeDataDir,
    Console(&'static str),
    Resolution(&'static str),
    FrameRate(&'static str),
    Upscaler(&'static str),
    UpscalerMode(&'static str),
    FrameGeneration(&'static str),
    Reflex(&'static str),
    OverlayMode(&'static str),
    PanelPosition(&'static str),
    PanelScale(&'static str),
    MenuScale(&'static str),
    OverlayOpacity(&'static str),
    HidePipelineBanner(bool),
    DrawScale(&'static str),
    CrowdDensity(&'static str),
    TrafficDensity(&'static str),
    TextureDetail(&'static str),
    Preset(Preset),
    ToggleMods(bool),
    RefreshMods,
    OpenModsDir,
    Launch,
    Rebuild,
    Built(Result<String, String>),
    OpenDataDir,
    OpenLastLog,
    LoadPreset,
    SavePreset,
}

struct App {
    root: PathBuf,
    data_dir: PathBuf,
    cfg: Config,
    status: String,
    last_log: Option<PathBuf>,
    building: bool,
    mods: Vec<String>,
}

fn local_app_data() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("Larplette"))
}

/// Tiny pointer so the next start remembers the chosen data folder. This is
/// the only file kept outside the chosen folder, and never in Program Files.
fn pointer_file() -> PathBuf {
    local_app_data().join("Larplette").join("location.txt")
}

fn default_data_dir() -> PathBuf {
    local_app_data().join("Larplette")
}

fn read_data_dir() -> PathBuf {
    let pointer = pointer_file();
    if let Ok(text) = fs::read_to_string(&pointer) {
        let path = PathBuf::from(text.trim());
        if !path.as_os_str().is_empty() {
            return path;
        }
    }
    default_data_dir()
}

fn write_data_dir(path: &Path) {
    let pointer = pointer_file();
    if let Some(parent) = pointer.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(pointer, path.to_string_lossy().as_bytes());
}

fn ensure_layout(dir: &Path) {
    for sub in ["", "data", "cache", "logs", "mods"] {
        let _ = fs::create_dir_all(dir.join(sub));
    }
}

fn config_path(dir: &Path) -> PathBuf {
    dir.join("larplette.json")
}

fn load_config(dir: &Path) -> Config {
    fs::read_to_string(config_path(dir))
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn save_config(dir: &Path, cfg: &Config) {
    if let Ok(raw) = serde_json::to_string_pretty(cfg) {
        let _ = fs::write(config_path(dir), raw);
    }
}

fn is_runtime_root(dir: &Path) -> bool {
    dir.join("larplette-core.exe").is_file() || dir.join(".larp-root").is_file()
}

/// Finds the folder with larplette-core.exe and the bundled runtime folders. Works
/// both from the repository (target/release) and from a portable folder.
fn find_root() -> PathBuf {
    if let Some(root) = std::env::var_os("LARPLETTE_ROOT") {
        return PathBuf::from(root);
    }
    let exe = std::env::current_exe().ok();
    if let Some(dir) = exe.as_ref().and_then(|p| p.parent()) {
        let mut cur = dir.to_path_buf();
        for _ in 0..6 {
            if is_runtime_root(&cur) {
                return cur;
            }
            if !cur.pop() {
                break;
            }
        }
        return dir.to_path_buf();
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn core_exe(root: &Path) -> Option<PathBuf> {
    let direct = root.join("larplette-core.exe");
    if direct.is_file() {
        return Some(direct);
    }
    let built = root.join("target").join("release").join("larplette-core.exe");
    built.is_file().then_some(built)
}

fn option_of<'a>(value: &str, options: &'a [&'a str]) -> Option<&'a str> {
    options.iter().copied().find(|o| o.eq_ignore_ascii_case(value))
}

fn launch(app: &App) -> Result<String, String> {
    let root = &app.root;
    let data_dir = &app.data_dir;
    let core = core_exe(root)
        .ok_or_else(|| format!("larplette-core.exe not found in {}. Run build.bat first.", root.display()))?;

    let game = app.cfg.game_path.trim();
    if game.is_empty() {
        return Err("Choose the game executable first.".into());
    }
    let game = PathBuf::from(game);
    if !game.is_file() {
        return Err(format!("Game executable not found: {}", game.display()));
    }

    ensure_layout(data_dir);

    // Runtime files sit beside larplette-core.exe / the repo root.
    if !root.join("shader-replace").is_dir() {
        return Err("Missing runtime folder: shader-replace. Run build.bat first.".into());
    }
    for required in ["D3D12\\D3D12Core.dll"] {
        if !root.join(required).is_file() {
            return Err(format!("Missing runtime file: {required}"));
        }
    }
    if app.cfg.upscaler == "dlss" {
        for required in ["dlss\\nvngx_dlss.dll", "streamline\\sl.interposer.dll"] {
            if !root.join(required).is_file() {
                return Err(format!("Missing runtime file: {required}"));
            }
        }
    } else if app.cfg.upscaler == "fsr" && !root.join("fsr\\amd_fidelityfx_loader_dx12.dll").is_file() {
        return Err("Missing runtime file: fsr\\amd_fidelityfx_loader_dx12.dll".into());
    }

    let logs = data_dir.join("logs");
    fs::create_dir_all(&logs).map_err(|e| format!("Cannot create logs folder: {e}"))?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let out_path = logs.join(format!("core-{stamp}.out.log"));
    let err_path = logs.join(format!("core-{stamp}.err.log"));
    let out = fs::File::create(&out_path).map_err(|e| format!("Cannot create log: {e}"))?;
    let err = fs::File::create(&err_path).map_err(|e| format!("Cannot create log: {e}"))?;

    let mut cmd = Command::new(&core);
    cmd.arg("run")
        .arg(&game)
        .arg("--execute")
        .arg("--console")
        .arg(&app.cfg.console)
        .current_dir(root)
        .env("LARP_DLSS_PATH", root.join("dlss"))
        .env("LARP_STREAMLINE_DIR", root.join("streamline"))
        .env("LARP_FSR_PATH", root.join("fsr"))
        .env("LARP_SDL_PATH", root)
        .env("LARP_RESOLUTION", &app.cfg.resolution)
        .env("LARP_FRAME_RATE", &app.cfg.frame_rate)
        .env("LARP_UPSCALER", &app.cfg.upscaler)
        .env("LARP_SHADER_REPLACE", root.join("shader-replace"))
        .env("LARP_REFLEX", &app.cfg.reflex)
        .env("LARP_PERF_OVERLAY", match app.cfg.perf_overlay.as_str() {
            "graph" => "graph",
            "compact" => "mini",
            "full" => "full",
            _ => "off",
        })
        .env("LARP_PANEL_POSITION", &app.cfg.panel_position)
        .env("LARP_PANEL_SCALE", &app.cfg.panel_scale)
        .env("LARP_MENU_SCALE", &app.cfg.menu_scale)
        .env("LARP_OVERLAY_OPACITY", &app.cfg.overlay_opacity)
        .env("LARP_DATA_DIR", data_dir.join("data"))
        .env("LARP_CACHE_DIR", data_dir.join("cache"))
        .stdin(Stdio::null())
        .stdout(Stdio::from(out))
        .stderr(Stdio::from(err));
    cmd.env_remove("LARP_FRAME_GENERATION");
    cmd.env_remove("LARP_FRAME_GENERATOR");
    match upscaler_scale(&app.cfg.upscaler_mode) {
        Some(scale) if app.cfg.upscaler != "off" => cmd.env("LARP_UPSCALER_SCALE", scale),
        _ => cmd.env_remove("LARP_UPSCALER_SCALE"),
    };
    for (var, value) in [
        ("LARP_DRAW_SCALE", &app.cfg.draw_scale),
        ("LARP_CROWD_DENSITY", &app.cfg.crowd_density),
        ("LARP_TRAFFIC_DENSITY", &app.cfg.traffic_density),
        ("LARP_TEXTURE_DETAIL", &app.cfg.texture_detail),
    ] {
        match sent(value) {
            Some(value) => cmd.env(var, value),
            None => cmd.env_remove(var),
        };
    }
    if app.cfg.hide_pipeline_banner {
        cmd.env("LARP_HIDE_PIPELINE_BANNER", "1");
    } else {
        cmd.env_remove("LARP_HIDE_PIPELINE_BANNER");
    }
    let mods = mods_dir(&app.data_dir);
    if app.cfg.mods_enabled && data_dir_allowed(&app.root, &app.data_dir) {
        let _ = fs::create_dir_all(&mods);
        cmd.env("LARP_MODS_DIR", &mods);
        cmd.env_remove("LARP_NO_MODS");
    } else {
        cmd.env_remove("LARP_MODS_DIR");
        cmd.env("LARP_NO_MODS", "1");
    }
    if app.cfg.upscaler == "dlss" && app.cfg.frame_generation != "off" {
        cmd.env("LARP_FRAME_GENERATION", &app.cfg.frame_generation);
        cmd.env("LARP_FRAME_GENERATOR", "dlss");
    } else if app.cfg.upscaler == "fsr" && app.cfg.frame_generation != "off" {
        cmd.env("LARP_FRAME_GENERATION", "2x");
        cmd.env("LARP_FRAME_GENERATOR", "fsr");
    }

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let child = cmd.spawn().map_err(|e| format!("Cannot start larplette-core.exe: {e}"))?;
    Ok(format!(
        "Game launched (PID {}). Logs: {}",
        child.id(),
        logs.display()
    ))
}

fn copy_tree(src: &Path, dst: &Path) {
    let _ = fs::create_dir_all(dst);
    let Ok(entries) = fs::read_dir(src) else {
        return;
    };
    for entry in entries.flatten() {
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if from.is_dir() {
            copy_tree(&from, &to);
        } else if fs::copy(&from, &to).is_ok() {
            // copied
        }
    }
}

async fn rebuild(root: PathBuf, data_dir: PathBuf) -> Result<String, String> {
    let logs = data_dir.join("logs");
    let _ = fs::create_dir_all(&logs);
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"));
    let output = Command::new(cargo)
        .args(["build", "--release", "-p", "larp", "--offline"])
        .current_dir(&root)
        .output()
        .map_err(|e| format!("Cannot start cargo: {e}"))?;
    let _ = fs::write(logs.join("build.out.log"), &output.stdout);
    let _ = fs::write(logs.join("build.err.log"), &output.stderr);
    if !output.status.success() {
        return Err(format!(
            "cargo build failed ({}). See logs\\build.err.log",
            output.status
        ));
    }
    let built = root.join("target").join("release").join("larplette-core.exe");
    if built.is_file() {
        let _ = fs::copy(&built, root.join("larplette-core.exe"));
    }
    copy_tree(&root.join("target").join("release").join("shader-replace"), &root.join("shader-replace"));
    Ok(format!("Build OK: {}", root.join("larplette-core.exe").display()))
}

fn card<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(content)
        .padding(10)
        .width(Length::Fill)
        .style(|_| container::Style {
            background: Some(Background::Color(CARD)),
            border: Border {
                color: BORDER,
                width: 1.0,
                radius: 4.0.into(),
            },
            ..Default::default()
        })
        .into()
}

fn field<'a>(title: &'a str, control: impl Into<Element<'a, Message>>, width: Length) -> Element<'a, Message> {
    column![text(title).font(MONO).size(10).color(MUTED), control.into()]
        .spacing(3)
        .width(width)
        .into()
}

fn btn<'a>(label: &'a str, msg: Option<Message>, primary: bool) -> Element<'a, Message> {
    button(text(label).font(MONO).size(12))
        .padding([5, 10])
        .on_press_maybe(msg)
        .style(move |_theme, status| {
            let (bg, fg) = match (primary, status) {
                (_, button::Status::Disabled) => (FIELD, MUTED),
                (true, button::Status::Hovered | button::Status::Pressed) => (ACCENT, BG),
                (true, _) => (ACCENT_DIM, ACCENT),
                (false, button::Status::Hovered | button::Status::Pressed) => (CARD, TEXT),
                (false, _) => (FIELD, TEXT),
            };
            button::Style {
                background: Some(Background::Color(bg)),
                text_color: fg,
                border: Border {
                    color: if primary { ACCENT } else { BORDER },
                    width: 1.0,
                    radius: 3.0.into(),
                },
                ..button::Style::default()
            }
        })
        .into()
}

fn pick_style(_theme: &Theme, status: pick_list::Status) -> pick_list::Style {
    let open = matches!(status, pick_list::Status::Opened { .. });
    pick_list::Style {
        text_color: TEXT,
        placeholder_color: MUTED,
        handle_color: MUTED,
        background: Background::Color(if open { CARD } else { FIELD }),
        border: Border {
            color: if open { ACCENT } else { BORDER },
            width: 1.0,
            radius: 3.0.into(),
        },
    }
}

fn pick_menu_style(_theme: &Theme) -> iced::widget::overlay::menu::Style {
    iced::widget::overlay::menu::Style {
        background: Background::Color(CARD),
        border: Border { color: BORDER, width: 1.0, radius: 3.0.into() },
        text_color: TEXT,
        selected_text_color: ACCENT,
        selected_background: Background::Color(ACCENT_DIM),
        shadow: Default::default(),
    }
}

fn input_style(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let focused = matches!(status, text_input::Status::Focused { .. });
    text_input::Style {
        background: Background::Color(FIELD),
        border: Border {
            color: if focused { ACCENT } else { BORDER },
            width: 1.0,
            radius: 3.0.into(),
        },
        icon: MUTED,
        placeholder: MUTED,
        value: TEXT,
        selection: Color::from_rgba8(0x4a, 0xde, 0x80, 0.35),
    }
}

fn mods_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("mods")
}

/// True only when `path` resolves (after following links) inside `base`.
/// Mirrors the containment check Prism Launcher added for archive extraction.
fn path_inside(base: &Path, path: &Path) -> bool {
    let Ok(base) = base.canonicalize() else {
        return false;
    };
    let Ok(target) = path.canonicalize() else {
        return false;
    };
    target.starts_with(&base)
}

/// Data folders inside a source tree containing `.larp-root` are refused by
/// larplette-core.exe, so the launcher rejects them up front.
fn data_dir_allowed(root: &Path, dir: &Path) -> bool {
    let Ok(root) = root.canonicalize() else {
        return false;
    };
    let Ok(dir) = dir.canonicalize() else {
        return false;
    };
    if dir.starts_with(&root) {
        return false;
    }
    dir.ancestors().all(|a| !a.join(".larp-root").is_file())
}

/// Lists only regular `.dll`/`.asi` files that really live in the mods folder;
/// symlinks or junctions pointing elsewhere are ignored.
fn scan_mods(data_dir: &Path) -> Vec<String> {
    let dir = mods_dir(data_dir);
    let _ = fs::create_dir_all(&dir);
    let Ok(base) = dir.canonicalize() else {
        return Vec::new();
    };
    let mut names = Vec::new();
    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let ext = path.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase());
            if !matches!(ext.as_deref(), Some("dll" | "asi")) {
                continue;
            }
            if !path_inside(&base, &path) || !path.is_file() {
                continue;
            }
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                names.push(name.to_string());
            }
        }
    }
    names.sort_by_key(|n| n.to_ascii_lowercase());
    names
}

impl App {
    fn new() -> (Self, Task<Message>) {
        let root = find_root();
        let data_dir = read_data_dir();
        ensure_layout(&data_dir);
        let cfg = load_config(&data_dir);
        let mods = scan_mods(&data_dir);
        let status = if core_exe(&root).is_some() {
            "Ready.".to_string()
        } else {
            "larplette-core.exe not found. Run build.bat (cargo build --release -p larp --offline).".into()
        };
        (
            Self {
                root,
                data_dir,
                cfg,
                status,
                last_log: None,
                building: false,
                mods,
            },
            load_ui_fonts(),
        )
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::GamePathChanged(value) => {
                self.cfg.game_path = value;
                save_config(&self.data_dir, &self.cfg);
            }
            Message::BrowseGame => {
                let mut dialog = rfd::FileDialog::new().add_filter("Executable", &["exe"]);
                if let Some(parent) = Path::new(self.cfg.game_path.trim()).parent() {
                    if parent.is_dir() {
                        dialog = dialog.set_directory(parent);
                    }
                }
                if let Some(path) = dialog.pick_file() {
                    self.cfg.game_path = path.to_string_lossy().into_owned();
                    save_config(&self.data_dir, &self.cfg);
                }
            }
            Message::ChangeDataDir => {
                let mut dialog = rfd::FileDialog::new();
                if self.data_dir.is_dir() {
                    dialog = dialog.set_directory(&self.data_dir);
                }
                if let Some(path) = dialog.pick_folder() {
                    ensure_layout(&path);
                    if !data_dir_allowed(&self.root, &path) {
                        self.status = "Choose a folder outside the Larplette source folder: larplette-core.exe refuses game data under .larp-root.".into();
                    } else {
                        self.data_dir = path;
                        write_data_dir(&self.data_dir);
                        self.cfg = load_config(&self.data_dir);
                        save_config(&self.data_dir, &self.cfg);
                        self.mods = scan_mods(&self.data_dir);
                        self.status = format!("Data folder: {}", self.data_dir.display());
                    }
                }
            }
            Message::Console(v) => self.set_opt("console", v),
            Message::Resolution(v) => self.set_opt("resolution", v),
            Message::FrameRate(v) => self.set_opt("frame_rate", v),
            Message::Upscaler(v) => {
                self.cfg.upscaler = v.to_string();
                if v == "fsr" && self.cfg.frame_generation != "off" {
                    self.cfg.frame_generation = "2x".into();
                    self.cfg.frame_generator = "fsr".into();
                } else if v == "dlss" && self.cfg.frame_generation != "off" {
                    self.cfg.frame_generator = "dlss".into();
                }
                save_config(&self.data_dir, &self.cfg);
            }
            Message::UpscalerMode(v) => self.set_opt("upscaler_mode", v),
            Message::FrameGeneration(v) => {
                self.cfg.frame_generation = v.to_string();
                self.cfg.frame_generator = if self.cfg.upscaler == "fsr" {
                    "fsr".into()
                } else {
                    "dlss".into()
                };
                save_config(&self.data_dir, &self.cfg);
            }
            Message::Reflex(v) => self.set_opt("reflex", v),
            Message::OverlayMode(v) => self.set_opt("perf_overlay", v),
            Message::PanelPosition(v) => self.set_opt("panel_position", v),
            Message::PanelScale(v) => self.set_opt("panel_scale", v),
            Message::MenuScale(v) => self.set_opt("menu_scale", v),
            Message::OverlayOpacity(v) => self.set_opt("overlay_opacity", v),
            Message::HidePipelineBanner(v) => {
                self.cfg.hide_pipeline_banner = v;
                save_config(&self.data_dir, &self.cfg);
            }
            Message::DrawScale(v) => self.set_opt("draw_scale", v),
            Message::CrowdDensity(v) => self.set_opt("crowd_density", v),
            Message::TrafficDensity(v) => self.set_opt("traffic_density", v),
            Message::TextureDetail(v) => self.set_opt("texture_detail", v),
            Message::Preset(preset) => {
                let values = preset_values(preset);
                self.cfg.console = "series-s".into();
                self.cfg.reflex = "on".into();
                self.cfg.upscaler = "dlss".into();
                self.cfg.upscaler_mode = values.upscaler_mode.into();
                if self.cfg.frame_generation == "off" {
                    self.cfg.frame_generation = "2x".into();
                }
                self.cfg.frame_generator = "dlss".into();
                self.cfg.draw_scale = values.draw_scale.into();
                self.cfg.crowd_density = values.density.into();
                self.cfg.traffic_density = values.density.into();
                self.cfg.texture_detail = values.texture_detail.into();
                save_config(&self.data_dir, &self.cfg);
                self.status = "Preset applied.".into();
            }
            Message::ToggleMods(enabled) => {
                self.cfg.mods_enabled = enabled;
                save_config(&self.data_dir, &self.cfg);
                self.mods = scan_mods(&self.data_dir);
            }
            Message::RefreshMods => {
                let dir = mods_dir(&self.data_dir);
                let _ = fs::create_dir_all(&dir);
                self.mods = scan_mods(&self.data_dir);
                self.status = if self.mods.is_empty() {
                    "Mods folder is empty. Put .dll/.asi files there, then press Refresh mods.".into()
                } else {
                    format!("Found {} mod file(s) in {}", self.mods.len(), dir.display())
                };
            }
            Message::OpenModsDir => {
                let dir = mods_dir(&self.data_dir);
                let _ = fs::create_dir_all(&dir);
                let _ = Command::new("explorer.exe").arg(&dir).spawn();
            }
            Message::Launch => match launch(self) {
                Ok(msg) => {
                    self.status = msg;
                }
                Err(e) => self.status = format!("Error: {e}"),
            },
            Message::Rebuild => {
                if self.building {
                    return Task::none();
                }
                self.building = true;
                self.status = "Building larplette-core.exe offline (cargo build --release -p larp --offline)...".into();
                return Task::perform(rebuild(self.root.clone(), self.data_dir.clone()), Message::Built);
            }
            Message::Built(result) => {
                self.building = false;
                self.status = match result {
                    Ok(msg) => msg,
                    Err(e) => format!("Error: {e}"),
                };
            }
            Message::OpenDataDir => {
                let _ = Command::new("explorer.exe").arg(&self.data_dir).spawn();
            }
            Message::LoadPreset => {
                let dir = self.root.join("presets");
                let mut dialog = rfd::FileDialog::new().add_filter("Preset", &["json"]);
                if dir.is_dir() {
                    dialog = dialog.set_directory(&dir);
                }
                if let Some(path) = dialog.pick_file() {
                    match fs::read_to_string(&path)
                        .map_err(|e| e.to_string())
                        .and_then(|raw| serde_json::from_str::<Config>(&raw).map_err(|e| e.to_string()))
                    {
                        Ok(mut loaded) => {
                            // A preset is graphics only: keep this PC's game path.
                            if loaded.game_path.trim().is_empty() {
                                loaded.game_path = self.cfg.game_path.clone();
                            }
                            self.cfg = loaded;
                            save_config(&self.data_dir, &self.cfg);
                            self.mods = scan_mods(&self.data_dir);
                            self.status = format!("Preset loaded: {}", path.display());
                        }
                        Err(e) => self.status = format!("Error: cannot read preset: {e}"),
                    }
                }
            }
            Message::SavePreset => {
                let mut dialog = rfd::FileDialog::new().add_filter("Preset", &["json"]).set_file_name("my-preset.json");
                let dir = self.root.join("presets");
                if dir.is_dir() {
                    dialog = dialog.set_directory(&dir);
                }
                if let Some(path) = dialog.save_file() {
                    let mut out = self.cfg.clone();
                    out.game_path.clear();
                    self.status = match serde_json::to_string_pretty(&out)
                        .map_err(|e| e.to_string())
                        .and_then(|raw| fs::write(&path, raw).map_err(|e| e.to_string()))
                    {
                        Ok(()) => format!("Preset saved: {}", path.display()),
                        Err(e) => format!("Error: cannot save preset: {e}"),
                    };
                }
            }
            Message::OpenLastLog => {
                let log = self.last_log.clone().or_else(|| {
                    let logs = self.data_dir.join("logs");
                    let mut entries: Vec<_> = fs::read_dir(&logs)
                        .ok()?
                        .filter_map(|e| e.ok())
                        .map(|e| e.path())
                        .filter(|p| p.extension().is_some_and(|x| x == "log"))
                        .collect();
                    entries.sort_by_key(|p| p.metadata().and_then(|m| m.modified()).ok());
                    entries.pop()
                });
                match log {
                    Some(path) if path.is_file() => {
                        let _ = Command::new("notepad.exe").arg(&path).spawn();
                    }
                    _ => self.status = "No log yet.".into(),
                }
            }
        }
        Task::none()
    }

    fn set_opt(&mut self, field: &str, value: &str) {
        match field {
            "console" => self.cfg.console = value.into(),
            "resolution" => self.cfg.resolution = value.into(),
            "frame_rate" => self.cfg.frame_rate = value.into(),
            "upscaler_mode" => self.cfg.upscaler_mode = value.into(),
            "reflex" => self.cfg.reflex = value.into(),
            "perf_overlay" => self.cfg.perf_overlay = value.into(),
            "panel_position" => self.cfg.panel_position = value.into(),
            "panel_scale" => self.cfg.panel_scale = value.into(),
            "menu_scale" => self.cfg.menu_scale = value.into(),
            "overlay_opacity" => self.cfg.overlay_opacity = value.into(),
            "draw_scale" => self.cfg.draw_scale = value.into(),
            "crowd_density" => self.cfg.crowd_density = value.into(),
            "traffic_density" => self.cfg.traffic_density = value.into(),
            "texture_detail" => self.cfg.texture_detail = value.into(),
            _ => {}
        }
        save_config(&self.data_dir, &self.cfg);
    }

    fn view(&self) -> Element<'_, Message> {
        let game_path = &self.cfg.game_path;
        let game_row = row![
            text_input("C:\\path\\to\\game_scarlett_master.exe", game_path)
                .on_input(Message::GamePathChanged)
                .padding([5, 7])
                .size(12)
                .font(MONO)
                .style(input_style)
                .width(Length::Fill),
            btn("browse", Some(Message::BrowseGame), false),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        let data_row = row![
            text(self.data_dir.display().to_string()).font(MONO).size(11).color(TEXT).width(Length::Fill),
            btn("change", Some(Message::ChangeDataDir), false),
            btn("open", Some(Message::OpenDataDir), false),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        let console = option_of(&self.cfg.console, CONSOLES);
        let resolution = option_of(&self.cfg.resolution, RESOLUTIONS);
        let frame_rate = option_of(&self.cfg.frame_rate, FRAME_RATES);
        let upscaler = option_of(&self.cfg.upscaler, UPSCALERS);
        let mode = option_of(&self.cfg.upscaler_mode, UPSCALER_MODES);
        let fg = option_of(&self.cfg.frame_generation, FRAME_GENERATIONS);
        let reflex = option_of(&self.cfg.reflex, REFLEX_MODES);
        let overlay = option_of(&self.cfg.perf_overlay, OVERLAY_MODES);
        let position = option_of(&self.cfg.panel_position, PANEL_POSITIONS);
        let panel_scale = option_of(&self.cfg.panel_scale, PANEL_SCALES);
        let menu_scale = option_of(&self.cfg.menu_scale, MENU_SCALES);
        let opacity = option_of(&self.cfg.overlay_opacity, OVERLAY_OPACITIES);
        let draw = option_of(&self.cfg.draw_scale, DRAW_SCALES);
        let crowd = option_of(&self.cfg.crowd_density, DENSITIES);
        let traffic = option_of(&self.cfg.traffic_density, DENSITIES);
        let texture = option_of(&self.cfg.texture_detail, TEXTURE_DETAILS);

        let pick = |options: &'static [&'static str], selected: Option<&'static str>, f: fn(&'static str) -> Message| {
            pick_list(options, selected, f)
                .padding([4, 7])
                .text_size(12)
                .font(MONO)
                .style(pick_style)
                .menu_style(pick_menu_style)
                .width(Length::Fill)
        };

        let row_a = row![
            field("CONSOLE", pick(CONSOLES, console, Message::Console), Length::Fill),
            field("RESOLUTION", pick(RESOLUTIONS, resolution, Message::Resolution), Length::Fill),
            field("FPS CAP", pick(FRAME_RATES, frame_rate, Message::FrameRate), Length::Fill),
            field("UPSCALER", pick(UPSCALERS, upscaler, Message::Upscaler), Length::Fill),
        ]
        .spacing(8);

        let row_b = row![
            field("MODE", pick(UPSCALER_MODES, mode, Message::UpscalerMode), Length::Fill),
            field("FRAME GEN", pick(FRAME_GENERATIONS, fg, Message::FrameGeneration), Length::Fill),
            field("REFLEX", pick(REFLEX_MODES, reflex, Message::Reflex), Length::Fill),
        ]
        .spacing(8);

        let row_cpu = row![
            field("DRAW DIST", pick(DRAW_SCALES, draw, Message::DrawScale), Length::Fill),
            field("CROWD", pick(DENSITIES, crowd, Message::CrowdDensity), Length::Fill),
            field("TRAFFIC", pick(DENSITIES, traffic, Message::TrafficDensity), Length::Fill),
            field("TEXTURES", pick(TEXTURE_DETAILS, texture, Message::TextureDetail), Length::Fill),
        ]
        .spacing(8);

        let row_overlay_a = row![
            field("F9 OVERLAY", pick(OVERLAY_MODES, overlay, Message::OverlayMode), Length::Fill),
            field("POSITION", pick(PANEL_POSITIONS, position, Message::PanelPosition), Length::Fill),
            field("F9 SIZE %", pick(PANEL_SCALES, panel_scale, Message::PanelScale), Length::Fill),
            field("F10 SIZE %", pick(MENU_SCALES, menu_scale, Message::MenuScale), Length::Fill),
        ]
        .spacing(8);

        let row_overlay_b = row![
            field("OPACITY %", pick(OVERLAY_OPACITIES, opacity, Message::OverlayOpacity), Length::Fill),
            checkbox(self.cfg.hide_pipeline_banner)
                .label("hide shader banner")
                .on_toggle(Message::HidePipelineBanner)
                .font(MONO)
                .size(14)
                .text_size(11),
        ]
        .spacing(8)
        .align_y(Alignment::End);

        let preset_row = row![
            text("PRESET").font(MONO).size(10).color(MUTED),
            btn("max fps", Some(Message::Preset(Preset::MaxFps)), false),
            btn("performance", Some(Message::Preset(Preset::Performance)), false),
            btn("balanced", Some(Message::Preset(Preset::Balanced)), false),
            btn("quality", Some(Message::Preset(Preset::Quality)), false),
            btn("load file", Some(Message::LoadPreset), false),
            btn("save file", Some(Message::SavePreset), false),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        let mods_summary = if self.mods.is_empty() {
            "none".to_string()
        } else {
            self.mods.join(", ")
        };
        let mods_row = row![
            checkbox(self.cfg.mods_enabled)
                .label("load mods")
                .on_toggle(Message::ToggleMods)
                .font(MONO)
                .size(14)
                .text_size(11),
            btn("refresh", Some(Message::RefreshMods), false),
            btn("folder", Some(Message::OpenModsDir), false),
            text(mods_summary).font(MONO).size(11).color(MUTED).width(Length::Fill),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        let fg_note = if self.cfg.upscaler == "fsr" {
            "fsr frame gen: 2x max"
        } else if self.cfg.upscaler == "dlss" && matches!(self.cfg.frame_generation.as_str(), "3x" | "4x") {
            "3x/4x: needs a card DLSS multi-frame supports (rtx 50); else steps down"
        } else if self.cfg.upscaler == "dlss" {
            "dlss frame gen: rtx + streamline"
        } else {
            "frame gen off while upscaling is off"
        };

        let buttons = row![
            btn(if self.building { "building..." } else { "launch game" }, (!self.building).then_some(Message::Launch), true),
            btn(if self.building { "building..." } else { "rebuild core" }, (!self.building).then_some(Message::Rebuild), false),
            btn("last log", Some(Message::OpenLastLog), false),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        let launch_btn = container(buttons).width(Length::Fill);

        let header = row![
            text("larplette").font(MONO_BOLD).size(20).color(ACCENT),
            text(format!("v{} // dev", env!("CARGO_PKG_VERSION"))).font(MONO).size(11).color(MUTED),
            Space::new().width(Length::Fill),
            text(if self.building { "BUSY" } else { "READY" }).font(MONO).size(10).color(if self.building { MUTED } else { ACCENT }),
        ]
        .align_y(Alignment::Center);

        let content = column![
            card(column![
                text("PATHS").font(MONO).size(10).color(ACCENT),
                field("DATA DIR", data_row, Length::Fill),
                field("GAME EXE", game_row, Length::Fill),
            ]
            .spacing(6)),
            card(column![
                text("GRAPHICS").font(MONO).size(10).color(ACCENT),
                preset_row,
                row_a,
                row_b,
                text(fg_note).font(MONO).size(10).color(MUTED),
                row_cpu,
                text("cpu levers: f10 = leave free in the in-game menu").font(MONO).size(10).color(MUTED),
            ]
            .spacing(6)),
            card(column![
                text("OVERLAY").font(MONO).size(10).color(ACCENT),
                row_overlay_a,
                row_overlay_b,
            ]
            .spacing(6)),
            card(column![
                text("MODS").font(MONO).size(10).color(ACCENT),
                mods_row,
            ]
            .spacing(6)),
            launch_btn,
        ]
        .spacing(8)
        .width(Length::Fill);

        let status_colour = if self.status.starts_with("Error") { DANGER } else { MUTED };
        let status = container(text(&self.status).font(MONO).size(11).color(status_colour))
            .padding([4, 2])
            .width(Length::Fill);

        container(column![
            header,
            scrollable(content).height(Length::Fill),
            status,
        ]
        .spacing(6)
        .padding(10)
        .width(Length::Fill)
        .height(Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_| container::Style {
            background: Some(Background::Color(BG)),
            text_color: Some(TEXT),
            ..Default::default()
        })
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "larplette-test-{tag}-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn every_upscaler_mode_maps_to_a_scale_the_core_accepts() {
        for mode in UPSCALER_MODES {
            let scale: f64 = upscaler_scale(mode).unwrap().parse().unwrap();
            assert!((0.33..=1.0).contains(&scale), "{mode}: {scale}");
        }
        assert_eq!(upscaler_scale("nonsense"), None);
    }

    #[test]
    fn presets_use_listed_values_and_f10_sends_nothing() {
        for preset in [Preset::MaxFps, Preset::Performance, Preset::Balanced, Preset::Quality] {
            let v = preset_values(preset);
            assert!(option_of(v.upscaler_mode, UPSCALER_MODES).is_some());
            assert!(option_of(v.draw_scale, DRAW_SCALES).is_some());
            assert!(option_of(v.density, DENSITIES).is_some());
            assert!(option_of(v.texture_detail, TEXTURE_DETAILS).is_some());
        }
        assert_eq!(sent(LEAVE_TO_F10), None);
        assert_eq!(sent("50%"), Some("50%"));
    }

    #[test]
    fn shipped_preset_parses_and_uses_listed_options() {
        let raw = include_str!("../../../presets/rtx50-1080p-180hz.json");
        let c: Config = serde_json::from_str(raw).unwrap();
        for (value, options) in [
            (&c.console, CONSOLES), (&c.resolution, RESOLUTIONS), (&c.frame_rate, FRAME_RATES),
            (&c.upscaler, UPSCALERS), (&c.upscaler_mode, UPSCALER_MODES),
            (&c.frame_generation, FRAME_GENERATIONS), (&c.reflex, REFLEX_MODES),
            (&c.perf_overlay, OVERLAY_MODES), (&c.panel_position, PANEL_POSITIONS),
            (&c.draw_scale, DRAW_SCALES), (&c.crowd_density, DENSITIES),
            (&c.traffic_density, DENSITIES), (&c.texture_detail, TEXTURE_DETAILS),
        ] {
            assert!(option_of(value, options).is_some(), "{value}");
        }
    }

    #[test]
    fn mods_scan_lists_only_dll_and_asi_files() {
        let dir = temp_dir("mods");
        let mods = mods_dir(&dir);
        fs::create_dir_all(&mods).unwrap();
        fs::write(mods.join("a.dll"), b"x").unwrap();
        fs::write(mods.join("B.ASI"), b"x").unwrap();
        fs::write(mods.join("notes.txt"), b"x").unwrap();
        fs::create_dir_all(mods.join("sub.dll")).unwrap();
        let found = scan_mods(&dir);
        assert_eq!(found, vec!["a.dll".to_string(), "B.ASI".to_string()]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn data_folder_inside_source_tree_is_rejected() {
        let root = temp_dir("root");
        fs::write(root.join(".larp-root"), b"marker").unwrap();
        let inside = root.join("data");
        fs::create_dir_all(&inside).unwrap();
        assert!(!data_dir_allowed(&root, &inside));
        assert!(!data_dir_allowed(&root, &root));
        let outside = temp_dir("outside");
        assert!(data_dir_allowed(&root, &outside));
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&outside);
    }

    #[test]
    fn path_inside_requires_real_containment() {
        let base = temp_dir("base");
        let inside = base.join("x.dll");
        fs::write(&inside, b"x").unwrap();
        let outside = temp_dir("other").join("y.dll");
        fs::write(&outside, b"y").unwrap();
        assert!(path_inside(&base, &inside));
        assert!(!path_inside(&base, &outside));
        let _ = fs::remove_dir_all(&base);
        let _ = fs::remove_dir_all(outside.parent().unwrap());
    }
}

fn load_ui_fonts() -> Task<Message> {
    let mut tasks = Vec::new();
    for name in ["consola.ttf", "consolab.ttf"] {
        if let Ok(bytes) = fs::read(Path::new("C:/Windows/Fonts").join(name)) {
            tasks.push(iced::font::load(bytes).discard());
        }
    }
    Task::batch(tasks)
}

fn app_theme(_state: &App) -> Theme {
    Theme::Dark
}

fn main() -> iced::Result {
    if let Some(arg) = std::env::args().nth(1) {
        if arg == "--version" {
            println!("larplette {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        if arg == "--help" {
            println!("larplette: compact offline frontend for the Larplette runtime");
            println!("LARPLETTE_ROOT overrides the runtime folder (larplette-core.exe, D3D12, dlss, streamline, fsr).");
            return Ok(());
        }
    }

    iced::application(App::new, App::update, App::view)
        .title("Larplette")
        .theme(app_theme)
        .window(iced::window::Settings {
            size: iced::Size::new(600.0, 720.0),
            min_size: Some(iced::Size::new(480.0, 520.0)),
            ..Default::default()
        })
        .centered()
        .antialiasing(true)
        .run()
}
