use crate::config::Config;
use crate::editor::{CursorSet, DateTimeParts, EditorState};
use crate::highlighter;
use crate::language::Language;
use crate::plugin::PluginRegistry;
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
use crate::print::print_file;
#[cfg(any(target_os = "windows", target_os = "macos"))]
use crate::print::print_text_dialog;
use crate::r#macro::EditorMacro;
use crate::session::Session;
use eframe::egui;
use std::collections::HashSet;

#[cfg(target_os = "macos")]
fn open_url(url: &str) -> std::io::Result<()> {
    std::process::Command::new("open")
        .arg(url)
        .status()
        .map(|_| ())
}

#[cfg(target_os = "windows")]
fn open_url(url: &str) -> std::io::Result<()> {
    std::process::Command::new("cmd")
        .args(["/C", "start", "", url])
        .status()
        .map(|_| ())
}

#[cfg(all(unix, not(target_os = "macos")))]
fn open_url(url: &str) -> std::io::Result<()> {
    std::process::Command::new("xdg-open")
        .arg(url)
        .status()
        .map(|_| ())
}

use std::fs;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AcceleratorEffect {
    NewDocument,
    OpenDocument,
    Save,
    SaveAs,
    SaveAll,
    Close,
    CloseAll,
    ReloadDocument,
    Print,
    RestoreLastClosed,
    Exit,
    Find,
    FindInFiles,
    FindNext,
    FindPrevious,
    SetAndFindNext,
    SetAndFindPrevious,
    VolatileFindNext,
    VolatileFindPrevious,
    Replace,
    IncrementalFind,
    FocusResults,
    PreviousFound,
    NextFound,
    GoToLine,
    MatchingBrace,
    SelectMatchingBraces,
    Mark,
    PreviousMarker(&'static str),
    NextMarker(&'static str),
    ToggleBookmark,
    NextBookmark,
    PreviousBookmark,
    FullScreen,
    PostIt,
    SelectTab(usize),
    NextTab,
    PreviousTab,
    MoveTabForward,
    MoveTabBackward,
    HideLines,
    SwitchView,
    FoldAll,
    UnfoldAll,
    FoldCurrent,
    UnfoldCurrent,
    FoldLevel(usize),
    UnfoldLevel(usize),
    MacroPlayback,
    Execute,
    About,
}

impl AcceleratorEffect {
    /// Effect name asserted against the live accelerator trace.
    pub fn label(self) -> &'static str {
        use AcceleratorEffect as E;
        match self {
            E::NewDocument => "NewDocument",
            E::OpenDocument => "OpenDocument",
            E::Save => "Save",
            E::SaveAs => "SaveAs",
            E::SaveAll => "SaveAll",
            E::Close => "Close",
            E::CloseAll => "CloseAll",
            E::ReloadDocument => "ReloadDocument",
            E::Print => "Print",
            E::RestoreLastClosed => "RestoreLastClosed",
            E::Exit => "Exit",
            E::Find => "Find",
            E::FindInFiles => "FindInFiles",
            E::FindNext => "FindNext",
            E::FindPrevious => "FindPrevious",
            E::SetAndFindNext => "SetAndFindNext",
            E::SetAndFindPrevious => "SetAndFindPrevious",
            E::VolatileFindNext => "VolatileFindNext",
            E::VolatileFindPrevious => "VolatileFindPrevious",
            E::Replace => "Replace",
            E::IncrementalFind => "IncrementalFind",
            E::FocusResults => "FocusResults",
            E::PreviousFound => "PreviousFound",
            E::NextFound => "NextFound",
            E::GoToLine => "GoToLine",
            E::MatchingBrace => "MatchingBrace",
            E::SelectMatchingBraces => "SelectMatchingBraces",
            E::Mark => "Mark",
            E::PreviousMarker(label) => match label {
                "1" => "PreviousMarker1",
                "2" => "PreviousMarker2",
                "3" => "PreviousMarker3",
                "4" => "PreviousMarker4",
                "5" => "PreviousMarker5",
                _ => "PreviousMarkerDefault",
            },
            E::NextMarker(label) => match label {
                "1" => "NextMarker1",
                "2" => "NextMarker2",
                "3" => "NextMarker3",
                "4" => "NextMarker4",
                "5" => "NextMarker5",
                _ => "NextMarkerDefault",
            },
            E::ToggleBookmark => "ToggleBookmark",
            E::NextBookmark => "NextBookmark",
            E::PreviousBookmark => "PreviousBookmark",
            E::FullScreen => "FullScreen",
            E::PostIt => "PostIt",
            E::SelectTab(number) => match number {
                1 => "SelectTab1",
                2 => "SelectTab2",
                3 => "SelectTab3",
                4 => "SelectTab4",
                5 => "SelectTab5",
                6 => "SelectTab6",
                7 => "SelectTab7",
                8 => "SelectTab8",
                _ => "SelectTab9",
            },
            E::NextTab => "NextTab",
            E::PreviousTab => "PreviousTab",
            E::MoveTabForward => "MoveTabForward",
            E::MoveTabBackward => "MoveTabBackward",
            E::HideLines => "HideLines",
            E::SwitchView => "SwitchView",
            E::FoldAll => "FoldAll",
            E::UnfoldAll => "UnfoldAll",
            E::FoldCurrent => "FoldCurrent",
            E::UnfoldCurrent => "UnfoldCurrent",
            E::FoldLevel(level) => match level {
                1 => "FoldLevel1",
                2 => "FoldLevel2",
                3 => "FoldLevel3",
                4 => "FoldLevel4",
                5 => "FoldLevel5",
                6 => "FoldLevel6",
                7 => "FoldLevel7",
                _ => "FoldLevel8",
            },
            E::UnfoldLevel(level) => match level {
                1 => "UnfoldLevel1",
                2 => "UnfoldLevel2",
                3 => "UnfoldLevel3",
                4 => "UnfoldLevel4",
                5 => "UnfoldLevel5",
                6 => "UnfoldLevel6",
                7 => "UnfoldLevel7",
                _ => "UnfoldLevel8",
            },
            E::MacroPlayback => "MacroPlayback",
            E::Execute => "Execute",
            E::About => "About",
        }
    }

    /// The key token as written in the shortcut inventory.
    pub fn key_name(self, key: AcceleratorKey) -> String {
        match key {
            AcceleratorKey::Char(ch) => ch.to_ascii_uppercase().to_string(),
            AcceleratorKey::Numpad(digit) => format!("Numpad{digit}"),
            AcceleratorKey::F1 => "F1".into(),
            AcceleratorKey::F2 => "F2".into(),
            AcceleratorKey::F3 => "F3".into(),
            AcceleratorKey::F4 => "F4".into(),
            AcceleratorKey::F5 => "F5".into(),
            AcceleratorKey::F7 => "F7".into(),
            AcceleratorKey::F8 => "F8".into(),
            AcceleratorKey::F11 => "F11".into(),
            AcceleratorKey::F12 => "F12".into(),
            AcceleratorKey::PageUp => "Prior".into(),
            AcceleratorKey::PageDown => "Next".into(),
            AcceleratorKey::Tab => "TAB".into(),
        }
    }
}

fn shortcut_effect(
    key: AcceleratorKey,
    ctrl: bool,
    alt: bool,
    shift: bool,
) -> Option<AcceleratorEffect> {
    use AcceleratorEffect as E;
    use AcceleratorKey as K;
    let effect = match (key, ctrl, alt, shift) {
        (K::Char('N'), true, false, false) => E::NewDocument,
        (K::Char('O'), true, false, false) => E::OpenDocument,
        (K::Char('R'), true, false, false) => E::ReloadDocument,
        (K::Char('S'), true, false, false) => E::Save,
        (K::Char('S'), true, true, false) => E::SaveAs,
        (K::Char('S'), true, false, true) => E::SaveAll,
        (K::Char('W'), true, false, false) => E::Close,
        (K::Char('W'), true, false, true) => E::CloseAll,
        (K::Char('P'), true, false, false) => E::Print,
        (K::Char('T'), true, false, true) => E::RestoreLastClosed,
        (K::F4, false, true, false) => E::Exit,
        (K::Char('F'), true, false, false) => E::Find,
        (K::Char('F'), true, false, true) => E::FindInFiles,
        (K::F3, false, false, false) => E::FindNext,
        (K::F3, false, false, true) => E::FindPrevious,
        (K::F3, true, false, false) => E::SetAndFindNext,
        (K::F3, true, false, true) => E::SetAndFindPrevious,
        (K::F3, true, true, false) => E::VolatileFindNext,
        (K::F3, true, true, true) => E::VolatileFindPrevious,
        (K::Char('H'), true, false, false) => E::Replace,
        (K::Char('I'), true, true, false) => E::IncrementalFind,
        (K::F7, false, false, false) => E::FocusResults,
        (K::F4, false, false, true) => E::PreviousFound,
        (K::F4, false, false, false) => E::NextFound,
        (K::Char('G'), true, false, false) => E::GoToLine,
        (K::Char('B'), true, false, false) => E::MatchingBrace,
        (K::Char('B'), true, true, false) => E::SelectMatchingBraces,
        (K::Char('M'), true, false, false) => E::Mark,
        (K::Char('1'), true, false, true) => E::PreviousMarker("1"),
        (K::Char('2'), true, false, true) => E::PreviousMarker("2"),
        (K::Char('3'), true, false, true) => E::PreviousMarker("3"),
        (K::Char('4'), true, false, true) => E::PreviousMarker("4"),
        (K::Char('5'), true, false, true) => E::PreviousMarker("5"),
        (K::Char('0'), true, false, true) => E::PreviousMarker("default"),
        (K::Char('1'), true, false, false) => E::NextMarker("1"),
        (K::Char('2'), true, false, false) => E::NextMarker("2"),
        (K::Char('3'), true, false, false) => E::NextMarker("3"),
        (K::Char('4'), true, false, false) => E::NextMarker("4"),
        (K::Char('5'), true, false, false) => E::NextMarker("5"),
        (K::Char('0'), true, false, false) => E::NextMarker("default"),
        (K::Numpad(1), true, false, false) => E::SelectTab(1),
        (K::Numpad(2), true, false, false) => E::SelectTab(2),
        (K::Numpad(3), true, false, false) => E::SelectTab(3),
        (K::Numpad(4), true, false, false) => E::SelectTab(4),
        (K::Numpad(5), true, false, false) => E::SelectTab(5),
        (K::Numpad(6), true, false, false) => E::SelectTab(6),
        (K::Numpad(7), true, false, false) => E::SelectTab(7),
        (K::Numpad(8), true, false, false) => E::SelectTab(8),
        (K::Numpad(9), true, false, false) => E::SelectTab(9),
        (K::F2, true, false, false) => E::ToggleBookmark,
        (K::F2, false, false, false) => E::NextBookmark,
        (K::F2, false, false, true) => E::PreviousBookmark,
        (K::F11, false, false, false) => E::FullScreen,
        (K::F12, false, false, false) => E::PostIt,
        (K::PageDown, true, false, false) => E::NextTab,
        (K::PageUp, true, false, false) => E::PreviousTab,
        (K::PageDown, true, false, true) => E::MoveTabForward,
        (K::PageUp, true, false, true) => E::MoveTabBackward,
        (K::Tab, true, false, false) => E::NextTab,
        (K::Tab, true, false, true) => E::PreviousTab,
        (K::Char('H'), false, true, false) => E::HideLines,
        (K::F8, false, false, false) => E::SwitchView,
        (K::Char('0'), false, true, false) => E::FoldAll,
        (K::Char('0'), false, true, true) => E::UnfoldAll,
        (K::Char('F'), true, true, false) => E::FoldCurrent,
        (K::Char('F'), true, true, true) => E::UnfoldCurrent,
        (K::Char('1'), false, true, false) => E::FoldLevel(1),
        (K::Char('2'), false, true, false) => E::FoldLevel(2),
        (K::Char('3'), false, true, false) => E::FoldLevel(3),
        (K::Char('4'), false, true, false) => E::FoldLevel(4),
        (K::Char('5'), false, true, false) => E::FoldLevel(5),
        (K::Char('6'), false, true, false) => E::FoldLevel(6),
        (K::Char('7'), false, true, false) => E::FoldLevel(7),
        (K::Char('8'), false, true, false) => E::FoldLevel(8),
        (K::Char('1'), false, true, true) => E::UnfoldLevel(1),
        (K::Char('2'), false, true, true) => E::UnfoldLevel(2),
        (K::Char('3'), false, true, true) => E::UnfoldLevel(3),
        (K::Char('4'), false, true, true) => E::UnfoldLevel(4),
        (K::Char('5'), false, true, true) => E::UnfoldLevel(5),
        (K::Char('6'), false, true, true) => E::UnfoldLevel(6),
        (K::Char('7'), false, true, true) => E::UnfoldLevel(7),
        (K::Char('8'), false, true, true) => E::UnfoldLevel(8),
        (K::Char('P'), true, false, true) => E::MacroPlayback,
        (K::F5, false, false, false) => E::Execute,
        (K::F1, false, false, false) => E::About,
        _ => return None,
    };
    Some(effect)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AcceleratorKey {
    Char(char),
    Numpad(u8),
    F1,
    F2,
    F3,
    F4,
    F5,
    F7,
    F8,
    F11,
    F12,
    PageUp,
    PageDown,
    Tab,
}

fn shortcut_fires(
    ctx: &egui::Context,
    key: AcceleratorKey,
    ctrl: bool,
    alt: bool,
    shift: bool,
) -> bool {
    let consumed = ctx.input_mut(|input| {
        input.consume_key(
            egui::Modifiers {
                alt,
                ctrl,
                shift,
                mac_cmd: false,
                command: false,
            },
            key.egui(),
        )
    });
    if consumed {
        return true;
    }
    if ctrl {
        // On macOS the native primary modifier is Command; accept it as the
        // Ctrl equivalent for the Notepad++ shortcut table.
        return ctx.input_mut(|input| {
            input.consume_key(
                egui::Modifiers {
                    alt,
                    ctrl: false,
                    shift,
                    mac_cmd: true,
                    command: true,
                },
                key.egui(),
            )
        });
    }
    false
}

impl AcceleratorKey {
    fn egui(self) -> egui::Key {
        match self {
            Self::Char(ch) => match ch.to_ascii_uppercase() {
                'A' => egui::Key::A,
                'B' => egui::Key::B,
                'C' => egui::Key::C,
                'D' => egui::Key::D,
                'E' => egui::Key::E,
                'F' => egui::Key::F,
                'G' => egui::Key::G,
                'H' => egui::Key::H,
                'I' => egui::Key::I,
                'J' => egui::Key::J,
                'K' => egui::Key::K,
                'L' => egui::Key::L,
                'M' => egui::Key::M,
                'N' => egui::Key::N,
                'O' => egui::Key::O,
                'P' => egui::Key::P,
                'Q' => egui::Key::Q,
                'R' => egui::Key::R,
                'S' => egui::Key::S,
                'T' => egui::Key::T,
                'U' => egui::Key::U,
                'V' => egui::Key::V,
                'W' => egui::Key::W,
                'X' => egui::Key::X,
                'Y' => egui::Key::Y,
                'Z' => egui::Key::Z,
                '0' => egui::Key::Num0,
                '1' => egui::Key::Num1,
                '2' => egui::Key::Num2,
                '3' => egui::Key::Num3,
                '4' => egui::Key::Num4,
                '5' => egui::Key::Num5,
                '6' => egui::Key::Num6,
                '7' => egui::Key::Num7,
                '8' => egui::Key::Num8,
                '9' => egui::Key::Num9,
                _ => egui::Key::A,
            },
            Self::Numpad(digit) => match digit {
                0 => egui::Key::Num0,
                1 => egui::Key::Num1,
                2 => egui::Key::Num2,
                3 => egui::Key::Num3,
                4 => egui::Key::Num4,
                5 => egui::Key::Num5,
                6 => egui::Key::Num6,
                7 => egui::Key::Num7,
                8 => egui::Key::Num8,
                _ => egui::Key::Num9,
            },
            Self::F1 => egui::Key::F1,
            Self::F2 => egui::Key::F2,
            Self::F3 => egui::Key::F3,
            Self::F4 => egui::Key::F4,
            Self::F5 => egui::Key::F5,
            Self::F7 => egui::Key::F7,
            Self::F8 => egui::Key::F8,
            Self::F11 => egui::Key::F11,
            Self::F12 => egui::Key::F12,
            Self::PageUp => egui::Key::PageUp,
            Self::PageDown => egui::Key::PageDown,
            Self::Tab => egui::Key::Tab,
        }
    }
}

/// Refined dark palette shared by the window chrome, tabs, and panels.
const DARK_BG: egui::Color32 = egui::Color32::from_rgb(15, 17, 23);
const DARK_PANEL: egui::Color32 = egui::Color32::from_rgb(23, 26, 34);
const DARK_SURFACE: egui::Color32 = egui::Color32::from_rgb(31, 35, 45);
const DARK_SURFACE_HOVER: egui::Color32 = egui::Color32::from_rgb(40, 45, 58);
const DARK_BORDER: egui::Color32 = egui::Color32::from_rgb(48, 54, 68);
const DARK_TEXT: egui::Color32 = egui::Color32::from_rgb(216, 222, 233);
const ACCENT: egui::Color32 = egui::Color32::from_rgb(79, 140, 255);
const ACCENT_SOFT: egui::Color32 = egui::Color32::from_rgba_premultiplied(37, 57, 96, 255);

const LIGHT_BG: egui::Color32 = egui::Color32::from_rgb(255, 255, 255);
const LIGHT_PANEL: egui::Color32 = egui::Color32::from_rgb(245, 246, 248);
const LIGHT_SURFACE: egui::Color32 = egui::Color32::from_rgb(236, 239, 244);
const LIGHT_SURFACE_HOVER: egui::Color32 = egui::Color32::from_rgb(226, 230, 238);
const LIGHT_BORDER: egui::Color32 = egui::Color32::from_rgb(216, 220, 228);
const LIGHT_TEXT: egui::Color32 = egui::Color32::from_rgb(31, 36, 48);
const ACCENT_LIGHT: egui::Color32 = egui::Color32::from_rgb(37, 99, 235);
const ACCENT_LIGHT_SOFT: egui::Color32 = egui::Color32::from_rgba_premultiplied(219, 231, 255, 255);

#[cfg(target_os = "macos")]
fn platform_font_files() -> (&'static [&'static str], &'static [&'static str]) {
    (
        &[
            "/System/Library/Fonts/SFNS.ttf",
            "/System/Library/Fonts/Supplemental/Arial.ttf",
        ],
        &[
            "/System/Library/Fonts/SFNSMono.ttf",
            "/System/Library/Fonts/Menlo.ttc",
            "/System/Library/Fonts/Monaco.ttf",
        ],
    )
}

#[cfg(target_os = "windows")]
fn platform_font_files() -> (&'static [&'static str], &'static [&'static str]) {
    (
        &[
            "C:\\Windows\\Fonts\\segoeui.ttf",
            "C:\\Windows\\Fonts\\tahoma.ttf",
        ],
        &[
            "C:\\Windows\\Fonts\\consola.ttf",
            "C:\\Windows\\Fonts\\lucon.ttf",
        ],
    )
}

#[cfg(all(unix, not(target_os = "macos")))]
fn platform_font_files() -> (&'static [&'static str], &'static [&'static str]) {
    (
        &[
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
            "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        ],
        &[
            "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
        ],
    )
}

/// Load the operating system's own UI and monospace fonts so the editor
/// integrates with the host desktop instead of relying only on bundled fonts.
fn install_platform_fonts(ctx: &egui::Context) {
    let (proportional, monospace) = platform_font_files();
    let mut fonts = egui::FontDefinitions::default();
    let mut names = Vec::new();
    for (kind, candidates) in [("rnp-ui", proportional), ("rnp-mono", monospace)] {
        if let Some(bytes) = candidates.iter().find_map(|path| std::fs::read(path).ok()) {
            fonts
                .font_data
                .insert(kind.to_owned(), egui::FontData::from_owned(bytes));
            names.push(kind);
        }
    }
    if let Some(ui) = names.first() {
        if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            family.insert(0, ui.to_string());
        }
    }
    if let Some(mono) = names.get(1) {
        if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
            family.insert(0, mono.to_string());
        }
    }
    ctx.set_fonts(fonts);
}

fn apply_theme(ctx: &egui::Context, dark: bool) {
    let applied = ctx.data(|data| data.get_temp::<bool>(egui::Id::new("rnp-theme-applied")));
    if applied == Some(dark) && ctx.style().visuals.dark_mode == dark {
        return;
    }
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    let (bg, panel, surface, hover, border, text, accent, accent_soft) = if dark {
        (
            DARK_BG,
            DARK_PANEL,
            DARK_SURFACE,
            DARK_SURFACE_HOVER,
            DARK_BORDER,
            DARK_TEXT,
            ACCENT,
            ACCENT_SOFT,
        )
    } else {
        (
            LIGHT_BG,
            LIGHT_PANEL,
            LIGHT_SURFACE,
            LIGHT_SURFACE_HOVER,
            LIGHT_BORDER,
            LIGHT_TEXT,
            ACCENT_LIGHT,
            ACCENT_LIGHT_SOFT,
        )
    };
    visuals.override_text_color = Some(text);
    visuals.panel_fill = panel;
    visuals.window_fill = panel;
    visuals.window_stroke = egui::Stroke::new(1.0, border);
    visuals.window_rounding = egui::Rounding::same(10.0);
    visuals.menu_rounding = egui::Rounding::same(8.0);
    visuals.faint_bg_color = surface;
    visuals.extreme_bg_color = bg;
    visuals.code_bg_color = surface;
    visuals.selection.bg_fill = accent_soft;
    visuals.selection.stroke = egui::Stroke::new(1.0, accent);
    visuals.hyperlink_color = accent;
    visuals.text_cursor.stroke = egui::Stroke::new(2.0, accent);
    visuals.widgets.noninteractive.bg_fill = panel;
    visuals.widgets.noninteractive.weak_bg_fill = panel;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, border);
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, text);
    visuals.widgets.noninteractive.rounding = egui::Rounding::same(6.0);
    visuals.widgets.inactive.bg_fill = surface;
    visuals.widgets.inactive.weak_bg_fill = surface;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, border);
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, text);
    visuals.widgets.inactive.rounding = egui::Rounding::same(6.0);
    visuals.widgets.hovered.bg_fill = hover;
    visuals.widgets.hovered.weak_bg_fill = hover;
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, accent.gamma_multiply(0.7));
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, text);
    visuals.widgets.hovered.rounding = egui::Rounding::same(6.0);
    visuals.widgets.active.bg_fill = accent;
    visuals.widgets.active.weak_bg_fill = accent;
    visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, accent);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0, egui::Color32::WHITE);
    visuals.widgets.active.rounding = egui::Rounding::same(6.0);
    visuals.widgets.open.bg_fill = surface;
    visuals.widgets.open.weak_bg_fill = surface;
    visuals.widgets.open.bg_stroke = egui::Stroke::new(1.0, accent);
    visuals.widgets.open.fg_stroke = egui::Stroke::new(1.0, text);
    visuals.widgets.open.rounding = egui::Rounding::same(6.0);
    ctx.set_visuals(visuals);
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        style.spacing.interact_size.y = 28.0;
        style.spacing.scroll.bar_width = 9.0;
        style.spacing.scroll.floating = true;
        style.spacing.menu_margin = egui::Margin::same(8.0);
        style.spacing.window_margin = egui::Margin::same(12.0);
        use egui::{FontFamily, FontId, TextStyle};
        style
            .text_styles
            .insert(TextStyle::Body, FontId::new(13.0, FontFamily::Proportional));
        style.text_styles.insert(
            TextStyle::Button,
            FontId::new(13.0, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Small,
            FontId::new(10.5, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Heading,
            FontId::new(16.0, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Monospace,
            FontId::new(13.0, FontFamily::Monospace),
        );
    });
    ctx.data_mut(|data| data.insert_temp(egui::Id::new("rnp-theme-applied"), dark));
}

#[cfg(target_os = "windows")]
fn apply_windows_titlebar(frame: &mut eframe::Frame, dark: bool) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryW(name: *const u16) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    }
    type DwmSetWindowAttribute =
        unsafe extern "system" fn(*mut c_void, u32, *const c_void, u32) -> i32;
    let Ok(handle) = frame.window_handle() else {
        return;
    };
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        return;
    };
    let hwnd = handle.hwnd.get() as *mut c_void;
    let name: Vec<u16> = "dwmapi.dll"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let module = unsafe { LoadLibraryW(name.as_ptr()) };
    if module.is_null() {
        return;
    }
    let proc_name = b"DwmSetWindowAttribute\0";
    let proc = unsafe { GetProcAddress(module, proc_name.as_ptr()) };
    if proc.is_null() {
        return;
    }
    let set_attribute: DwmSetWindowAttribute = unsafe { std::mem::transmute(proc) };
    let value: i32 = i32::from(dark);
    // DWMWA_USE_IMMERSIVE_DARK_MODE: 20 on current Windows 10/11 builds,
    // 19 on older 20H1 builds.
    unsafe {
        if set_attribute(hwnd, 20, &value as *const i32 as *const c_void, 4) != 0 {
            set_attribute(hwnd, 19, &value as *const i32 as *const c_void, 4);
        }
    }
}

#[cfg(target_os = "windows")]
fn apply_windows_app_id() {
    use std::ffi::c_void;
    #[link(name = "shell32")]
    extern "system" {
        fn SetCurrentProcessExplicitAppUserModelID(app_id: *const u16) -> i32;
    }
    let app_id: Vec<u16> = "ChensirJ.RnotepadPlusPlus\0".encode_utf16().collect();
    unsafe {
        let _ = SetCurrentProcessExplicitAppUserModelID(app_id.as_ptr());
    }
    let _ = std::mem::size_of::<*const c_void>();
}

pub struct RNotepadApp {
    state: EditorState,
    #[cfg(windows)]
    native_notifications: Option<NativeNotifications>,
    search: String,
    replacement: String,
    case_sensitive: bool,
    whole_word: bool,
    config: Config,
    status: String,
    show_settings: bool,
    cursor_lines: String,
    cursor_insert: String,
    cursor_ranges: String,
    plugins: PluginRegistry,
    cursor_set: CursorSet,
    show_plugins: bool,
    vim_insert: bool,
    macro_recording: EditorMacro,
    recording_macro: bool,
    #[cfg(windows)]
    native_plugin_commands: Vec<crate::notepadpp_plugin::PluginCommandInfo>,
    #[cfg(windows)]
    native_plugin_status: String,
    last_reported_status: String,
    last_reported_view: String,
    split_view: bool,
    secondary_state: EditorState,
    active_pane: usize,
    screenshot_path: Option<std::path::PathBuf>,
    screenshot_requested: bool,
    screenshot_frames: u32,
}

#[cfg(windows)]
struct NativeNotifications {
    plugin: crate::notepadpp_plugin::NotificationPlugin,
    ids: Vec<usize>,
    next: usize,
}

#[cfg(windows)]
impl NativeNotifications {
    fn add_tab(&mut self, is_file: bool) {
        let id = self.next;
        self.next += 1;
        self.ids.push(id);
        if is_file {
            self.plugin.emit(1006, id); // FILEBEFOREOPEN
        }
        self.plugin.emit(1010, id); // BUFFERACTIVATED
        if is_file {
            self.plugin.emit(1004, id); // FILEOPENED
        }
    }
}

fn plugin_directory() -> Option<std::path::PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(|home| std::path::PathBuf::from(home).join(".rnotepad-plus-plus/plugins"))
}

fn gui_test_coordinates(ctx: &egui::Context) -> Option<(egui::Vec2, f32)> {
    let scale = ctx.pixels_per_point();
    if cfg!(target_os = "macos") {
        ctx.input(|input| {
            let viewport = input.viewport();
            Some((
                viewport.inner_rect?.min - viewport.outer_rect?.min,
                scale / viewport.native_pixels_per_point?,
            ))
        })
    } else {
        Some((egui::Vec2::ZERO, scale))
    }
}
impl RNotepadApp {
    #[cfg(windows)]
    fn load_native_notifications(
        &mut self,
        context: &eframe::CreationContext<'_>,
    ) -> Result<(), String> {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};

        // Explicit opt-in for a trusted DLL; do not scan or load DLLs from documents.
        let Some(path) = std::env::var_os("RNP_NOTEPADPP_NOTIFY_DLL") else {
            return Ok(());
        };
        let handle = context.window_handle().map_err(|error| error.to_string())?;
        let RawWindowHandle::Win32(handle) = handle.as_raw() else {
            return Err("Missing Win32 editor window".into());
        };
        let plugin = unsafe {
            crate::notepadpp_plugin::NotificationPlugin::load(path, handle.hwnd.get() as _)
        }?;
        let mut notifications = NativeNotifications {
            plugin,
            ids: Vec::new(),
            next: 1,
        };
        for document in &self.state.documents {
            notifications.add_tab(document.path.is_some());
        }
        notifications.plugin.emit(1001, 0); // READY
        self.native_notifications = Some(notifications);
        Ok(())
    }

    #[cfg(windows)]
    fn scan_native_plugin_commands(&mut self) {
        let Some(directory) = plugin_directory() else {
            self.native_plugin_status = "No plugin directory".into();
            return;
        };
        self.native_plugin_commands.clear();
        let mut loaded = 0usize;
        let mut errors = Vec::new();
        let Ok(entries) = std::fs::read_dir(&directory) else {
            self.native_plugin_status = format!("Cannot read {}", directory.display());
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path
                .extension()
                .and_then(|value| value.to_str())
                .is_some_and(|value| value.eq_ignore_ascii_case("dll"))
            {
                continue;
            }
            match unsafe { crate::notepadpp_plugin::list_commands(&path) } {
                Ok(commands) => {
                    loaded += 1;
                    self.native_plugin_commands.extend(commands);
                }
                Err(error) => errors.push(format!("{}: {error}", path.display())),
            }
        }
        self.native_plugin_status = if errors.is_empty() {
            format!(
                "{loaded} native plugin(s), {} command(s)",
                self.native_plugin_commands.len()
            )
        } else {
            format!(
                "{loaded} native plugin(s), {} command(s); failed: {}",
                self.native_plugin_commands.len(),
                errors.join("; ")
            )
        };
    }

    #[cfg(windows)]
    fn execute_native_plugin_command(
        &mut self,
        ctx: &egui::Context,
        path: &std::path::Path,
        label: &str,
    ) {
        let (anchor, caret) = self.editor_selection(ctx);
        let document_path = self
            .state
            .active_document()
            .path
            .as_ref()
            .map(|path| path.to_string_lossy().into_owned());
        match unsafe {
            crate::notepadpp_plugin::run_command_with_document(
                path,
                label,
                &mut self.state,
                anchor.min(caret)..anchor.max(caret),
                document_path.as_deref(),
            )
        } {
            Ok(()) => self.status = format!("Ran native plugin command {label}"),
            Err(error) => self.status = format!("Native plugin {label}: {error}"),
        }
    }

    fn toggle_split_view(&mut self) -> bool {
        self.split_view = !self.split_view;
        if !self.split_view {
            self.active_pane = 0;
        }
        self.split_view
    }

    /// Move the active document from one view to the other and make it
    /// active there (`IDM_VIEW_GOTO_ANOTHER_VIEW`).
    fn move_active_document_to_other_view(&mut self) -> bool {
        let from_secondary = self.active_pane == 1;
        let document = if from_secondary {
            let active = self
                .secondary_state
                .active
                .min(self.secondary_state.documents.len().saturating_sub(1));
            let document = self.secondary_state.documents.remove(active);
            if self.secondary_state.documents.is_empty() {
                self.secondary_state
                    .documents
                    .push(crate::editor::Document::new("Untitled"));
                self.secondary_state.active = 0;
            } else if self.secondary_state.active >= self.secondary_state.documents.len() {
                self.secondary_state.active = self.secondary_state.documents.len() - 1;
            }
            document
        } else {
            let active = self
                .state
                .active
                .min(self.state.documents.len().saturating_sub(1));
            let document = self.state.documents.remove(active);
            if self.state.documents.is_empty() {
                self.state
                    .documents
                    .push(crate::editor::Document::new("Untitled"));
                self.state.active = 0;
            } else if self.state.active >= self.state.documents.len() {
                self.state.active = self.state.documents.len() - 1;
            }
            document
        };
        let to = if from_secondary {
            &mut self.state
        } else {
            &mut self.secondary_state
        };
        to.documents.push(document);
        to.active = to.documents.len() - 1;
        self.active_pane = if from_secondary { 0 } else { 1 };
        self.split_view = true;
        true
    }

    fn select_search_span(&mut self, ctx: &egui::Context, span: Option<(usize, usize)>) -> bool {
        if let Some((start, end)) = span {
            self.cursor_set.positions = vec![(start, end)];
            self.set_editor_caret(ctx, start);
            true
        } else {
            false
        }
    }

    fn selection_text(&self) -> Option<String> {
        let text = &self.state.active_document().text;
        let (anchor, caret) = *self.cursor_set.positions.first()?;
        let (start, end) = (anchor.min(caret), anchor.max(caret));
        if start == end || end > text.len() {
            return None;
        }
        Some(text[start..end].to_string())
    }

    fn switch_view(&mut self) -> usize {
        if !self.split_view {
            self.split_view = true;
            return self.active_pane;
        }
        self.active_pane = 1 - self.active_pane;
        self.active_pane
    }

    fn new_document(&mut self) {
        self.state.new_document();
        #[cfg(windows)]
        if let Some(notifications) = &mut self.native_notifications {
            notifications.add_tab(false);
        }
    }

    fn close_active_document(&mut self) {
        let index = self.state.active;
        #[cfg(windows)]
        if let Some(notifications) = &mut self.native_notifications {
            notifications.plugin.emit(1003, notifications.ids[index]); // FILEBEFORECLOSE
        }
        self.state.close_document(index);
        #[cfg(windows)]
        if let Some(notifications) = &mut self.native_notifications {
            let closed = notifications.ids.remove(index);
            notifications
                .plugin
                .emit(1010, notifications.ids[self.state.active]); // BUFFERACTIVATED
            notifications.plugin.emit(1005, closed); // FILECLOSED
        }
    }

    fn with_path(path: Option<std::path::PathBuf>) -> Self {
        let mut app = Self::default();
        if let Some(path) = path {
            let _ = app.state.open_document(path);
        } else if let Some(session_path) = Session::default_path() {
            for path in Session::load(&session_path)
                .existing_paths()
                .cloned()
                .collect::<Vec<_>>()
            {
                let _ = app.state.open_document(path);
            }
        }
        app
    }
}
impl Default for RNotepadApp {
    fn default() -> Self {
        Self {
            state: EditorState::new(),
            #[cfg(windows)]
            native_notifications: None,
            search: String::new(),
            replacement: String::new(),
            case_sensitive: false,
            whole_word: false,
            config: Config::load(),
            status: String::from("Ready"),
            show_settings: false,
            cursor_lines: String::new(),
            cursor_insert: String::new(),
            cursor_ranges: String::new(),
            plugins: PluginRegistry::new(),
            cursor_set: CursorSet::default(),
            show_plugins: false,
            vim_insert: true,
            macro_recording: EditorMacro::default(),
            recording_macro: false,
            #[cfg(windows)]
            native_plugin_commands: Vec::new(),
            #[cfg(windows)]
            native_plugin_status: String::new(),
            last_reported_status: String::new(),
            last_reported_view: String::new(),
            split_view: false,
            secondary_state: EditorState::new(),
            active_pane: 0,
            screenshot_path: std::env::var_os("RNP_GUI_SCREENSHOT")
                .map(std::path::PathBuf::from),
            screenshot_requested: false,
            screenshot_frames: 0,
        }
    }
}

/// Write an egui framebuffer capture as a non-premultiplied RGBA PNG.
fn write_screenshot_png(
    path: &std::path::Path,
    image: &egui::ColorImage,
) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|error| error.to_string())?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), image.size[0] as u32, image.size[1] as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|error| error.to_string())?;
    let mut bytes = Vec::with_capacity(image.pixels.len() * 4);
    for pixel in &image.pixels {
        let [r, g, b, a] = pixel.to_srgba_unmultiplied();
        bytes.extend_from_slice(&[r, g, b, a]);
    }
    writer
        .write_image_data(&bytes)
        .map_err(|error| error.to_string())
}
impl RNotepadApp {
    fn editor_selection(&self, ctx: &egui::Context) -> (usize, usize) {
        let id = egui::Id::new(("document-editor", self.state.active));
        egui::TextEdit::load_state(ctx, id)
            .and_then(|state| state.cursor.char_range())
            .filter(|_| self.state.active_document().folded_headers.is_empty())
            .map_or_else(
                || (0, 0),
                |range| {
                    let text = &self.state.active_document().text;
                    let byte = |index| {
                        text.char_indices()
                            .nth(index)
                            .map_or(text.len(), |(offset, _)| offset)
                    };
                    (byte(range.secondary.index), byte(range.primary.index))
                },
            )
    }

    fn set_editor_caret(&self, ctx: &egui::Context, offset: usize) {
        self.set_editor_selection(ctx, offset, offset);
    }

    fn set_editor_selection(&self, ctx: &egui::Context, anchor: usize, caret: usize) {
        let id = egui::Id::new(("document-editor", self.state.active));
        let text = &self.state.active_document().text;
        let index = |offset: usize| text[..offset.min(text.len())].chars().count();
        let mut state = egui::TextEdit::load_state(ctx, id).unwrap_or_default();
        state
            .cursor
            .set_char_range(Some(egui::text::CCursorRange::two(
                egui::text::CCursor::new(index(anchor)),
                egui::text::CCursor::new(index(caret)),
            )));
        state.store(ctx, id);
    }
}

impl eframe::App for RNotepadApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        #[cfg(windows)]
        let mut pending_native_plugin: Option<(std::path::PathBuf, String)> = None;
        let configured_theme = std::env::var("RNP_GUI_THEME")
            .unwrap_or_else(|_| self.config.theme.clone());
        let dark = match configured_theme.as_str() {
            "light" => false,
            "dark" => true,
            _ => ctx
                .system_theme()
                .map_or(true, |theme| theme == egui::Theme::Dark),
        };
        apply_theme(ctx, dark);
        if let Some(path) = self.screenshot_path.clone() {
            let captures: Vec<egui::ColorImage> = ctx.input(|input| {
                input
                    .events
                    .iter()
                    .filter_map(|event| match event {
                        egui::Event::Screenshot { image, .. } => Some((**image).clone()),
                        _ => None,
                    })
                    .collect()
            });
            if let Some(image) = captures.into_iter().last() {
                match write_screenshot_png(&path, &image) {
                    Ok(()) => {
                        eprintln!(
                            "RNP_GUI_SCREENSHOT_SAVED {} {} {}",
                            path.display(),
                            image.size[0],
                            image.size[1]
                        );
                        self.status = format!(
                            "Screenshot saved ({}x{})",
                            image.size[0], image.size[1]
                        );
                    }
                    Err(error) => eprintln!("RNP_GUI_SCREENSHOT_ERROR {error}"),
                }
                self.screenshot_path = None;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
            self.screenshot_frames = self.screenshot_frames.saturating_add(1);
            if !self.screenshot_requested && self.screenshot_frames >= 3 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
                self.screenshot_requested = true;
            }
            ctx.request_repaint();
        }
        #[cfg(target_os = "macos")]
        {
            crate::gui_macos::install();
            crate::gui_macos::sync_appearance(dark);
            if let Some(command) = crate::gui_macos::poll() {
                use crate::gui_macos as m;
                match command {
                    m::CMD_NEW => {
                        self.new_document();
                        self.status = "New document".into();
                    }
                    m::CMD_OPEN => self.status = "Open uses the native file dialog".into(),
                    m::CMD_SAVE => {
                        self.status = match self.state.active_document_mut().save() {
                            Ok(()) => "Saved".into(),
                            Err(error) => error.to_string(),
                        };
                    }
                    m::CMD_SAVE_ALL => {
                        let mut count = 0usize;
                        for document in &mut self.state.documents {
                            if document.path.is_some() && document.save().is_ok() {
                                count += 1;
                            }
                        }
                        self.status = format!("Saved {count} document(s)");
                    }
                    m::CMD_CLOSE => {
                        self.close_active_document();
                        self.status = "Closed document".into();
                    }
                    m::CMD_PRINT => self.status = "Print".into(),
                    m::CMD_UNDO => {
                        self.state.undo();
                        self.status = "Undid last edit".into();
                    }
                    m::CMD_REDO => {
                        self.state.redo();
                        self.status = "Redid last edit".into();
                    }
                    m::CMD_FIND => self.status = "Focus Find/Replace".into(),
                    m::CMD_REPLACE => self.status = "Replace".into(),
                    m::CMD_FULLSCREEN => self.status = "Full screen toggle".into(),
                    m::CMD_SETTINGS => self.show_settings = !self.show_settings,
                    m::CMD_PLUGINS => self.show_plugins = !self.show_plugins,
                    m::CMD_ABOUT => self.status = "About Rnotepad ++".into(),
                    m::CMD_TOGGLE_THEME => {
                        self.config.theme = if dark { "light".into() } else { "dark".into() };
                    }
                    m::CMD_SPLIT => {
                        let split = self.toggle_split_view();
                        self.status = if split {
                            "Split view opened".into()
                        } else {
                            "Split view closed".into()
                        };
                    }
                    _ => {}
                }
            }
        }
        #[cfg(target_os = "windows")]
        apply_windows_titlebar(_frame, dark);
        if ctx.input(|i| {
            i.modifiers.command && i.modifiers.alt && i.key_pressed(egui::Key::ArrowDown)
        }) {
            let next = self
                .cursor_lines
                .split(',')
                .filter_map(|v| v.trim().parse::<usize>().ok())
                .max()
                .unwrap_or(1)
                + 1;
            if !self.cursor_lines.is_empty() {
                self.cursor_lines.push(',');
            }
            self.cursor_lines.push_str(&next.to_string());
            self.status = format!("Added cursor at line {next}");
        }
        if ctx
            .input(|i| i.modifiers.command && i.modifiers.alt && i.key_pressed(egui::Key::ArrowUp))
        {
            let mut lines: Vec<_> = self
                .cursor_lines
                .split(',')
                .map(str::trim)
                .filter(|x| !x.is_empty())
                .collect();
            lines.pop();
            self.cursor_lines = lines.join(",");
            self.status = "Removed last cursor".into();
        }
        if ctx.input(|i| {
            i.modifiers.command && !i.modifiers.alt && i.key_pressed(egui::Key::ArrowRight)
        }) {
            let extend = ctx.input(|i| i.modifiers.shift);
            self.cursor_set
                .move_horizontal(1, self.state.active_document().text.len(), extend);
            self.status = format!("{} cursor(s) moved right", self.cursor_set.ranges().len());
        }
        if ctx.input(|i| {
            (i.modifiers.command || i.modifiers.ctrl)
                && i.modifiers.alt
                && i.key_pressed(egui::Key::ArrowRight)
        }) {
            let extend = ctx.input(|i| i.modifiers.shift);
            self.cursor_set
                .move_word(&self.state.active_document().text, true, extend);
            self.status = "Moved to next word".into();
        }
        if ctx.input(|i| {
            i.modifiers.command && !i.modifiers.alt && i.key_pressed(egui::Key::ArrowLeft)
        }) {
            let extend = ctx.input(|i| i.modifiers.shift);
            self.cursor_set
                .move_horizontal(-1, self.state.active_document().text.len(), extend);
            self.status = format!("{} cursor(s) moved left", self.cursor_set.ranges().len());
        }
        if ctx.input(|i| {
            (i.modifiers.command || i.modifiers.ctrl)
                && i.modifiers.alt
                && i.key_pressed(egui::Key::ArrowLeft)
        }) {
            let extend = ctx.input(|i| i.modifiers.shift);
            self.cursor_set
                .move_word(&self.state.active_document().text, false, extend);
            self.status = "Moved to previous word".into();
        }
        let keymap = self.config.keymap.clone();
        if keymap == "vim" && !self.vim_insert {
            for (key, delta) in [
                (egui::Key::H, -1isize),
                (egui::Key::L, 1),
                (egui::Key::J, 1),
                (egui::Key::K, -1),
            ] {
                if ctx.input(|i| i.key_pressed(key)) {
                    let vertical = matches!(key, egui::Key::J | egui::Key::K);
                    if vertical {
                        self.cursor_set.move_vertical(
                            &self.state.active_document().text,
                            delta,
                            false,
                        );
                    } else {
                        self.cursor_set.move_horizontal(
                            delta,
                            self.state.active_document().text.len(),
                            false,
                        );
                    }
                }
            }
            if ctx.input(|i| i.key_pressed(egui::Key::I)) {
                self.cursor_set.move_line_boundary(
                    &self.state.active_document().text,
                    false,
                    false,
                );
                self.vim_insert = true;
            }
            if ctx.input(|i| i.key_pressed(egui::Key::A)) {
                self.cursor_set
                    .move_line_boundary(&self.state.active_document().text, true, false);
                self.vim_insert = true;
            }
            if ctx.input(|i| i.key_pressed(egui::Key::W)) {
                self.cursor_set
                    .move_word(&self.state.active_document().text, true, false);
            }
            if ctx.input(|i| i.key_pressed(egui::Key::B)) {
                self.cursor_set
                    .move_word(&self.state.active_document().text, false, false);
            }
            if ctx.input(|i| i.key_pressed(egui::Key::Num0)) {
                self.cursor_set.move_line_boundary(
                    &self.state.active_document().text,
                    false,
                    false,
                );
            }
            if ctx.input(|i| i.modifiers.shift && i.key_pressed(egui::Key::Num4)) {
                self.cursor_set
                    .move_line_boundary(&self.state.active_document().text, true, false);
            }
            if ctx.input(|i| i.key_pressed(egui::Key::X)) {
                let count = self.state.delete_at_cursors(&mut self.cursor_set);
                self.status = format!("Deleted {count} character(s)");
            }
            if ctx.input(|i| i.key_pressed(egui::Key::O)) {
                let mut positions: Vec<usize> =
                    self.cursor_set.ranges().iter().map(|(_, p)| *p).collect();
                self.state.insert_at_cursors(&mut positions, "\n");
                self.cursor_set = CursorSet::default();
                for position in positions {
                    self.cursor_set.add_cursor(position);
                }
                self.vim_insert = true;
                self.status = "Opened line below".into();
            }
        }
        if keymap == "emacs" {
            for (key, delta) in [(egui::Key::F, 1isize), (egui::Key::B, -1)] {
                if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(key)) {
                    self.cursor_set.move_horizontal(
                        delta,
                        self.state.active_document().text.len(),
                        false,
                    );
                }
            }
        }
        if keymap != "emacs"
            && ctx
                .input(|i| (i.modifiers.command || i.modifiers.ctrl) && i.key_pressed(egui::Key::A))
        {
            self.cursor_set
                .select_all(&self.state.active_document().text);
            self.status = "Selected all".into();
        }
        if ctx.input(|i| (i.modifiers.command || i.modifiers.ctrl) && i.key_pressed(egui::Key::L)) {
            self.cursor_set
                .select_lines(&self.state.active_document().text);
            self.status = "Selected current line(s)".into();
        }
        if ctx
            .input(|i| (i.modifiers.command || i.modifiers.ctrl) && i.key_pressed(egui::Key::Home))
        {
            let extend = ctx.input(|i| i.modifiers.shift);
            self.cursor_set.move_horizontal(
                -(self.state.active_document().text.len() as isize),
                self.state.active_document().text.len(),
                extend,
            );
            self.status = "Moved to document start".into();
        }
        if ctx.input(|i| (i.modifiers.command || i.modifiers.ctrl) && i.key_pressed(egui::Key::End))
        {
            let extend = ctx.input(|i| i.modifiers.shift);
            self.cursor_set.move_horizontal(
                self.state.active_document().text.len() as isize,
                self.state.active_document().text.len(),
                extend,
            );
            self.status = "Moved to document end".into();
        }
        if ctx.input(|i| (i.modifiers.command || i.modifiers.ctrl) && i.key_pressed(egui::Key::Z)) {
            self.state.undo();
            self.status = "Undid last edit".into();
        }
        if ctx.input(|i| (i.modifiers.command || i.modifiers.ctrl) && i.key_pressed(egui::Key::Y)) {
            self.state.redo();
            self.status = "Redid last edit".into();
        }
        if ctx.input(|i| {
            (i.modifiers.command || i.modifiers.ctrl)
                && i.modifiers.alt
                && i.key_pressed(egui::Key::R)
        }) {
            self.recording_macro = !self.recording_macro;
            self.status = if self.recording_macro {
                "Macro recording started".into()
            } else {
                "Macro recording stopped".into()
            };
        }
        if ctx.input(|i| {
            (i.modifiers.command || i.modifiers.ctrl)
                && i.modifiers.alt
                && i.key_pressed(egui::Key::P)
        }) {
            self.macro_recording
                .replay(&mut self.state, &mut self.cursor_set);
            self.status = format!(
                "Replayed {} macro action(s)",
                self.macro_recording.actions().len()
            );
        }
        if keymap == "emacs" {
            if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::T)) {
                let count = self.state.transpose_chars(&mut self.cursor_set);
                self.status = format!("Transposed {count} character pair(s)");
            }
            for (key, delta) in [(egui::Key::N, 1isize), (egui::Key::P, -1)] {
                if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(key)) {
                    self.cursor_set
                        .move_vertical(&self.state.active_document().text, delta, false);
                }
            }
        }
        if keymap == "emacs" {
            if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::A)) {
                self.cursor_set.move_line_boundary(
                    &self.state.active_document().text,
                    false,
                    false,
                );
            }
            if ctx.input(|i| i.key_pressed(egui::Key::G)) {
                self.cursor_set.move_horizontal(
                    self.state.active_document().text.len() as isize,
                    self.state.active_document().text.len(),
                    false,
                );
                self.status = "Moved to end of document".into();
            }
            if ctx.input(|i| i.key_pressed(egui::Key::U)) {
                self.state.undo();
                self.status = "Undid last edit".into();
            }
            if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::R)) {
                self.state.redo();
                self.status = "Redid last edit".into();
            }
            if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::E)) {
                self.cursor_set
                    .move_line_boundary(&self.state.active_document().text, true, false);
            }
            if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::D)) {
                let count = self.state.delete_at_cursors(&mut self.cursor_set);
                self.status = format!("Deleted {count} character(s)");
            }
            if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::H)) {
                let count = self.state.backspace_at_cursors(&mut self.cursor_set);
                self.status = format!("Deleted {count} character(s) backward");
            }
            if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::K)) {
                let count = self.state.delete_to_line_end(&mut self.cursor_set);
                self.status = format!("Deleted to end of line ({count})");
            }
        }
        if self.recording_macro {
            let typed: Vec<String> = ctx.input(|input| {
                input
                    .events
                    .iter()
                    .filter_map(|event| match event {
                        egui::Event::Text(text) => Some(text.clone()),
                        _ => None,
                    })
                    .collect()
            });
            for text in typed {
                self.macro_recording.record_insert(text);
            }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Backspace)) {
            if self.recording_macro {
                self.macro_recording.record_delete_backward();
            }
            let word = ctx.input(|i| i.modifiers.ctrl || i.modifiers.command);
            let count = if word {
                self.state.delete_word_backward(&mut self.cursor_set)
            } else {
                self.state.backspace_at_cursors(&mut self.cursor_set)
            };
            self.status = format!("Deleted {count} character(s) backward");
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Delete)) {
            let word = ctx.input(|i| i.modifiers.ctrl || i.modifiers.command);
            let count = if word {
                self.state.delete_word_forward(&mut self.cursor_set)
            } else {
                self.state.delete_at_cursors(&mut self.cursor_set)
            };
            self.status = if word {
                format!("Deleted {count} word(s) forward")
            } else {
                format!("Deleted {count} character(s)")
            };
        }
        if ctx.input(|i| {
            (i.modifiers.command || i.modifiers.ctrl)
                && i.modifiers.shift
                && i.key_pressed(egui::Key::K)
        }) {
            let count = self.state.delete_lines_at_cursors(&mut self.cursor_set);
            self.status = format!("Deleted {count} line(s)");
        }
        if ctx.input(|i| {
            (i.modifiers.command || i.modifiers.ctrl)
                && i.modifiers.shift
                && i.key_pressed(egui::Key::ArrowUp)
        }) {
            let count = self.state.move_lines(&mut self.cursor_set, -1);
            self.status = format!("Moved {count} line(s) up");
        }
        if ctx.input(|i| {
            (i.modifiers.command || i.modifiers.ctrl)
                && i.modifiers.shift
                && i.key_pressed(egui::Key::ArrowDown)
        }) {
            let count = self.state.move_lines(&mut self.cursor_set, 1);
            self.status = format!("Moved {count} line(s) down");
        }
        if ctx
            .input(|i| (i.modifiers.command || i.modifiers.ctrl) && i.key_pressed(egui::Key::Slash))
        {
            let language = Language::from_path(self.state.active_document().path.as_deref());
            let marker = match language {
                Language::Shell | Language::Python | Language::Ruby => "# ",
                Language::Sql => "-- ",
                _ => "// ",
            };
            let count = self
                .state
                .toggle_line_comments_with_marker(&mut self.cursor_set, marker);
            self.status = format!("Toggled comments on {count} line(s)");
        }
        if ctx.input(|i| {
            (i.modifiers.command || i.modifiers.ctrl)
                && i.modifiers.shift
                && i.key_pressed(egui::Key::U)
        }) {
            let count = self.state.uppercase_selections(&mut self.cursor_set);
            self.status = format!("Uppercased {count} selection(s)");
        }
        if ctx.input(|i| {
            (i.modifiers.command || i.modifiers.ctrl)
                && i.modifiers.shift
                && i.key_pressed(egui::Key::L)
        }) {
            let count = self.state.lowercase_selections(&mut self.cursor_set);
            self.status = format!("Lowercased {count} selection(s)");
        }
        if ctx.input(|i| {
            (i.modifiers.command || i.modifiers.ctrl)
                && i.modifiers.alt
                && i.key_pressed(egui::Key::U)
        }) {
            let count = self.state.toggle_case_selections(&mut self.cursor_set);
            self.status = format!("Toggled case on {count} selection(s)");
        }
        if ctx.input(|i| {
            (i.modifiers.command || i.modifiers.ctrl)
                && i.modifiers.alt
                && i.key_pressed(egui::Key::W)
        }) {
            self.cursor_set
                .select_words(&self.state.active_document().text);
            self.status = "Selected word(s)".into();
        }
        if ctx.input(|i| {
            (i.modifiers.command || i.modifiers.ctrl)
                && i.modifiers.alt
                && i.key_pressed(egui::Key::Enter)
        }) {
            let count = self
                .cursor_set
                .select_all_occurrences(&self.state.active_document().text);
            self.status = format!("Selected {count} occurrence(s)");
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::CloseBracket)) {
            let count = self.state.indent_lines_at_cursors(&mut self.cursor_set);
            self.status = format!("Indented {count} line(s)");
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::OpenBracket)) {
            let count = self.state.unindent_lines_at_cursors(&mut self.cursor_set);
            self.status = format!("Unindented {count} line(s)");
        }
        if ctx.input(|i| {
            (i.modifiers.command || i.modifiers.ctrl) && i.key_pressed(egui::Key::J)
        }) {
            let count = self.state.join_lines_at_cursors(&mut self.cursor_set);
            self.status = format!("Joined {count} line break(s)");
        }
        if ctx.input(|i| i.modifiers.alt && i.key_pressed(egui::Key::ArrowUp)) {
            let count = self.state.move_lines(&mut self.cursor_set, -1);
            self.status = format!("Moved {count} line(s) up");
        }
        if ctx.input(|i| i.modifiers.alt && i.key_pressed(egui::Key::ArrowDown)) {
            let count = self.state.move_lines(&mut self.cursor_set, 1);
            self.status = format!("Moved {count} line(s) down");
        }
        if ctx.input(|i| {
            (i.modifiers.command || i.modifiers.ctrl)
                && i.modifiers.alt
                && !i.modifiers.shift
                && i.key_pressed(egui::Key::S)
        }) {
            let count = self.state.sort_lines_at_cursors(&self.cursor_set);
            self.status = format!("Sorted {count} line(s)");
        }
        if ctx.input(|i| {
            (i.modifiers.command || i.modifiers.ctrl)
                && i.modifiers.alt
                && i.modifiers.shift
                && i.key_pressed(egui::Key::S)
        }) {
            let count = self
                .state
                .sort_lines_at_cursors_with_order(&self.cursor_set, true);
            self.status = format!("Sorted {count} line(s) descending");
        }
        if ctx.input(|i| {
            (i.modifiers.command || i.modifiers.ctrl)
                && i.modifiers.alt
                && i.key_pressed(egui::Key::T)
        }) {
            let count = self.state.trim_trailing_whitespace();
            self.status = format!("Trimmed trailing whitespace on {count} line(s)");
        }
        if ctx.input(|i| {
            (i.modifiers.command || i.modifiers.ctrl)
                && i.modifiers.alt
                && i.key_pressed(egui::Key::D)
        }) {
            let count = self.state.remove_duplicate_lines();
            self.status = format!("Removed {count} duplicate line(s)");
        }
        if keymap == "vim" && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.vim_insert = false;
            self.status = "Vim normal mode".into();
        }
        if let Some(effect) = [
            (AcceleratorKey::Char('N'), true, false, false),
            (AcceleratorKey::Char('O'), true, false, false),
            (AcceleratorKey::Char('R'), true, false, false),
            (AcceleratorKey::Char('S'), true, false, false),
            (AcceleratorKey::Char('S'), true, true, false),
            (AcceleratorKey::Char('S'), true, false, true),
            (AcceleratorKey::Char('W'), true, false, false),
            (AcceleratorKey::Char('W'), true, false, true),
            (AcceleratorKey::Char('P'), true, false, false),
            (AcceleratorKey::Char('T'), true, false, true),
            (AcceleratorKey::F1, false, false, false),
            (AcceleratorKey::F3, false, false, false),
            (AcceleratorKey::F3, false, false, true),
            (AcceleratorKey::F3, true, false, false),
            (AcceleratorKey::F3, true, false, true),
            (AcceleratorKey::F3, true, true, false),
            (AcceleratorKey::F3, true, true, true),
            (AcceleratorKey::F4, false, false, false),
            (AcceleratorKey::F4, false, false, true),
            (AcceleratorKey::F5, false, false, false),
            (AcceleratorKey::F7, false, false, false),
            (AcceleratorKey::F11, false, false, false),
            (AcceleratorKey::F12, false, false, false),
            (AcceleratorKey::F8, false, false, false),
            (AcceleratorKey::F2, true, false, false),
            (AcceleratorKey::F2, false, false, false),
            (AcceleratorKey::F2, false, false, true),
            (AcceleratorKey::Char('H'), true, false, false),
            (AcceleratorKey::Char('G'), true, false, false),
            (AcceleratorKey::Char('B'), true, false, false),
            (AcceleratorKey::Char('B'), true, true, false),
            (AcceleratorKey::Char('M'), true, false, false),
            (AcceleratorKey::Char('P'), true, false, true),
            (AcceleratorKey::PageDown, true, false, false),
            (AcceleratorKey::PageUp, true, false, false),
            (AcceleratorKey::PageDown, true, false, true),
            (AcceleratorKey::PageUp, true, false, true),
            (AcceleratorKey::Tab, true, false, false),
            (AcceleratorKey::Tab, true, false, true),
            (AcceleratorKey::Char('F'), true, false, true),
            (AcceleratorKey::Char('T'), true, false, true),
            (AcceleratorKey::Char('H'), false, true, false),
            (AcceleratorKey::Char('0'), false, true, false),
            (AcceleratorKey::Char('0'), false, true, true),
            (AcceleratorKey::Char('F'), true, true, false),
            (AcceleratorKey::Char('F'), true, true, true),
            (AcceleratorKey::Char('1'), true, false, true),
            (AcceleratorKey::Char('2'), true, false, true),
            (AcceleratorKey::Char('3'), true, false, true),
            (AcceleratorKey::Char('4'), true, false, true),
            (AcceleratorKey::Char('5'), true, false, true),
            (AcceleratorKey::Char('0'), true, false, true),
            (AcceleratorKey::Char('1'), true, false, false),
            (AcceleratorKey::Char('2'), true, false, false),
            (AcceleratorKey::Char('3'), true, false, false),
            (AcceleratorKey::Char('4'), true, false, false),
            (AcceleratorKey::Char('5'), true, false, false),
            (AcceleratorKey::Char('0'), true, false, false),
            (AcceleratorKey::Numpad(1), true, false, false),
            (AcceleratorKey::Numpad(2), true, false, false),
            (AcceleratorKey::Numpad(3), true, false, false),
            (AcceleratorKey::Numpad(4), true, false, false),
            (AcceleratorKey::Numpad(5), true, false, false),
            (AcceleratorKey::Numpad(6), true, false, false),
            (AcceleratorKey::Numpad(7), true, false, false),
            (AcceleratorKey::Numpad(8), true, false, false),
            (AcceleratorKey::Numpad(9), true, false, false),
            (AcceleratorKey::Char('I'), true, true, false),
            (AcceleratorKey::Char('R'), true, false, false),
            (AcceleratorKey::Char('S'), true, false, true),
            (AcceleratorKey::Char('1'), false, true, false),
            (AcceleratorKey::Char('2'), false, true, false),
            (AcceleratorKey::Char('3'), false, true, false),
            (AcceleratorKey::Char('4'), false, true, false),
            (AcceleratorKey::Char('5'), false, true, false),
            (AcceleratorKey::Char('6'), false, true, false),
            (AcceleratorKey::Char('7'), false, true, false),
            (AcceleratorKey::Char('8'), false, true, false),
            (AcceleratorKey::Char('1'), false, true, true),
            (AcceleratorKey::Char('2'), false, true, true),
            (AcceleratorKey::Char('3'), false, true, true),
            (AcceleratorKey::Char('4'), false, true, true),
            (AcceleratorKey::Char('5'), false, true, true),
            (AcceleratorKey::Char('6'), false, true, true),
            (AcceleratorKey::Char('7'), false, true, true),
            (AcceleratorKey::Char('8'), false, true, true),
            (AcceleratorKey::F3, true, false, false),
        ]
        .into_iter()
        .find_map(|(key, ctrl, alt, shift)| {
            shortcut_fires(ctx, key, ctrl, alt, shift)
                .then(|| shortcut_effect(key, ctrl, alt, shift))
                .flatten()
        }) {
            use AcceleratorEffect as E;
            match effect {
                E::NewDocument => {
                    self.new_document();
                    self.status = "New document".into();
                }
                E::Save => {
                    self.status = match self.state.active_document_mut().save() {
                        Ok(()) => "Saved".into(),
                        Err(error) => error.to_string(),
                    };
                }
                E::OpenDocument => self.status = "Open uses the native file dialog".into(),
                E::ReloadDocument => {
                    let caret = self.cursor_set.positions.first().map_or(0, |(_, p)| *p);
                    self.status = match self.state.reload_active_document(caret) {
                        Ok(true) => {
                            self.set_editor_caret(ctx, caret);
                            "Reloaded from disk".into()
                        }
                        Ok(false) => "Reload skipped for untitled document".into(),
                        Err(error) => error.to_string(),
                    };
                }
                E::SaveAs => self.status = "Save As uses the native file dialog".into(),
                E::SaveAll => {
                    let mut count = 0usize;
                    for document in &mut self.state.documents {
                        if document.path.is_some() && document.save().is_ok() {
                            count += 1;
                        }
                    }
                    self.status = format!("Saved {count} document(s)");
                }
                E::Close => {
                    self.close_active_document();
                    self.status = "Closed document".into();
                }
                E::CloseAll => {
                    self.state.close_all_documents();
                    self.cursor_set = CursorSet::default();
                    self.status = "Closed all documents".into();
                }
                E::Print => self.status = "Print".into(),
                E::RestoreLastClosed => {
                    self.status = if self.state.restore_last_closed() {
                        "Restored last closed document".into()
                    } else {
                        "No recently closed document".into()
                    };
                }
                E::Exit => self.status = "Exit".into(),
                E::Find => {
                    ctx.memory_mut(|m| m.request_focus(egui::Id::new("find")));
                    self.status = "Focus Find/Replace".into();
                }
                E::FindInFiles => self.status = "Find in Files panel".into(),
                E::FindNext | E::FindPrevious => {
                    let forward = matches!(effect, E::FindNext);
                    let caret = self
                        .cursor_set
                        .positions
                        .first()
                        .map_or(0, |(_, position)| *position);
                    let span = self.state.find_span(
                        &self.search,
                        caret,
                        forward,
                        self.case_sensitive,
                        self.whole_word,
                    );
                    self.status = if self.select_search_span(ctx, span) {
                        if forward { "Find Next".into() } else { "Find Previous".into() }
                    } else {
                        "No match".into()
                    };
                }
                E::SetAndFindNext | E::SetAndFindPrevious => {
                    let forward = matches!(effect, E::SetAndFindNext);
                    // `setSearchTextWithSettings`: the selected text replaces
                    // the Find field when fillFindFieldWithSelected is on.
                    if let Some(selected) = self.selection_text() {
                        self.search = selected;
                    }
                    let (anchor, caret) = self
                        .cursor_set
                        .positions
                        .first()
                        .copied()
                        .unwrap_or((0, 0));
                    let from = if forward {
                        anchor.max(caret)
                    } else {
                        anchor.min(caret)
                    };
                    let span = self.state.find_span(
                        &self.search,
                        from,
                        forward,
                        self.case_sensitive,
                        self.whole_word,
                    );
                    self.status = if self.select_search_span(ctx, span) {
                        if forward {
                            "Set Find and Find Next".into()
                        } else {
                            "Set Find and Find Previous".into()
                        }
                    } else {
                        "No match".into()
                    };
                }
                E::VolatileFindNext | E::VolatileFindPrevious => {
                    // Ctrl+Alt+F3 / Ctrl+Alt+Shift+F3: search the selected
                    // text case-insensitively with wrap-around, without
                    // touching the Find dialog's query.
                    let forward = matches!(effect, E::VolatileFindNext);
                    let caret = self
                        .cursor_set
                        .positions
                        .first()
                        .map_or(0, |(anchor, position)| (*anchor).max(*position));
                    let query = self.selection_text();
                    let span = query.as_deref().and_then(|query| {
                        self.state.find_span(query, caret, forward, false, false)
                    });
                    self.status = if self.select_search_span(ctx, span) {
                        if forward {
                            "Volatile Find Next".into()
                        } else {
                            "Volatile Find Previous".into()
                        }
                    } else {
                        "No selection to search".into()
                    };
                }
                E::Replace => {
                    ctx.memory_mut(|m| m.request_focus(egui::Id::new("find")));
                    self.status = "Replace".into();
                }
                E::IncrementalFind => self.status = "Incremental search".into(),
                E::FocusResults => self.status = "Focus on search results".into(),
                E::PreviousFound => self.status = "Go to previous search result".into(),
                E::NextFound => self.status = "Go to next search result".into(),
                E::GoToLine => self.status = "Go to Line panel".into(),
                E::MatchingBrace => {
                    let caret = self.cursor_set.positions.first().map_or(0, |(_, p)| *p);
                    if let Some(target) = self.state.goto_matching_brace(caret) {
                        self.cursor_set.positions = vec![(target, target)];
                        self.set_editor_caret(ctx, target);
                        self.status = format!("Moved to matching brace at byte {target}");
                    } else {
                        self.status = "No matching brace".into();
                    }
                }
                E::SelectMatchingBraces => {
                    let caret = self.cursor_set.positions.first().map_or(0, |(_, p)| *p);
                    if let Some((start, end)) = self.state.select_matching_braces(caret) {
                        self.cursor_set.positions = vec![(start, end)];
                        self.set_editor_caret(ctx, start);
                        self.status = format!("Selected matching braces at {start}..{end}");
                    } else {
                        self.status = "No matching braces".into();
                    }
                }
                E::Mark => self.status = "Toggled find mark".into(),
                E::PreviousMarker(label) => self.status = format!("Previous style marker {label}"),
                E::NextMarker(label) => self.status = format!("Next style marker {label}"),
                E::ToggleBookmark => {
                    let caret = self.cursor_set.positions.first().map_or(0, |(_, p)| *p);
                    let (line, added) = self.state.toggle_bookmark_at(caret);
                    let verb = if added { "Added" } else { "Removed" };
                    self.status = format!("{verb} bookmark on line {}", line + 1);
                }
                E::NextBookmark => {
                    let caret = self.cursor_set.positions.first().map_or(0, |(_, p)| *p);
                    if let Some(offset) = self.state.bookmark_step(caret, true) {
                        self.cursor_set.positions = vec![(offset, offset)];
                        self.set_editor_caret(ctx, offset);
                        self.status = format!("Moved to next bookmark at byte {offset}");
                    } else {
                        self.status = "No bookmarks".into();
                    }
                }
                E::PreviousBookmark => {
                    let caret = self.cursor_set.positions.first().map_or(0, |(_, p)| *p);
                    if let Some(offset) = self.state.bookmark_step(caret, false) {
                        self.cursor_set.positions = vec![(offset, offset)];
                        self.set_editor_caret(ctx, offset);
                        self.status = format!("Moved to previous bookmark at byte {offset}");
                    } else {
                        self.status = "No bookmarks".into();
                    }
                }
                E::FullScreen => self.status = "Full screen toggle".into(),
                E::PostIt => self.status = "Post-it toggle".into(),
                E::SelectTab(number) => {
                    self.state.select_document(number.saturating_sub(1));
                    self.status = format!("Tab {number}");
                }
                E::NextTab => {
                    self.state.step_document(true);
                    self.status = "Next tab".into();
                }
                E::PreviousTab => {
                    self.state.step_document(false);
                    self.status = "Previous tab".into();
                }
                E::MoveTabForward => {
                    let moved = self.state.move_active_tab(true);
                    self.status = if moved {
                        "Moved tab forward".into()
                    } else {
                        "Tab is last".into()
                    };
                }
                E::MoveTabBackward => {
                    let moved = self.state.move_active_tab(false);
                    self.status = if moved {
                        "Moved tab backward".into()
                    } else {
                        "Tab is first".into()
                    };
                }
                E::HideLines => self.status = "Hide lines toggle".into(),
                E::SwitchView => {
                    let active = self.switch_view();
                    self.status = format!("Active view {active}");
                }
                E::FoldAll => {
                    let count = self.state.fold_all();
                    self.status = format!("Folded {count} block(s)");
                }
                E::UnfoldAll => {
                    let count = self.state.unfold_all();
                    self.status = format!("Unfolded {count} block(s)");
                }
                E::FoldCurrent => {
                    let caret = self.cursor_set.positions.first().map_or(0, |(_, p)| *p);
                    self.status = match self.state.fold_at(caret) {
                        Some(header) => format!("Folded line {}", header + 1),
                        None => "No foldable block at caret".into(),
                    };
                }
                E::UnfoldCurrent => {
                    let caret = self.cursor_set.positions.first().map_or(0, |(_, p)| *p);
                    self.status = match self.state.unfold_at(caret) {
                        Some(header) => format!("Unfolded line {}", header + 1),
                        None => "No folded block at caret".into(),
                    };
                }
                E::FoldLevel(level) => {
                    let count = self.state.fold_level(level, true);
                    self.status = format!("Folded {count} block(s) at level {level}");
                }
                E::UnfoldLevel(level) => {
                    let count = self.state.fold_level(level, false);
                    self.status = format!("Unfolded {count} block(s) at level {level}");
                }
                E::MacroPlayback => {
                    self.macro_recording
                        .replay(&mut self.state, &mut self.cursor_set);
                    self.status = "Replayed recorded macro".into();
                }
                E::Execute => self.status = "Execute command".into(),
                E::About => self.status = "About Rnotepad ++".into(),
            }
        }
        let panel_fill = ctx.style().visuals.panel_fill;
        let border_stroke = ctx.style().visuals.widgets.noninteractive.bg_stroke;
        egui::TopBottomPanel::top("menu")
            .frame(
                egui::Frame::none()
                    .fill(panel_fill)
                    .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                    .stroke(egui::Stroke::new(1.0, border_stroke.color)),
            )
            .show(ctx, |ui| {
                let report_gui_test = std::env::var_os("RNP_GUI_TEST_LOCATORS").is_some();
                let mut save_center = egui::Pos2::ZERO;
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        egui::RichText::new("rnotepad++")
                            .strong()
                            .size(15.0)
                            .color(ctx.style().visuals.hyperlink_color),
                    );
                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(2.0);
                    if ui
                        .button("New")
                        .on_hover_text("Start a new document (Ctrl/⌘+N)")
                        .clicked()
                    {
                        self.new_document();
                    }
                    let open = ui.button("Open").on_hover_text("Choose a file (Ctrl/⌘+O)");
                    if report_gui_test {
                        if let Some((offset, scale)) = gui_test_coordinates(ctx) {
                            let point = (open.rect.center() + offset) * scale;
                            eprintln!("RNP_GUI_OPEN {:.0} {:.0}", point.x, point.y);
                        }
                    }
                    if open.clicked()
                        || ctx.input(|input| {
                            input.modifiers.command && input.key_pressed(egui::Key::O)
                        })
                    {
                        if report_gui_test && cfg!(target_os = "macos") {
                            eprintln!("RNP_GUI_OPEN_CLICKED");
                        }
                        let dialog = rfd::FileDialog::new()
                            .set_title("Open document")
                            .set_parent(_frame);
                        #[cfg(windows)]
                        let dialog = if let Some(directory) = self
                            .state
                            .active_document()
                            .path
                            .as_deref()
                            .and_then(std::path::Path::parent)
                            .filter(|path| path.is_dir())
                            .map(std::path::Path::to_path_buf)
                            .or_else(|| std::env::current_dir().ok())
                        {
                            dialog.set_directory(directory)
                        } else {
                            dialog
                        };
                        if let Some(path) = dialog.pick_file() {
                            match self.state.open_document(path) {
                                Ok(()) => {
                                    #[cfg(windows)]
                                    if let Some(notifications) = &mut self.native_notifications {
                                        notifications.add_tab(true);
                                    }
                                    self.status = "Opened".into();
                                }
                                Err(e) => self.status = e.to_string(),
                            }
                        }
                    }
                    let save = ui
                        .button("Save")
                        .on_hover_text("Save the active file (Ctrl/⌘+S)");
                    save_center = save.rect.center();
                    if save.clicked() {
                        match self.state.active_document_mut().save() {
                            Ok(()) => {
                                self.status = "Saved".into();
                                if report_gui_test {
                                    eprintln!("RNP_GUI_SAVED");
                                }
                            }
                            Err(e) => self.status = e.to_string(),
                        }
                    }
                    if ui.button("Export").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .set_file_name("document.txt")
                            .save_file()
                        {
                            match fs::write(&path, &self.state.active_document().text) {
                                Ok(()) => self.status = format!("Exported to {}", path.display()),
                                Err(error) => self.status = error.to_string(),
                            }
                        }
                    }
                    ui.menu_button("Copy Path", |ui| {
                        let document = self.state.active_document();
                        let has_path = document.path.is_some();
                        use crate::editor::Document;
                        type CopyPath = fn(&Document) -> Option<String>;
                        let actions: [(&str, CopyPath); 3] = [
                            ("Copy File Name", Document::file_name_for_clipboard),
                            ("Copy Full Path", Document::full_path_for_clipboard),
                            ("Copy Directory", Document::directory_for_clipboard),
                        ];
                        for (label, copy) in actions {
                            if ui.add_enabled(has_path, egui::Button::new(label)).clicked() {
                                if let Some(payload) = copy(document) {
                                    ctx.copy_text(payload);
                                    self.status = format!("{label}: copied to clipboard");
                                    ui.close_menu();
                                }
                            }
                        }
                        if ui.button("Copy All File Names").clicked() {
                            ctx.copy_text(self.state.all_file_names_for_clipboard());
                            self.status = "Copied all file names".into();
                            ui.close_menu();
                        }
                        if ui.button("Copy All File Paths").clicked() {
                            ctx.copy_text(self.state.all_file_paths_for_clipboard());
                            self.status = "Copied all file paths".into();
                            ui.close_menu();
                        }
                    });
                    let print = ui.button("Print");
                    if report_gui_test {
                        if let Some((offset, scale)) = gui_test_coordinates(ctx) {
                            let point = (print.rect.center() + offset) * scale;
                            eprintln!("RNP_GUI_PRINT {:.0} {:.0}", point.x, point.y);
                        }
                    }
                    if print.clicked() {
                        #[cfg(any(target_os = "windows", target_os = "macos"))]
                        {
                            if report_gui_test {
                                eprintln!("RNP_GUI_PRINT_CLICKED");
                            }
                            self.status =
                                match print_text_dialog(&self.state.active_document().text) {
                                    Ok(true) => "Printed document".into(),
                                    Ok(false) => "Print cancelled".into(),
                                    Err(error) => format!("Print error: {error}"),
                                };
                        }
                        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
                        if let Some(path) = rfd::FileDialog::new()
                            .set_file_name("document-print.html")
                            .save_file()
                        {
                            match fs::write(&path, self.state.active_document().print_html()) {
                                Ok(()) => match print_file(&path) {
                                    Ok(()) => {
                                        self.status =
                                            format!("Sent to default printer: {}", path.display())
                                    }
                                    Err(error) => {
                                        self.status =
                                            format!("Print export written; printer error: {error}")
                                    }
                                },
                                Err(error) => self.status = error.to_string(),
                            }
                        }
                    }
                    let undo = ui.button("Undo");
                    if undo.clicked() {
                        self.state.undo();
                    }
                    let redo = ui.button("Redo");
                    if redo.clicked() {
                        self.state.redo();
                    }
                    if report_gui_test {
                        if let Some((offset, scale)) = gui_test_coordinates(ctx) {
                            let undo = (undo.rect.center() + offset) * scale;
                            let redo = (redo.rect.center() + offset) * scale;
                            eprintln!(
                                "RNP_GUI_HISTORY {:.0} {:.0} {:.0} {:.0}",
                                undo.x, undo.y, redo.x, redo.y
                            );
                        }
                    }
                    let edit_menu = ui.menu_button("Edit", |ui| {
                        ui.set_min_width(240.0);
                        if ui.button("Toggle Read-Only").clicked() {
                            let read_only = self.state.toggle_user_read_only();
                            self.status = if read_only {
                                "Current document is read-only".into()
                            } else {
                                "Current document is editable".into()
                            };
                            ui.close_menu();
                        }
                        if ui.button("Set Read-Only for All Documents").clicked() {
                            let count = self.state.set_all_user_read_only(true);
                            self.status = format!("{count} document(s) set read-only");
                            ui.close_menu();
                        }
                        if ui.button("Clear Read-Only for All Documents").clicked() {
                            let count = self.state.set_all_user_read_only(false);
                            self.status = format!("{count} document(s) made editable");
                            ui.close_menu();
                        }
                        if ui.button("Toggle System Read-Only").clicked() {
                            self.status = match self.state.toggle_system_read_only() {
                                Ok(Some(read_only)) => {
                                    if read_only {
                                        "File attribute set to read-only".into()
                                    } else {
                                        "File attribute cleared".into()
                                    }
                                }
                                Ok(None) => "Document has no file to mark read-only".into(),
                                Err(error) => error.to_string(),
                            };
                            ui.close_menu();
                        }
                        if ui.button("RTL").clicked() {
                            self.state.set_rtl(true);
                            self.status = "Right-to-left text direction".into();
                            ui.close_menu();
                        }
                        if ui.button("LTR").clicked() {
                            self.state.set_rtl(false);
                            self.status = "Left-to-right text direction".into();
                            ui.close_menu();
                        }
                        if ui.button("Insert Date/Time (Short)").clicked() {
                            let parts = DateTimeParts::now_local();
                            let (anchor, caret) = self.editor_selection(ctx);
                            let caret = self.state.insert_datetime_now(
                                anchor,
                                caret,
                                Some(false),
                                None,
                                parts,
                            );
                            self.set_editor_caret(ctx, caret);
                            self.status = "Inserted short date/time".into();
                            ui.close_menu();
                        }
                        if ui.button("Insert Date/Time (Long)").clicked() {
                            let parts = DateTimeParts::now_local();
                            let (anchor, caret) = self.editor_selection(ctx);
                            let caret = self.state.insert_datetime_now(
                                anchor,
                                caret,
                                Some(true),
                                None,
                                parts,
                            );
                            self.set_editor_caret(ctx, caret);
                            self.status = "Inserted long date/time".into();
                            ui.close_menu();
                        }
                        if ui.button("Insert Date/Time (Customized)").clicked() {
                            let parts = DateTimeParts::now_local();
                            let (anchor, caret) = self.editor_selection(ctx);
                            let caret = self.state.insert_datetime_now(
                                anchor,
                                caret,
                                None,
                                Some(
                                    &std::env::var("RNP_CUSTOM_DATETIME_FORMAT")
                                        .unwrap_or_else(|_| "yyyy-MM-dd HH:mm:ss".into()),
                                ),
                                parts,
                            );
                            self.set_editor_caret(ctx, caret);
                            self.status = "Inserted customized date/time".into();
                            ui.close_menu();
                        }
                        egui::ScrollArea::vertical()
                            .max_height(420.0)
                            .show(ui, |ui| {
                                let trim_leading_button = ui.button("Trim Leading Space");
                                if report_gui_test {
                                    if let Some((offset, scale)) = gui_test_coordinates(ctx) {
                                        let point =
                                            (trim_leading_button.rect.center() + offset) * scale;
                                        eprintln!(
                                            "RNP_GUI_EDIT_TRIM_LEADING {:.0} {:.0}",
                                            point.x, point.y
                                        );
                                    }
                                }
                                let trim_leading = trim_leading_button.clicked();
                                let trim_trailing_button = ui.button("Trim Trailing Space");
                                if report_gui_test {
                                    if let Some((offset, scale)) = gui_test_coordinates(ctx) {
                                        let point =
                                            (trim_trailing_button.rect.center() + offset) * scale;
                                        eprintln!(
                                            "RNP_GUI_EDIT_TRIM {:.0} {:.0}",
                                            point.x, point.y
                                        );
                                    }
                                }
                                let trim_trailing = trim_trailing_button.clicked();
                                let trim_both = ui.button("Trim Both Edges").clicked();
                                let trim_all = ui.button("Trim All").clicked();
                                let begin_end_select = ui.button("Begin/End Select").clicked();
                                let begin_end_select_column =
                                    ui.button("Begin/End Select in Column Mode").clicked();
                                let stream_comment = ui.button("Stream Comment (/* */)").clicked();
                                let toggle_line_comment =
                                    ui.button("Toggle Line Comment (//)").clicked();
                                let add_line_comment = ui.button("Add Line Comment (//)").clicked();
                                let remove_line_comment =
                                    ui.button("Remove Line Comment (//)").clicked();
                                let stream_uncomment =
                                    ui.button("Remove Stream Comment (/* */)").clicked();
                                let proper_case = ui.button("Proper Case (Force)").clicked();
                                let random_case = ui.button("Random Case").clicked();
                                let proper_case_blend = ui.button("Proper Case (Blend)").clicked();
                                let sentence_case_force =
                                    ui.button("Sentence Case (Force)").clicked();
                                let sentence_case_blend =
                                    ui.button("Sentence Case (Blend)").clicked();
                                let remove_empty = ui.button("Remove Empty Lines").clicked();
                                let remove_blank =
                                    ui.button("Remove Empty Lines (Including Spaces)").clicked();
                                let remove_consecutive =
                                    ui.button("Remove Consecutive Duplicate Lines").clicked();
                                let join = ui.button("Join Lines").clicked();
                                let eol_to_spaces = ui.button("EOL to Spaces").clicked();
                                let tabs_to_spaces =
                                    ui.button("Tabs to Spaces (4 columns)").clicked();
                                let spaces_to_tabs =
                                    ui.button("Spaces to Tabs (4 columns)").clicked();
                                let leading_spaces_to_tabs =
                                    ui.button("Leading Spaces to Tabs (4 columns)").clicked();
                                let reverse = ui.button("Reverse Line Order").clicked();
                                let sort_ignore_case =
                                    ui.button("Sort Ascending (Ignore Case)").clicked();
                                let sort_randomly = ui.button("Sort Lines Randomly").clicked();
                                let insert_column_text =
                                    ui.button("Column Editor (Insert Text)").clicked();
                                let insert_column_numbers =
                                    ui.button("Column Editor (Insert Numbers)").clicked();
                                let sort_locale = ui.button("Sort Locale Ascending").clicked();
                                let sort_locale_descending =
                                    ui.button("Sort Locale Descending").clicked();
                                let sort_integer = ui.button("Sort Integers Ascending").clicked();
                                let sort_integer_descending =
                                    ui.button("Sort Integers Descending").clicked();
                                let sort_decimal_dot =
                                    ui.button("Sort Decimals Ascending (Dot)").clicked();
                                let sort_decimal_comma =
                                    ui.button("Sort Decimals Ascending (Comma)").clicked();
                                let sort_decimal_comma_descending =
                                    ui.button("Sort Decimals Descending (Comma)").clicked();
                                let sort_decimal_dot_descending =
                                    ui.button("Sort Decimals Descending (Dot)").clicked();
                                let sort_descending_ignore_case =
                                    ui.button("Sort Descending (Ignore Case)").clicked();
                                let split = ui.button("Split Lines (80 columns)").clicked();
                                let transpose_line = ui.button("Transpose Line").clicked();
                                let blank_above = ui.button("Insert Blank Line Above").clicked();
                                let blank_below = ui.button("Insert Blank Line Below").clicked();
                                let cut = ui.button("Cut").clicked();
                                let copy = ui.button("Copy").clicked();
                                let copy_binary = ui.button("Copy Binary").clicked();
                                let cut_binary = ui.button("Cut Binary").clicked();
                                let copy_link = ui.button("Copy Link").clicked();
                                let search_internet = ui.button("Search on Internet").clicked();
                                let paste_as_html = ui.button("Paste as HTML").clicked();
                                let paste_as_rtf = ui.button("Paste as RTF").clicked();
                                let autocomplete = ui.button("Word Completion").clicked();
                                let autocomplete_file =
                                    ui.button("Word Completion (Current File)").clicked();
                                let autocomplete_path = ui.button("Path Completion").clicked();
                                let function_call_tip = ui.button("Function Call Tip").clicked();
                                let open_as_file = ui.button("Open Current Word as File").clicked();
                                let open_in_folder =
                                    ui.button("Open Current Word in Folder").clicked();
                                let search_engine = ui.button("Change Search Engine").clicked();
                                let column_mode_tip = ui.button("Column Mode Tip").clicked();
                                if trim_leading
                                    || trim_trailing
                                    || trim_both
                                    || trim_all
                                    || begin_end_select
                                    || begin_end_select_column
                                    || stream_comment
                                    || toggle_line_comment
                                    || add_line_comment
                                    || remove_line_comment
                                    || stream_uncomment
                                    || proper_case
                                    || proper_case_blend
                                    || random_case
                                    || sentence_case_force
                                    || sentence_case_blend
                                    || remove_empty
                                    || remove_blank
                                    || remove_consecutive
                                    || join
                                    || eol_to_spaces
                                    || tabs_to_spaces
                                    || spaces_to_tabs
                                    || leading_spaces_to_tabs
                                    || reverse
                                    || sort_ignore_case
                                    || sort_integer
                                    || sort_integer_descending
                                    || sort_decimal_dot
                                    || sort_decimal_comma
                                    || sort_decimal_comma_descending
                                    || sort_decimal_dot_descending
                                    || sort_descending_ignore_case
                                    || sort_locale
                                    || sort_locale_descending
                                    || sort_randomly
                                    || insert_column_text
                                    || insert_column_numbers
                                    || split
                                    || transpose_line
                                    || blank_above
                                    || blank_below
                                    || cut
                                    || copy
                                    || copy_binary
                                    || cut_binary
                                    || copy_link
                                    || search_internet
                                    || paste_as_html
                                    || paste_as_rtf
                                    || autocomplete
                                    || autocomplete_file
                                    || autocomplete_path
                                    || function_call_tip
                                    || open_as_file
                                    || open_in_folder
                                    || search_engine
                                    || column_mode_tip
                                {
                                    ui.close_menu();
                                    let id = egui::Id::new(("document-editor", self.state.active));
                                    let (anchor, caret) = egui::TextEdit::load_state(ctx, id)
                                        .and_then(|state| state.cursor.char_range())
                                        .filter(|_| {
                                            self.state.active_document().folded_headers.is_empty()
                                        })
                                        .map_or_else(
                                            || (0, 0),
                                            |range| {
                                                let text = &self.state.active_document().text;
                                                let byte = |index| {
                                                    text.char_indices()
                                                        .nth(index)
                                                        .map_or(text.len(), |(offset, _)| offset)
                                                };
                                                (
                                                    byte(range.secondary.index),
                                                    byte(range.primary.index),
                                                )
                                            },
                                        );
                                    let numeric_result = if sort_decimal_comma
                                        || sort_decimal_comma_descending
                                    {
                                        Some(
                                            self.state
                                                .sort_decimal_comma_lines(
                                                    anchor,
                                                    caret,
                                                    sort_decimal_comma_descending,
                                                )
                                                .map(|(count, (anchor, caret))| {
                                                    let text = &self.state.active_document().text;
                                                    let cursor = |offset| {
                                                        egui::text::CCursor::new(
                                                            text[..offset].chars().count(),
                                                        )
                                                    };
                                                    let mut state =
                                                        egui::TextEdit::load_state(ctx, id)
                                                            .unwrap_or_default();
                                                    state.cursor.set_char_range(Some(
                                                        egui::text::CCursorRange::two(
                                                            cursor(anchor),
                                                            cursor(caret),
                                                        ),
                                                    ));
                                                    state.store(ctx, id);
                                                    count
                                                }),
                                        )
                                    } else if sort_decimal_dot || sort_decimal_dot_descending {
                                        Some(self.state.sort_decimal_dot_lines(
                                            anchor,
                                            caret,
                                            sort_decimal_dot_descending,
                                        ))
                                    } else {
                                        (sort_integer || sort_integer_descending).then(|| {
                                            self.state.sort_integer_lines(
                                                anchor,
                                                caret,
                                                sort_integer_descending,
                                            )
                                        })
                                    };
                                    let count = if numeric_result.is_some() {
                                        0
                                    } else if open_as_file {
                                        if let Some(path) = self.state.open_as_file_target(caret) {
                                            self.status = format!("Opened {}", path.display());
                                            let _ = open_url(&path.to_string_lossy());
                                            1
                                        } else {
                                            0
                                        }
                                    } else if open_in_folder {
                                        if let Some(path) = self.state.open_in_folder_target(caret)
                                        {
                                            self.status =
                                                format!("Opened folder for {}", path.display());
                                            let folder = path.parent().unwrap_or(&path);
                                            let _ = open_url(&folder.to_string_lossy());
                                            1
                                        } else {
                                            0
                                        }
                                    } else if search_engine {
                                        let engine = self.state.cycle_search_engine().to_string();
                                        self.status = format!("Search engine: {engine}");
                                        1
                                    } else if column_mode_tip {
                                        self.status = EditorState::column_mode_tip().to_string();
                                        1
                                    } else if autocomplete {
                                        match self.state.api_completion_list(caret) {
                                            Some(list) => {
                                                let summary = list.items.len();
                                                ctx.memory_mut(|memory| {
                                                    memory.data.insert_temp(
                                                        egui::Id::new("rnp-completion"),
                                                        list,
                                                    )
                                                });
                                                self.status =
                                                    format!("{summary} completion candidate(s)");
                                                1
                                            }
                                            None => 0,
                                        }
                                    } else if autocomplete_file {
                                        match self.state.current_file_completion_list(caret) {
                                            Some(list) => {
                                                let summary = list.items.len();
                                                ctx.memory_mut(|memory| {
                                                    memory.data.insert_temp(
                                                        egui::Id::new("rnp-completion"),
                                                        list,
                                                    )
                                                });
                                                self.status =
                                                    format!("{summary} current-file candidate(s)");
                                                1
                                            }
                                            None => 0,
                                        }
                                    } else if autocomplete_path {
                                        match self.state.path_completion_list(caret) {
                                            Some(list) => {
                                                let summary = list.items.len();
                                                ctx.memory_mut(|memory| {
                                                    memory.data.insert_temp(
                                                        egui::Id::new("rnp-completion"),
                                                        list,
                                                    )
                                                });
                                                self.status =
                                                    format!("{summary} path candidate(s)");
                                                1
                                            }
                                            None => 0,
                                        }
                                    } else if function_call_tip {
                                        if let Some(tip) = self.state.start_call_tip(caret) {
                                            self.status = format!("Call tip: {tip}");
                                            1
                                        } else {
                                            0
                                        }
                                    } else if paste_as_html || paste_as_rtf {
                                        let format = if paste_as_html { "html" } else { "rtf" };
                                        // Clipboard HTML/RTF payloads are supplied by the
                                        // platform clipboard; the plain-text fallback
                                        // matches Notepad++ only when the format is present.
                                        let payload = ctx.memory(|memory| {
                                            memory.data.get_temp::<String>(egui::Id::new((
                                                "rnp-formatted",
                                                format,
                                            )))
                                        });
                                        payload
                                            .and_then(|payload| {
                                                self.state.paste_formatted(
                                                    anchor, caret, format, &payload,
                                                )
                                            })
                                            .map_or(0, |_| 1)
                                    } else if copy_link {
                                        self.state.copy_link(caret).map_or(0, |(url, _)| {
                                            ctx.copy_text(url);
                                            1
                                        })
                                    } else if search_internet {
                                        let word = {
                                            let text = &self.state.active_document().text;
                                            let start = anchor.min(caret).min(text.len());
                                            let end = anchor.max(caret).min(text.len());
                                            text[start..end].to_owned()
                                        };
                                        let url = EditorState::search_url(
                                            &self.state.search_engine,
                                            Some(&self.state.search_engine_custom),
                                            &word,
                                        );
                                        let _ = open_url(&url);
                                        1
                                    } else if cut || copy || cut_binary || copy_binary {
                                        let clipboard = if cut || cut_binary {
                                            self.state.cut_selection(anchor, caret)
                                        } else {
                                            self.state
                                                .copy_selection(anchor, caret)
                                                .map(str::to_owned)
                                        };
                                        if let Some(clipboard) = clipboard {
                                            ctx.copy_text(clipboard);
                                            1
                                        } else {
                                            0
                                        }
                                    } else if blank_above || blank_below {
                                        let offset = if blank_below {
                                            self.state.insert_blank_line_below(caret)
                                        } else {
                                            self.state.insert_blank_line_above(caret)
                                        };
                                        if let Some(offset) = offset {
                                            let index = self.state.active_document().text[..offset]
                                                .chars()
                                                .count();
                                            let mut state = egui::TextEdit::load_state(ctx, id)
                                                .unwrap_or_default();
                                            state.cursor.set_char_range(Some(
                                                egui::text::CCursorRange::one(
                                                    egui::text::CCursor::new(index),
                                                ),
                                            ));
                                            state.store(ctx, id);
                                            1
                                        } else {
                                            0
                                        }
                                    } else if transpose_line {
                                        usize::from(self.state.transpose_line(caret))
                                    } else if sort_ignore_case || sort_descending_ignore_case {
                                        self.state.sort_lines_ignoring_case(
                                            &CursorSet {
                                                positions: vec![(anchor, caret)],
                                            },
                                            sort_descending_ignore_case,
                                        )
                                    } else if sort_locale || sort_locale_descending {
                                        self.state.sort_lines_locale(
                                            &CursorSet {
                                                positions: vec![(anchor, caret)],
                                            },
                                            sort_locale_descending,
                                        )
                                    } else if sort_randomly {
                                        self.state.sort_lines_randomly(
                                            &CursorSet {
                                                positions: vec![(anchor, caret)],
                                            },
                                            0x5eed_1234,
                                            false,
                                        )
                                    } else if insert_column_text {
                                        self.state.insert_column_text(caret, "|")
                                    } else if insert_column_numbers {
                                        self.state
                                            .insert_column_numbers(caret, 1, 1, 1, 10, false, 0)
                                    } else if begin_end_select
                                        || remove_line_comment
                                        || add_line_comment
                                        || toggle_line_comment
                                        || stream_comment
                                        || stream_uncomment
                                        || proper_case
                                        || proper_case_blend
                                        || sentence_case_force
                                        || sentence_case_blend
                                        || trim_all
                                        || eol_to_spaces
                                        || tabs_to_spaces
                                        || spaces_to_tabs
                                        || leading_spaces_to_tabs
                                    {
                                        let selection = if begin_end_select_column {
                                            self.state.begin_or_end_select_column(caret).map(
                                                |ranges| {
                                                    let first = ranges
                                                        .first()
                                                        .map_or(caret, |range| range.0);
                                                    let last = ranges
                                                        .last()
                                                        .map_or(caret, |range| range.1);
                                                    (first, last)
                                                },
                                            )
                                        } else if begin_end_select {
                                            self.state.begin_or_end_select(caret)
                                        } else if remove_line_comment {
                                            self.state.remove_c_line_comments(anchor, caret)
                                        } else if add_line_comment {
                                            self.state.add_c_line_comments(anchor, caret)
                                        } else if toggle_line_comment {
                                            self.state.toggle_c_line_comments(anchor, caret)
                                        } else if stream_uncomment {
                                            self.state.remove_c_stream_comment(anchor, caret)
                                        } else if stream_comment {
                                            self.state.insert_c_stream_comment(anchor, caret)
                                        } else if random_case {
                                            self.state
                                                .random_case_selection(anchor, caret, 0x5eed_1234)
                                                .then_some((anchor, caret))
                                        } else if sentence_case_blend {
                                            self.state.sentence_case_blend(anchor, caret)
                                        } else if sentence_case_force {
                                            self.state.sentence_case_force(anchor, caret)
                                        } else if proper_case_blend {
                                            self.state.proper_case_blend(anchor, caret)
                                        } else if proper_case {
                                            self.state.proper_case_force(anchor, caret)
                                        } else if trim_all {
                                            self.state.trim_all(anchor, caret)
                                        } else if leading_spaces_to_tabs {
                                            self.state.leading_spaces_to_tabs(anchor, caret, 4)
                                        } else if spaces_to_tabs {
                                            self.state.spaces_to_tabs(anchor, caret, 4)
                                        } else if tabs_to_spaces {
                                            self.state.tabs_to_spaces(anchor, caret, 4)
                                        } else {
                                            self.state.replace_eol_with_spaces(anchor, caret)
                                        };
                                        if let Some((anchor, caret)) = selection {
                                            let text = &self.state.active_document().text;
                                            let cursor = |offset| {
                                                egui::text::CCursor::new(
                                                    text[..offset].chars().count(),
                                                )
                                            };
                                            let mut state = egui::TextEdit::load_state(ctx, id)
                                                .unwrap_or_default();
                                            state.cursor.set_char_range(Some(
                                                egui::text::CCursorRange::two(
                                                    cursor(anchor),
                                                    cursor(caret),
                                                ),
                                            ));
                                            state.store(ctx, id);
                                        }
                                        usize::from(selection.is_some())
                                    } else if reverse {
                                        self.state.reverse_line_order(anchor, caret)
                                    } else if split {
                                        self.state.split_lines_at_column(anchor, caret, 80)
                                    } else if join {
                                        self.state.join_selected_lines(anchor, caret)
                                    } else if remove_consecutive {
                                        self.state.remove_consecutive_duplicate_lines(anchor, caret)
                                    } else if remove_blank {
                                        self.state.remove_whitespace_only_lines_in_selection(
                                            anchor, caret,
                                        )
                                    } else if remove_empty {
                                        self.state.remove_empty_lines_in_selection(anchor, caret)
                                    } else if trim_both {
                                        self.state.trim_both_whitespace_in_selection(anchor, caret)
                                    } else if trim_trailing {
                                        self.state
                                            .trim_trailing_whitespace_in_selection(anchor, caret)
                                    } else {
                                        self.state
                                            .trim_leading_whitespace_in_selection(anchor, caret)
                                    };
                                    self.status = if let Some(result) = numeric_result {
                                        match result {
                                            Ok(count) => {
                                                format!("Reordered {count} numeric line(s)")
                                            }
                                            Err(error) => error.into(),
                                        }
                                    } else if open_as_file
                                        || open_in_folder
                                        || search_engine
                                        || column_mode_tip
                                    {
                                        self.status.clone()
                                    } else if autocomplete
                                        || autocomplete_file
                                        || autocomplete_path
                                        || function_call_tip
                                    {
                                        if count == 0 {
                                            "No completion candidates".into()
                                        } else if function_call_tip {
                                            self.status.clone()
                                        } else {
                                            "Completed the current word".into()
                                        }
                                    } else if paste_as_html || paste_as_rtf {
                                        if count == 0 {
                                            "No HTML/RTF clipboard content".into()
                                        } else {
                                            "Pasted formatted text".into()
                                        }
                                    } else if copy_link {
                                        if count == 0 {
                                            "No URL under caret".into()
                                        } else {
                                            "Copied link".into()
                                        }
                                    } else if search_internet {
                                        "Opened search on Internet".into()
                                    } else if cut || copy || cut_binary || copy_binary {
                                        match (count, cut || cut_binary) {
                                            (0, _) => "No selection",
                                            (_, true) => "Cut selection",
                                            (_, false) => "Copied selection",
                                        }
                                        .into()
                                    } else if blank_above || blank_below {
                                        format!("Inserted {count} blank line(s)")
                                    } else if transpose_line {
                                        format!("Transposed {count} line pair(s)")
                                    } else if sort_ignore_case || sort_descending_ignore_case {
                                        format!("Sorted {count} line(s) ignoring case")
                                    } else if sort_locale || sort_locale_descending {
                                        format!("Sorted {count} line(s) by locale")
                                    } else if sort_randomly {
                                        format!("Randomly reordered {count} line(s)")
                                    } else if insert_column_text {
                                        format!("Inserted column text on {count} line(s)")
                                    } else if insert_column_numbers {
                                        format!("Inserted column numbers on {count} line(s)")
                                    } else if spaces_to_tabs || leading_spaces_to_tabs {
                                        "Converted spaces to tabs".into()
                                    } else if tabs_to_spaces {
                                        "Converted tabs to spaces".into()
                                    } else if begin_end_select || begin_end_select_column {
                                        if count == 0 {
                                            "Selection start marked"
                                        } else {
                                            "Selection completed"
                                        }
                                        .into()
                                    } else if remove_line_comment {
                                        "Removed C-style line comments".into()
                                    } else if add_line_comment {
                                        "Added C-style line comments".into()
                                    } else if toggle_line_comment {
                                        "Toggled C-style line comments".into()
                                    } else if stream_uncomment {
                                        "Removed C-style stream comment delimiters".into()
                                    } else if stream_comment {
                                        "Inserted a C-style stream comment".into()
                                    } else if sentence_case_force || sentence_case_blend {
                                        "Converted selection to sentence case".into()
                                    } else if proper_case || proper_case_blend {
                                        "Converted selection to proper case".into()
                                    } else if random_case {
                                        "Converted selection to random case".into()
                                    } else if trim_all {
                                        "Trimmed line edges and joined lines".into()
                                    } else if eol_to_spaces {
                                        "Converted line endings to spaces".into()
                                    } else if reverse {
                                        format!("Reversed {count} line-order item(s)")
                                    } else if split {
                                        format!("Inserted {count} line break(s)")
                                    } else if join {
                                        format!("Joined {count} line break(s)")
                                    } else if remove_consecutive {
                                        format!("Removed {count} consecutive duplicate line(s)")
                                    } else if remove_empty || remove_blank {
                                        format!("Removed {count} empty line(s)")
                                    } else {
                                        format!("Trimmed whitespace on {count} line(s)")
                                    };
                                }
                            });
                    });
                    if report_gui_test {
                        if let Some((offset, scale)) = gui_test_coordinates(ctx) {
                            let point = (edit_menu.response.rect.center() + offset) * scale;
                            eprintln!("RNP_GUI_EDIT_MENU {:.0} {:.0}", point.x, point.y);
                        }
                    }
                    if ui.button("Settings").clicked() {
                        self.show_settings = !self.show_settings;
                    }
                    let plugins_button = ui.button("Plugins");
                    if report_gui_test {
                        if let Some((offset, scale)) = gui_test_coordinates(ctx) {
                            let point = (plugins_button.rect.center() + offset) * scale;
                            eprintln!("RNP_GUI_PLUGINS {:.0} {:.0}", point.x, point.y);
                        }
                    }
                    if plugins_button.clicked() {
                        self.show_plugins = !self.show_plugins;
                    }
                    if report_gui_test {
                        if let Some((offset, scale)) = gui_test_coordinates(ctx) {
                            let split_label = if self.split_view {
                                "Close Split"
                            } else {
                                "Split View"
                            };
                            let split_resp = ui.button(split_label);
                            let point = (split_resp.rect.center() + offset) * scale;
                            eprintln!("RNP_GUI_SPLIT {:.0} {:.0}", point.x, point.y);
                            let move_resp = ui.button("Move to Other View");
                            let move_point = (move_resp.rect.center() + offset) * scale;
                            eprintln!("RNP_GUI_SPLIT_MOVE {:.0} {:.0}", move_point.x, move_point.y);
                            let switch_resp = ui.button("Switch View");
                            let switch_point = (switch_resp.rect.center() + offset) * scale;
                            eprintln!("RNP_GUI_SWITCH {:.0} {:.0}", switch_point.x, switch_point.y);
                            if move_resp.clicked() {
                                self.move_active_document_to_other_view();
                                self.status = "Moved document to other view".into();
                            }
                            if switch_resp.clicked() {
                                let active = self.switch_view();
                                self.status = format!("Active view {active}");
                            }
                            if split_resp.clicked() {
                                let split = self.toggle_split_view();
                                self.status = if split {
                                    "Split view opened".into()
                                } else {
                                    "Split view closed".into()
                                };
                            }
                        }
                    }
                    #[cfg(windows)]
                    if !self.native_plugin_commands.is_empty() {
                        ui.menu_button("Native Plugins", |ui| {
                            for command in &self.native_plugin_commands {
                                if ui
                                    .button(format!("{}: {}", command.plugin, command.label))
                                    .clicked()
                                {
                                    pending_native_plugin =
                                        Some((command.path.clone(), command.label.clone()));
                                    ui.close_menu();
                                }
                            }
                        });
                    }
                    ui.menu_button("Help", |ui| {
                        ui.heading("Getting started");
                        ui.label("Open a file or create a new tab, then type in the editor.");
                        ui.label("Use Save to write the active tab to disk.");
                        ui.separator();
                        egui::Grid::new("quick-start-shortcuts").show(ui, |ui| {
                            for (action, shortcut) in [
                                ("New document", "Ctrl/⌘+N"),
                                ("Open a file", "Ctrl/⌘+O"),
                                ("Save", "Ctrl/⌘+S"),
                                ("Find", "Ctrl/⌘+F"),
                                ("Undo", "Ctrl/⌘+Z"),
                            ] {
                                ui.label(action);
                                ui.monospace(shortcut);
                                ui.end_row();
                            }
                        });
                    });
                    let cursors_menu = ui.menu_button("Cursors", |ui| {
                        if ui
                            .add_enabled(
                                self.cursor_set.ranges().len() > 1,
                                egui::Button::new("Undo Additional Selection"),
                            )
                            .clicked()
                        {
                            self.cursor_set.undo_additional_selection();
                            self.status =
                                format!("{} selection(s) remain", self.cursor_set.ranges().len());
                            ui.close_menu();
                        }
                        if ui
                            .add_enabled(
                                self.cursor_set.ranges().len() > 1,
                                egui::Button::new("Skip Additional Selection"),
                            )
                            .clicked()
                        {
                            self.cursor_set.skip_additional_selection();
                            self.status =
                                format!("{} selection(s) remain", self.cursor_set.ranges().len());
                            ui.close_menu();
                        }
                        for (label, match_case, whole_word) in [
                            ("Select All Occurrences", false, false),
                            ("Select All Whole Words", false, true),
                            ("Select All Whole Words (Match Case)", true, true),
                        ] {
                            let button = ui.button(label);
                            if report_gui_test && label == "Select All Occurrences" {
                                if let Some((offset, scale)) = gui_test_coordinates(ctx) {
                                    let point = (button.rect.center() + offset) * scale;
                                    eprintln!(
                                        "RNP_GUI_CURSORS_ALL {:.0} {:.0}",
                                        point.x, point.y
                                    );
                                }
                            }
                            if button.clicked() {
                                let count = self.state.select_all_matching_occurrences(
                                    &mut self.cursor_set,
                                    match_case,
                                    whole_word,
                                );
                                self.status = format!("Selected {count} occurrence(s)");
                                ui.close_menu();
                            }
                        }
                        for (label, match_case, whole_word) in [
                            ("Select Next Occurrence", false, false),
                            ("Select Next Occurrence (Match Case)", true, false),
                            ("Select Next Whole Word", false, true),
                            ("Select Next Whole Word (Match Case)", true, true),
                        ] {
                            if ui.button(label).clicked() {
                                let added = self.state.select_next_matching_occurrence(
                                    &mut self.cursor_set,
                                    match_case,
                                    whole_word,
                                );
                                self.status = format!(
                                    "{} selection(s) remain",
                                    self.cursor_set.ranges().len()
                                );
                                if added {
                                    ui.close_menu();
                                }
                            }
                        }
                        ui.add(egui::TextEdit::singleline(&mut self.cursor_lines).hint_text("1,3"));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.cursor_insert).hint_text("text"),
                        );
                        if ui.button("Replace selections").clicked() {
                            let mut ranges = Vec::new();
                            for pair in self.cursor_ranges.split(',') {
                                let mut it = pair
                                    .split(':')
                                    .filter_map(|v| v.trim().parse::<usize>().ok());
                                if let (Some(a), Some(b)) = (it.next(), it.next()) {
                                    let text = &self.state.active_document().text;
                                    let start = text
                                        .lines()
                                        .take(a.saturating_sub(1))
                                        .map(|x| x.len() + 1)
                                        .sum();
                                    let end = text
                                        .lines()
                                        .take(b)
                                        .map(|x| x.len() + 1)
                                        .sum::<usize>()
                                        .min(text.len());
                                    ranges.push((start, end));
                                }
                            }
                            self.state
                                .replace_selections(&mut ranges, &self.cursor_insert);
                        }
                        if ui.button("Insert").clicked() {
                            let mut positions = Vec::new();
                            for line in self
                                .cursor_lines
                                .split(',')
                                .filter_map(|v| v.trim().parse::<usize>().ok())
                            {
                                let pos = self
                                    .state
                                    .active_document()
                                    .text
                                    .lines()
                                    .take(line.saturating_sub(1))
                                    .map(|x| x.len() + 1)
                                    .sum();
                                positions.push(pos);
                            }
                            self.state
                                .insert_at_cursors(&mut positions, &self.cursor_insert);
                        }
                    });
                    if report_gui_test {
                        if let Some((offset, scale)) = gui_test_coordinates(ctx) {
                            let point = (cursors_menu.response.rect.center() + offset) * scale;
                            eprintln!("RNP_GUI_CURSORS_MENU {:.0} {:.0}", point.x, point.y);
                        }
                    }
                });
                ui.add_space(6.0);
                egui::Frame::none()
                    .fill(ctx.style().visuals.faint_bg_color)
                    .rounding(egui::Rounding::same(8.0))
                    .inner_margin(egui::Margin::symmetric(10.0, 6.0))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(egui::RichText::new("Find").strong());
                            let find = ui.add(
                                egui::TextEdit::singleline(&mut self.search)
                                    .id(egui::Id::new("find"))
                                    .hint_text("Search text")
                                    .desired_width(150.0),
                            );
                            ui.label("Replace");
                            let replace = ui.add(
                                egui::TextEdit::singleline(&mut self.replacement)
                                    .hint_text("Replacement")
                                    .desired_width(150.0),
                            );
                            ui.checkbox(&mut self.case_sensitive, "Case");
                            ui.checkbox(&mut self.whole_word, "Whole word");
                            let replace_all = ui.button("Replace all");
                            if report_gui_test {
                                if cfg!(target_os = "windows") {
                                    let log_control = |name: &str, control: &egui::Response| {
                                        if control.hovered() {
                                            eprintln!("RNP_GUI_HOVER {name}");
                                        }
                                    };
                                    log_control("find", &find);
                                    log_control("replace", &replace);
                                    log_control("replace-all", &replace_all);
                                    if find.changed() {
                                        eprintln!("RNP_GUI_FIND_INPUT {:?}", self.search);
                                    }
                                    if replace.changed() {
                                        eprintln!("RNP_GUI_REPLACE_INPUT {:?}", self.replacement);
                                    }
                                }
                                if let Some((offset, scale)) = gui_test_coordinates(ctx) {
                                    let coordinate = |point: egui::Pos2| {
                                        let point = (point + offset) * scale;
                                        format!("{:.0} {:.0}", point.x, point.y)
                                    };
                                    eprintln!(
                                        "RNP_GUI_LOCATORS {} {} {} {}",
                                        coordinate(find.rect.center()),
                                        coordinate(replace.rect.center()),
                                        coordinate(replace_all.rect.center()),
                                        coordinate(save_center)
                                    );
                                }
                            }
                            if replace_all.clicked() {
                                if report_gui_test {
                                    eprintln!("RNP_GUI_REPLACE_ALL_CLICKED");
                                }
                                let count = self.state.replace_all_matching(
                                    &self.search,
                                    &self.replacement,
                                    self.case_sensitive,
                                    self.whole_word,
                                );
                                self.status = format!("Replaced {count} match(es)");
                                if report_gui_test {
                                    eprintln!("RNP_GUI_REPLACED {count}");
                                }
                            }
                            if ui.button("Replace next").clicked() {
                                let replaced = self.state.replace_next(
                                    &mut self.cursor_set,
                                    &self.search,
                                    &self.replacement,
                                    self.case_sensitive,
                                    self.whole_word,
                                );
                                if replaced {
                                    let (anchor, caret) =
                                        self.cursor_set.positions.first().copied().unwrap_or((0, 0));
                                    self.set_editor_selection(ctx, anchor, caret);
                                }
                                self.status = if replaced {
                                    "Replaced next match"
                                } else {
                                    "No match"
                                }
                                .into();
                            }
                            if ui.button("Find next").clicked() {
                                let matches = self.state.find_all(
                                    &self.search,
                                    self.case_sensitive,
                                    self.whole_word,
                                );
                                let from = self
                                    .cursor_set
                                    .positions
                                    .first()
                                    .map_or(0, |(_, position)| *position);
                                if let Some(start) = matches
                                    .iter()
                                    .copied()
                                    .find(|position| *position >= from)
                                    .or_else(|| matches.first().copied())
                                {
                                    let end = self.state.active_document().text[start..]
                                        .char_indices()
                                        .nth(self.search.chars().count())
                                        .map_or(
                                            self.state.active_document().text.len(),
                                            |(offset, _)| start + offset,
                                        );
                                    self.cursor_set.positions = vec![(start, end)];
                                    self.set_editor_selection(ctx, start, end);
                                    self.status = "Match selected".into();
                                } else {
                                    self.status = "No match".into();
                                }
                            }
                            let find_next_shortcut = find.lost_focus()
                                && ctx.input(|i| i.key_pressed(egui::Key::Enter));
                            if find_next_shortcut {
                                let matches = self.state.find_all(
                                    &self.search,
                                    self.case_sensitive,
                                    self.whole_word,
                                );
                                let from = self
                                    .cursor_set
                                    .positions
                                    .first()
                                    .map_or(0, |(_, position)| *position);
                                if let Some(start) = matches
                                    .iter()
                                    .copied()
                                    .find(|position| *position >= from)
                                    .or_else(|| matches.first().copied())
                                {
                                    let end = self.state.active_document().text[start..]
                                        .char_indices()
                                        .nth(self.search.chars().count())
                                        .map_or(
                                            self.state.active_document().text.len(),
                                            |(offset, _)| start + offset,
                                        );
                                    self.cursor_set.positions = vec![(start, end)];
                                    self.set_editor_selection(ctx, start, end);
                                    self.status = "Match selected".into();
                                } else {
                                    self.status = "No match".into();
                                }
                            }
                            let replace_next_shortcut = replace.lost_focus()
                                && ctx.input(|i| i.key_pressed(egui::Key::Enter));
                            if replace_next_shortcut {
                                let replaced = self.state.replace_next(
                                    &mut self.cursor_set,
                                    &self.search,
                                    &self.replacement,
                                    self.case_sensitive,
                                    self.whole_word,
                                );
                                if replaced {
                                    let (anchor, caret) =
                                        self.cursor_set.positions.first().copied().unwrap_or((0, 0));
                                    self.set_editor_selection(ctx, anchor, caret);
                                }
                                self.status = if replaced {
                                    "Replaced next match"
                                } else {
                                    "No match"
                                }
                                .into();
                            }
                            if ui.button("Select all matches").clicked() {
                                let matches = self.state.find_all(
                                    &self.search,
                                    self.case_sensitive,
                                    self.whole_word,
                                );
                                let match_len = self.search.len();
                                self.cursor_set.positions = matches
                                    .into_iter()
                                    .map(|start| (start, start + match_len))
                                    .collect();
                                self.status = format!(
                                    "Selected {} match(es)",
                                    self.cursor_set.positions.len()
                                );
                            }
                        });
                    });
            });
        #[cfg(windows)]
        if let Some((path, label)) = pending_native_plugin.take() {
            self.execute_native_plugin_command(ctx, &path, &label);
        }
        if std::env::var_os("RNP_GUI_TEST_LOCATORS").is_some()
            && self.last_reported_status != self.status
        {
            self.last_reported_status = self.status.clone();
            eprintln!("RNP_GUI_STATUS {}", self.status);
        }
        egui::TopBottomPanel::bottom("status")
            .frame(
                egui::Frame::none()
                    .fill(panel_fill)
                    .inner_margin(egui::Margin::symmetric(12.0, 6.0))
                    .stroke(egui::Stroke::new(1.0, border_stroke.color)),
            )
            .show(ctx, |ui| {
                let doc = self.state.active_document();
                let language = Language::from_path(doc.path.as_deref()).name();
                let cursor_count = self.cursor_set.ranges().len();
                let muted = ctx.style().visuals.weak_text_color();
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&self.status).color(muted));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(egui::RichText::new(doc.encoding.clone()).color(muted));
                        ui.separator();
                        ui.label(
                            egui::RichText::new(format!("{} lines", doc.text.lines().count()))
                                .color(muted),
                        );
                        ui.separator();
                        ui.label(
                            egui::RichText::new(format!("{} bytes", doc.text.len())).color(muted),
                        );
                        ui.separator();
                        ui.label(
                            egui::RichText::new(format!("{cursor_count} cursors")).color(muted),
                        );
                        ui.separator();
                        ui.label(egui::RichText::new(language).color(muted));
                    });
                });
            });
        if self.show_plugins {
            egui::Window::new("Plugin manager").show(ctx, |ui| {
                if ui.button("Install manifest").clicked() {
                    if let Some(source) = rfd::FileDialog::new()
                        .add_filter("Plugin manifest", &["json"])
                        .pick_file()
                    {
                        if let Some(dir) = plugin_directory() {
                            let _ = std::fs::create_dir_all(&dir);
                            if let Some(name) = source.file_name() {
                                match std::fs::copy(&source, dir.join(name)) {
                                    Ok(_) => self.status = "Plugin installed".into(),
                                    Err(e) => self.status = e.to_string(),
                                }
                            }
                        }
                    }
                }
                if ui.button("Scan ~/.rnotepad-plus-plus/plugins").clicked() {
                    if let Some(dir) = plugin_directory() {
                        let count = self.plugins.reload_manifests(dir).unwrap_or(0);
                        self.status = format!("Loaded {count} plugin manifest(s)");
                    }
                }
                #[cfg(windows)]
                {
                    let report_gui_test = std::env::var_os("RNP_GUI_TEST_LOCATORS").is_some();
                    let scan_button = ui.button("Scan native plugin DLL commands");
                    if report_gui_test {
                        if let Some((offset, scale)) = gui_test_coordinates(ctx) {
                            let point = (scan_button.rect.center() + offset) * scale;
                            eprintln!("RNP_GUI_SCAN_NATIVE {:.0} {:.0}", point.x, point.y);
                        }
                    }
                    if scan_button.clicked() {
                        self.scan_native_plugin_commands();
                        self.status = self.native_plugin_status.clone();
                    }
                    if !self.native_plugin_status.is_empty() {
                        ui.label(&self.native_plugin_status);
                    }
                    let commands: Vec<_> = self.native_plugin_commands.clone();
                    for (index, command) in commands.iter().enumerate() {
                        let response =
                            ui.button(format!("Native: {}: {}", command.plugin, command.label));
                        if report_gui_test {
                            if let Some((offset, scale)) = gui_test_coordinates(ctx) {
                                let point = (response.rect.center() + offset) * scale;
                                eprintln!(
                                    "RNP_GUI_NATIVE_CMD {index} {:.0} {:.0}",
                                    point.x, point.y
                                );
                            }
                        }
                        if response.clicked() {
                            self.execute_native_plugin_command(ctx, &command.path, &command.label);
                        }
                    }
                }
                for manifest in self.plugins.manifests() {
                    ui.horizontal(|ui| {
                        ui.label(format!(
                            "{} v{} — {}",
                            manifest.name, manifest.version, manifest.description
                        ));
                        if let Some(tool) = manifest.tools.first() {
                            if ui.button(format!("Run {tool}")).clicked() {
                                match self.plugins.execute_manifest(
                                    &manifest.name,
                                    tool,
                                    &serde_json::json!({}),
                                ) {
                                    Ok(_) => {
                                        self.status = format!("Plugin {} executed", manifest.name)
                                    }
                                    Err(e) => self.status = e,
                                }
                            }
                        }
                    });
                }
            });
        }
        if self.show_settings {
            egui::Window::new("Settings").show(ctx, |ui| {
                ui.add(egui::Slider::new(&mut self.config.font_size, 8.0..=32.0).text("Font size"));
                ui.checkbox(&mut self.config.word_wrap, "Word wrap");
                egui::ComboBox::from_label("Keymap")
                    .selected_text(&self.config.keymap)
                    .show_ui(ui, |ui| {
                        for mode in ["default", "vim", "emacs"] {
                            ui.selectable_value(&mut self.config.keymap, mode.into(), mode);
                        }
                    });
                if self.config.keymap == "vim" {
                    ui.label(if self.vim_insert {
                        "Vim insert mode (Esc = normal)"
                    } else {
                        "Vim normal mode (i = insert)"
                    });
                }
                let enc = self.state.active_document().encoding.clone();
                egui::ComboBox::from_label("Encoding")
                    .selected_text(&enc)
                    .show_ui(ui, |ui| {
                        for value in ["UTF-8", "Windows-1252"] {
                            if ui.selectable_label(enc == value, value).clicked() {
                                self.state.set_encoding(value);
                            }
                        }
                    });
                egui::ComboBox::from_label("Theme")
                    .selected_text(&self.config.theme)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.config.theme, "system".into(), "System");
                        ui.selectable_value(&mut self.config.theme, "dark".into(), "Dark");
                        ui.selectable_value(&mut self.config.theme, "light".into(), "Light");
                    });
                if ui.button("Save settings").clicked() {
                    match self.config.save() {
                        Ok(()) => self.status = "Settings saved".into(),
                        Err(e) => self.status = e.to_string(),
                    }
                }
            });
        }
        if self.split_view {
            egui::SidePanel::right("secondary-view")
                .resizable(true)
                .default_width(360.0)
                .show(ctx, |ui| {
                    let report_gui_test = std::env::var_os("RNP_GUI_TEST_LOCATORS").is_some();
                    let transform = report_gui_test.then(|| gui_test_coordinates(ctx)).flatten();
                    ui.horizontal(|ui| {
                        ui.heading(format!(
                            "Secondary view (active {})",
                            if self.active_pane == 1 { "yes" } else { "no" }
                        ));
                        let secondary_move = ui.button("Move to Other View (secondary)");
                        if let Some((offset, scale)) = transform {
                            let point = (secondary_move.rect.center() + offset) * scale;
                            eprintln!("RNP_GUI_SECONDARY_MOVE {:.0} {:.0}", point.x, point.y);
                        }
                        if secondary_move.clicked() && self.active_pane == 1 {
                            self.move_active_document_to_other_view();
                            self.status = "Moved document to other view".into();
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        for (index, doc) in self.secondary_state.documents.iter().enumerate() {
                            let label = if doc.dirty {
                                format!("{} *", doc.title)
                            } else {
                                doc.title.clone()
                            };
                            let tab =
                                ui.selectable_label(index == self.secondary_state.active, label);
                            if let Some((offset, scale)) = transform {
                                let point = (tab.rect.center() + offset) * scale;
                                eprintln!(
                                    "RNP_GUI_SECONDARY_TAB {} {:.0} {:.0}",
                                    doc.title, point.x, point.y
                                );
                            }
                            if tab.clicked() {
                                self.secondary_state.active = index;
                                self.active_pane = 1;
                            }
                        }
                    });
                    let save = ui.button("Save Secondary");
                    if let Some((offset, scale)) = transform {
                        let point = (save.rect.center() + offset) * scale;
                        eprintln!("RNP_GUI_SECONDARY_SAVE {:.0} {:.0}", point.x, point.y);
                    }
                    if save.clicked() {
                        self.status = match self.secondary_state.active_document_mut().save() {
                            Ok(()) => {
                                if report_gui_test {
                                    eprintln!("RNP_GUI_SECONDARY_SAVED");
                                }
                                "Saved secondary view".into()
                            }
                            Err(error) => error.to_string(),
                        };
                    }
                    let secondary_id =
                        egui::Id::new(("secondary-document-editor", self.secondary_state.active));
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        let response = ui.add(
                            egui::TextEdit::multiline(
                                &mut self.secondary_state.active_document_mut().text,
                            )
                            .id(secondary_id)
                            .desired_width(f32::INFINITY)
                            .desired_rows(24),
                        );
                        if let Some((offset, scale)) = transform {
                            let point = (response.rect.center() + offset) * scale;
                            eprintln!("RNP_GUI_SECONDARY_EDITOR {:.0} {:.0}", point.x, point.y);
                        }
                        if response.clicked() || response.changed() {
                            self.active_pane = 1;
                        }
                        if response.changed() {
                            self.secondary_state.active_document_mut().dirty = true;
                            if report_gui_test {
                                eprintln!(
                                    "RNP_GUI_SECONDARY_VIEW 1 {} {}",
                                    self.secondary_state.active_document().title,
                                    self.secondary_state.active_document().text.len()
                                );
                            }
                        }
                    });
                });
        }
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(ctx.style().visuals.extreme_bg_color)
                    .inner_margin(egui::Margin::same(0.0)),
            )
            .show(ctx, |ui| {
                let report_tabs = std::env::var_os("RNP_GUI_TEST_LOCATORS").is_some();
                let tab_transform = report_tabs.then(|| gui_test_coordinates(ctx)).flatten();
                egui::Frame::none()
                    .fill(panel_fill)
                    .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                    .stroke(egui::Stroke::new(1.0, border_stroke.color))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            for (i, doc) in self.state.documents.iter().enumerate() {
                                let active = i == self.state.active;
                                let label = if doc.dirty {
                                    format!("{} •", doc.title)
                                } else {
                                    doc.title.clone()
                                };
                                let text_color = if active {
                                    ctx.style().visuals.strong_text_color()
                                } else {
                                    ctx.style().visuals.weak_text_color()
                                };
                                let tab = ui.add(
                                    egui::Button::new(egui::RichText::new(label).color(text_color))
                                        .selected(active)
                                        .fill(if active {
                                            ctx.style().visuals.selection.bg_fill
                                        } else {
                                            egui::Color32::TRANSPARENT
                                        })
                                        .stroke(if active {
                                            ctx.style().visuals.selection.stroke
                                        } else {
                                            egui::Stroke::NONE
                                        })
                                        .rounding(egui::Rounding::same(6.0)),
                                );
                                if let Some((offset, scale)) = tab_transform {
                                    let point = (tab.rect.center() + offset) * scale;
                                    eprintln!(
                                        "RNP_GUI_TAB {} {:.0} {:.0}",
                                        doc.title, point.x, point.y
                                    );
                                }
                                if tab.clicked() && i != self.state.active {
                                    self.state.active = i;
                                    #[cfg(windows)]
                                    if let Some(notifications) = &self.native_notifications {
                                        notifications.plugin.emit(1010, notifications.ids[i]);
                                        // BUFFERACTIVATED
                                    }
                                }
                            }
                            let close = ui.add_enabled(
                                self.state.documents.len() > 1,
                                egui::Button::new("Close tab"),
                            );
                            if let Some((offset, scale)) = tab_transform {
                                let point = (close.rect.center() + offset) * scale;
                                eprintln!("RNP_GUI_CLOSE_TAB {:.0} {:.0}", point.x, point.y);
                            }
                            if close.clicked() {
                                self.close_active_document();
                            }
                        });
                        if report_tabs {
                            eprintln!("RNP_GUI_ACTIVE {}", self.state.active_document().title);
                        }
                    });
                egui::Frame::none()
                    .inner_margin(egui::Margin::symmetric(12.0, 6.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.menu_button("Code Folds", |ui| {
                                let ranges = self.state.foldable_line_ranges();
                                for (start, end) in ranges {
                                    let folded = self
                                        .state
                                        .active_document()
                                        .folded_headers
                                        .contains(&start);
                                    if ui
                                        .button(format!(
                                            "{} {}-{}",
                                            if folded { "▶" } else { "▼" },
                                            start + 1,
                                            end + 1
                                        ))
                                        .clicked()
                                    {
                                        let doc = self.state.active_document_mut();
                                        if folded {
                                            doc.folded_headers.remove(&start);
                                        } else {
                                            doc.folded_headers.insert(start);
                                        }
                                    }
                                }
                            });
                            ui.menu_button("Macro", |ui| {
                                let label = if self.recording_macro {
                                    "■ Stop macro"
                                } else {
                                    "● Record macro"
                                };
                                if ui.button(label).clicked() {
                                    self.recording_macro = !self.recording_macro;
                                }
                                if ui.button("▶ Replay macro").clicked() {
                                    self.macro_recording
                                        .replay(&mut self.state, &mut self.cursor_set);
                                    self.status = format!(
                                        "Replayed {} macro action(s)",
                                        self.macro_recording.actions().len()
                                    );
                                }
                                if ui.button("Clear macro").clicked() {
                                    self.macro_recording = EditorMacro::default();
                                }
                                if ui.button("Save macro").clicked() {
                                    if let Some(path) = rfd::FileDialog::new()
                                        .set_file_name("macro.json")
                                        .save_file()
                                    {
                                        self.status = match self.macro_recording.save(path) {
                                            Ok(()) => "Macro saved".into(),
                                            Err(error) => error.to_string(),
                                        };
                                    }
                                }
                                if ui.button("Load macro").clicked() {
                                    if let Some(path) = rfd::FileDialog::new().pick_file() {
                                        self.status = match EditorMacro::load(path) {
                                            Ok(recording) => {
                                                self.macro_recording = recording;
                                                "Macro loaded".into()
                                            }
                                            Err(error) => error.to_string(),
                                        };
                                    }
                                }
                                ui.label(format!(
                                    "{} action(s)",
                                    self.macro_recording.actions().len()
                                ));
                            });
                        });
                    });
                ui.separator();
                let font_size = self.config.font_size;
                let language = Language::from_path(self.state.active_document().path.as_deref());
                let folded = self.state.active_document().folded_headers.clone();
                let source_text = self.state.active_document().text.clone();
                let mut visible_lines = Vec::new();
                let display_text = if folded.is_empty() {
                    source_text.clone()
                } else {
                    let ranges = self.state.foldable_line_ranges();
                    let lines: Vec<&str> = source_text.lines().collect();
                    let mut hidden = HashSet::new();
                    let mut result = Vec::new();
                    for (start, end) in ranges {
                        if folded.contains(&start) {
                            for line in start.saturating_add(1)..=end {
                                hidden.insert(line);
                            }
                        }
                    }
                    for (index, line) in lines.iter().enumerate() {
                        if !hidden.contains(&index) {
                            result.push((*line).to_string());
                            visible_lines.push(index + 1);
                        }
                    }
                    result.join("\n")
                };
                let editor_id = egui::Id::new(("document-editor", self.state.active));
                let editable = self.config.keymap != "vim" || self.vim_insert;
                let editor_owns_paste = !self.state.active_document().is_read_only()
                    && ctx
                        .memory(|memory| memory.has_focus(editor_id) || memory.focused().is_none());
                let mut paste_changed = false;
                if std::env::var_os("RNP_GUI_TEST_LOCATORS").is_some() {
                    let pasted = ctx.input(|input| {
                        input
                            .events
                            .iter()
                            .filter(|event| matches!(event, egui::Event::Paste(_)))
                            .count()
                    });
                    if pasted > 0 {
                        eprintln!(
                            "RNP_GUI_PASTE_SEEN {pasted} focus={} editable={editable} folded={}",
                            ctx.memory(|memory| memory.has_focus(editor_id)),
                            !folded.is_empty()
                        );
                    }
                }
                if std::env::var_os("RNP_GUI_TEST_LOCATORS").is_some() {
                    // Advertise the active document and text length so native GUI
                    // tests can assert view/tab state without decoding status text.
                    let view = format!(
                        "{} {} {}",
                        self.state.active,
                        self.state.active_document().title,
                        self.state.active_document().text.len()
                    );
                    if self.last_reported_view != view {
                        self.last_reported_view = view.clone();
                        eprintln!("RNP_GUI_VIEW {view}");
                    }
                }
                if editable
                    && folded.is_empty()
                    && editor_owns_paste
                    && ctx.input(|input| {
                        input
                            .events
                            .iter()
                            .any(|event| matches!(event, egui::Event::Paste(_)))
                    })
                {
                    if let Some(mut state) = egui::TextEdit::load_state(ctx, editor_id) {
                        if let Some(range) = state.cursor.char_range() {
                            let mut pastes = Vec::new();
                            ctx.input_mut(|input| {
                                input.events.retain(|event| {
                                    if let egui::Event::Paste(text) = event {
                                        pastes.push(text.clone());
                                        false
                                    } else {
                                        true
                                    }
                                })
                            });
                            let text = &self.state.active_document().text;
                            let byte = |index| {
                                text.char_indices()
                                    .nth(index)
                                    .map_or(text.len(), |(offset, _)| offset)
                            };
                            let (mut anchor, mut caret) =
                                (byte(range.secondary.index), byte(range.primary.index));
                            for paste in pastes {
                                if let Some(end) = self.state.paste_selection(anchor, caret, &paste)
                                {
                                    paste_changed = true;
                                    anchor = end;
                                    caret = end;
                                    let index =
                                        self.state.active_document().text[..end].chars().count();
                                    state.cursor.set_char_range(Some(
                                        egui::text::CCursorRange::one(egui::text::CCursor::new(
                                            index,
                                        )),
                                    ));
                                    state.clone().store(ctx, editor_id);
                                }
                            }
                        }
                    }
                }
                let doc_read_only = self.state.active_document().is_read_only();
                let fold_headers: Vec<usize> = self
                    .state
                    .foldable_line_ranges()
                    .into_iter()
                    .map(|(start, _)| start)
                    .collect();
                let mut fold_toggle: Option<usize> = None;
                let doc = self.state.active_document_mut();
                let word_wrap = self.config.word_wrap;
                let mut layouter = move |ui: &egui::Ui, text: &str, wrap_width: f32| {
                    let mut job = highlighter::layout_for(text, font_size, dark, language);
                    if word_wrap {
                        job.wrap.max_width = wrap_width;
                    }
                    ui.fonts(|fonts| fonts.layout_job(job))
                };
                let mut changed = paste_changed;
                let mut clicked_line = None;
                let extend_mouse = ctx.input(|i| i.modifiers.shift);
                let editor_min_height = ui.available_height();
                egui::ScrollArea::new([!word_wrap, true])
                    .id_salt("document-scroll")
                    .auto_shrink([false; 2])
                    .show(ui, |ui| {
                        ui.horizontal_top(|ui| {
                            let digits = doc.text.lines().count().max(1).ilog10() + 1;
                            let gutter_width = (digits.max(3) as f32 * font_size * 0.7) + 16.0;
                            let (_, gutter) = ui.allocate_space(egui::vec2(gutter_width, 0.0));
                            let editor_width = ui.available_width().max(0.0);
                            let mut rendered = display_text.clone();
                            let output = egui::TextEdit::multiline(if folded.is_empty() {
                                &mut doc.text
                            } else {
                                &mut rendered
                            })
                            .id(editor_id)
                            .interactive(editable && !doc_read_only && folded.is_empty())
                            .desired_rows(1)
                            .desired_width(editor_width)
                            .min_size(egui::vec2(0.0, editor_min_height))
                            .hint_text("Start typing, or choose Open to edit an existing file.")
                            .layouter(&mut layouter)
                            .show(ui);
                            let mut logical_line = 0;
                            let mut starts_line = true;
                            let clip = ui.clip_rect();
                            let gutter_color = ui.visuals().text_color().gamma_multiply(0.75);
                            for row in &output.galley.rows {
                                let rect = row.rect.translate(output.galley_pos.to_vec2());
                                if starts_line
                                    && rect.max.y >= clip.min.y
                                    && rect.min.y <= clip.max.y
                                {
                                    let line = visible_lines
                                        .get(logical_line)
                                        .copied()
                                        .unwrap_or(logical_line + 1);
                                    let bounds = egui::Rect::from_min_max(
                                        egui::pos2(gutter.left(), rect.top()),
                                        egui::pos2(gutter.right(), rect.bottom()),
                                    );
                                    let hit = ui.interact(
                                        bounds,
                                        editor_id.with(("line", line)),
                                        egui::Sense::click(),
                                    );
                                    let mut marker_clicked = false;
                                    if fold_headers.contains(&(line.saturating_sub(1))) {
                                        let marker = egui::Rect::from_min_max(
                                            egui::pos2(gutter.left(), rect.top()),
                                            egui::pos2(gutter.left() + 12.0, rect.bottom()),
                                        );
                                        let marker_hit = ui.interact(
                                            marker,
                                            editor_id.with(("fold", line)),
                                            egui::Sense::click(),
                                        );
                                        if marker_hit.hovered() {
                                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                        }
                                        if let Some((offset, scale)) = gui_test_coordinates(ctx) {
                                            if std::env::var_os("RNP_GUI_TEST_LOCATORS").is_some() {
                                                let point =
                                                    (marker.center() + offset) * scale;
                                                eprintln!(
                                                    "RNP_GUI_FOLD_MARKER {} {:.0} {:.0}",
                                                    line, point.x, point.y
                                                );
                                            }
                                        }
                                        if marker_hit.clicked() {
                                            marker_clicked = true;
                                            fold_toggle = Some(line.saturating_sub(1));
                                        }
                                        let symbol = if folded
                                            .contains(&(line.saturating_sub(1)))
                                        {
                                            "▸"
                                        } else {
                                            "▾"
                                        };
                                        ui.painter().text(
                                            marker.center(),
                                            egui::Align2::CENTER_CENTER,
                                            symbol,
                                            egui::FontId::monospace(font_size * 0.8),
                                            gutter_color,
                                        );
                                    }
                                    if hit.clicked() && !marker_clicked {
                                        clicked_line = Some(line);
                                    }
                                    if let Some((offset, scale)) = gui_test_coordinates(ctx) {
                                        if std::env::var_os("RNP_GUI_TEST_LOCATORS").is_some()
                                            && line <= 8
                                        {
                                            let point = (egui::pos2(
                                                rect.left() + 2.0,
                                                rect.center().y,
                                            ) + offset)
                                                * scale;
                                            eprintln!(
                                                "RNP_GUI_EDITOR_LINE {} {:.0} {:.0}",
                                                line, point.x, point.y
                                            );
                                        }
                                    }
                                    ui.painter().text(
                                        egui::pos2(gutter.right() - 6.0, rect.center().y),
                                        egui::Align2::RIGHT_CENTER,
                                        line,
                                        egui::FontId::monospace(font_size),
                                        gutter_color,
                                    );
                                }
                                starts_line = row.ends_with_newline;
                                logical_line += usize::from(starts_line);
                            }

                            if std::env::var_os("RNP_GUI_TEST_LOCATORS").is_some() {
                                if let Some((offset, scale)) = gui_test_coordinates(ctx) {
                                    let point =
                                        (output.response.rect.min + egui::vec2(20.0, 8.0) + offset)
                                            * scale;
                                    eprintln!("RNP_GUI_EDITOR {:.0} {:.0}", point.x, point.y);
                                }
                            }
                            changed |= output.response.changed();
                            if let Some(range) = output.cursor_range.filter(|_| folded.is_empty()) {
                                let byte = |index| {
                                    doc.text
                                        .char_indices()
                                        .nth(index)
                                        .map_or(doc.text.len(), |(offset, _)| offset)
                                };
                                let anchor = byte(range.secondary.ccursor.index);
                                let caret = byte(range.primary.ccursor.index);
                                let multi_click = output.response.clicked()
                                    && ctx.input(|i| i.modifiers.command || i.modifiers.ctrl);
                                if multi_click {
                                    self.cursor_set.add_cursor(caret);
                                    self.status = format!("Added mouse cursor at byte {caret}");
                                } else {
                                    self.cursor_set = CursorSet::default();
                                    self.cursor_set.add_selection(anchor, caret);
                                }
                                if anchor != caret
                                    && std::env::var_os("RNP_GUI_TEST_LOCATORS").is_some()
                                {
                                    eprintln!("RNP_GUI_SELECTION {} {}", anchor, caret);
                                }
                            }
                        })
                    });
                if changed && doc_read_only {
                    // Read-only documents (user toggle or read-only file attribute)
                    // must ignore editor mutations, including IME and paste paths.
                    changed = false;
                }
                if changed {
                    doc.dirty = true;
                    if cfg!(any(target_os = "windows", target_os = "macos"))
                        && std::env::var_os("RNP_GUI_TEST_LOCATORS").is_some()
                    {
                        eprintln!("RNP_GUI_EDITED_BYTES {}", doc.text.len());
                    }
                }
                if let Some(header) = fold_toggle.take() {
                    if !doc.folded_headers.remove(&header) {
                        doc.folded_headers.insert(header);
                    }
                    let folded_now = doc.folded_headers.contains(&header);
                    self.status = if folded_now {
                        format!("Folded line {}", header + 1)
                    } else {
                        format!("Unfolded line {}", header + 1)
                    };
                }
                if let Some(line) = clicked_line {
                    let offset = doc
                        .text
                        .split_inclusive('\n')
                        .take(line.saturating_sub(1))
                        .map(str::len)
                        .sum();
                    if extend_mouse && !self.cursor_set.ranges().is_empty() {
                        self.cursor_set.extend_to(0, offset);
                        self.status = format!("Extended selection to line {line}");
                    } else {
                        self.cursor_set.add_cursor(offset);
                        self.status = format!("Added mouse cursor on line {line}");
                    }
                }
            });
    }
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        #[cfg(windows)]
        if let Some(notifications) = self.native_notifications.take() {
            notifications.plugin.emit(1019, 0); // BEFORESHUTDOWN
            notifications.plugin.emit(1009, 0); // SHUTDOWN
        }
        let _ = self.config.save();
        if let Some(path) = Session::default_path() {
            let session = Session {
                paths: self
                    .state
                    .documents
                    .iter()
                    .filter_map(|document| document.path.clone())
                    .collect(),
            };
            let _ = session.save(&path);
        }
    }
}
pub fn run(path: Option<std::path::PathBuf>) -> eframe::Result {
    #[cfg(target_os = "windows")]
    apply_windows_app_id();
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1180.0, 760.0])
        .with_min_inner_size([720.0, 420.0])
        .with_title("rnotepad++")
        .with_app_id("rnotepad-plus-plus");
    #[cfg(target_os = "macos")]
    {
        viewport = viewport
            .with_titlebar_shown(true)
            .with_title_shown(true)
            .with_titlebar_buttons_shown(true);
    }
    eframe::run_native(
        "rnotepad++",
        eframe::NativeOptions {
            viewport,
            ..Default::default()
        },
        Box::new(|_context| {
            install_platform_fonts(&_context.egui_ctx);
            let app = RNotepadApp::with_path(path);
            #[cfg(windows)]
            let app = {
                let mut app = app;
                if let Err(error) = app.load_native_notifications(_context) {
                    app.status = format!("Native notification plugin: {error}");
                    eprintln!("{}", app.status);
                }
                app
            };
            Ok(Box::new(app))
        }),
    )
}

/// Assert that every default non-edit accelerator in the official v8.8.8
/// inventory maps to a unique effect. Used by tests and by the live Windows
/// key-delivery harness (`--list-non-edit-accelerators`) so the expected
/// effect list is generated from the same table the GUI dispatches.
fn inventory_bindings(
    inventory: &str,
) -> Vec<(String, AcceleratorKey, bool, bool, bool, AcceleratorEffect)> {
    let mut bindings = Vec::new();
    for line in inventory.lines() {
        let columns: Vec<&str> = line.split('|').collect();
        if columns.len() < 5 {
            continue;
        }
        let command = columns[1].trim().trim_matches('`');
        let shortcut = columns[2].trim().trim_matches('`');
        if !command.starts_with("IDM_")
            || shortcut.is_empty()
            || shortcut == "Default shortcut"
        {
            continue;
        }
        let mut parts: Vec<&str> = shortcut.split('+').collect();
        let name = *parts.last().unwrap();
        if name == "ADD" {
            parts.pop();
            parts.push("NUMPAD_ADD");
        }
        let ctrl = parts.contains(&"Ctrl");
        let alt = parts.contains(&"Alt");
        let shift = parts.contains(&"Shift");
        let key = match name {
            "F1" => AcceleratorKey::F1,
            "F2" => AcceleratorKey::F2,
            "F3" => AcceleratorKey::F3,
            "F4" => AcceleratorKey::F4,
            "F5" => AcceleratorKey::F5,
            "F7" => AcceleratorKey::F7,
            "F8" => AcceleratorKey::F8,
            "F11" => AcceleratorKey::F11,
            "F12" => AcceleratorKey::F12,
            "NEXT" | "NUMPAD_NEXT" => AcceleratorKey::PageDown,
            "PRIOR" | "NUMPAD_PRIOR" => AcceleratorKey::PageUp,
            value if value.starts_with("NUMPAD") => {
                let digit = value
                    .trim_start_matches("NUMPAD")
                    .chars()
                    .next()
                    .and_then(|ch| ch.to_digit(10))
                    .unwrap_or(1) as u8;
                AcceleratorKey::Numpad(digit)
            }
            value => AcceleratorKey::Char(value.chars().next().unwrap()),
        };
        if let Some(effect) = shortcut_effect(key, ctrl, alt, shift) {
            bindings.push((command.to_string(), key, ctrl, alt, shift, effect));
        }
    }
    bindings
}

/// Names of default non-edit accelerator effects, in inventory order, one per
/// line: `<IDM_COMMAND>\t<shortcut>\t<effect>`.
pub fn accelerator_inventory_lines() -> Vec<String> {
    inventory_bindings(include_str!("../docs/notepadpp-shortcut-action-inventory.md"))
        .into_iter()
        .map(|(command, key, ctrl, alt, shift, effect)| {
            let mut keys: Vec<String> = Vec::new();
            if ctrl {
                keys.push("Ctrl".into());
            }
            if alt {
                keys.push("Alt".into());
            }
            if shift {
                keys.push("Shift".into());
            }
            keys.push(effect.key_name(key));
            format!("{command}\t{}\t{}", keys.join("+"), effect.label())
        })
        .collect()
}

#[cfg(test)]
mod shortcut_tests {
    use super::{
        accelerator_inventory_lines, inventory_bindings, shortcut_effect, AcceleratorEffect as E,
        AcceleratorKey as K,
    };


    #[test]
    fn inventory_default_non_edit_accelerators_all_dispatch() {
        let inventory = include_str!("../docs/notepadpp-shortcut-action-inventory.md");
        let bindings = inventory_bindings(inventory);
        for (command, _, _, _, _, effect) in &bindings {
            assert!(
                !effect.label().is_empty(),
                "missing effect label for {command}"
            );
        }
        assert_eq!(
            bindings.len(),
            83,
            "expected all 83 default non-edit accelerator rows"
        );
        // The CLI-friendly table used by the Windows key-delivery harness must
        // list one line per binding with a unique effect name.
        let lines = accelerator_inventory_lines();
        assert_eq!(lines.len(), 83);
        assert!(lines.iter().all(|line| line.split('\t').count() == 3));
        println!("notepad++ non-edit accelerator inventory lines: {}", lines.len());
    }

    #[test]
    fn default_non_edit_accelerators_map_to_expected_effects() {
        assert_eq!(
            shortcut_effect(K::Char('N'), true, false, false),
            Some(E::NewDocument)
        );
        assert_eq!(
            shortcut_effect(K::Char('S'), true, false, true),
            Some(E::SaveAll)
        );
        assert_eq!(
            shortcut_effect(K::F3, false, false, true),
            Some(E::FindPrevious)
        );
        assert_eq!(
            shortcut_effect(K::F4, false, false, false),
            Some(E::NextFound)
        );
        assert_eq!(
            shortcut_effect(K::F2, false, false, false),
            Some(E::NextBookmark)
        );
        assert_eq!(
            shortcut_effect(K::F2, true, false, false),
            Some(E::ToggleBookmark)
        );
        assert_eq!(
            shortcut_effect(K::Char('0'), false, true, false),
            Some(E::FoldAll)
        );
        assert_eq!(
            shortcut_effect(K::Char('F'), true, true, true),
            Some(E::UnfoldCurrent)
        );
        assert_eq!(
            shortcut_effect(K::Char('P'), true, false, true),
            Some(E::MacroPlayback)
        );
        assert_eq!(
            shortcut_effect(K::PageDown, true, false, false),
            Some(E::NextTab)
        );
        assert_eq!(
            shortcut_effect(K::Tab, true, false, true),
            Some(E::PreviousTab)
        );
        assert_eq!(
            shortcut_effect(K::F11, false, false, false),
            Some(E::FullScreen)
        );
        assert_eq!(shortcut_effect(K::F1, false, false, false), Some(E::About));
        assert_eq!(shortcut_effect(K::Char('Z'), true, false, false), None);
    }
}
