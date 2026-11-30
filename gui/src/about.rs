//! The About window: the logo, the version, links and the paths the app keeps.
//!
//! An auto-sized `egui::Window`: it is as tall as its page.

use std::path::{Path, PathBuf};
use std::process::Command;

use egui::{CursorIcon, FontFamily, Margin, RichText, Sense, Stroke, TextStyle, Vec2};

use crate::config;
use crate::config::LogLevel;
use crate::logging;
use crate::logo;
use crate::style;

const WINDOW_TITLE: &str = "About renameAnt";
const OPENER: &str = "xdg-open";
/// The page's padding from the window's edge, the window frame's margin
/// included.
const PAGE_PADDING: i8 = 24;
const LOGO_SIZE: f32 = 112.0;
/// The one gap between every row on the page, so the rhythm does not drift.
const ROW_SPACING: f32 = 12.0;
const NAME_FONT_SIZE: f32 = 28.0;
/// The window's fixed width.
const WINDOW_WIDTH: f32 = 560.0;
const LABEL_COLUMN_WIDTH: f32 = 76.0;
const PATH_PADDING: f32 = 2.0;
const DESCRIPTION: &str = "Linux bulk rename utility.";
const VERSION_LABEL: &str = "Version";
/// The button carries the copy result, so the report itself is never shown.
const COPY_LABEL: &str = "Copy system information";
const COPIED_LABEL: &str = "Copied system information";
const COPY_HINT: &str = "Copy hardware, OS and app information for a bug report.";
/// How long the copy confirmation stays in its button.
const COPY_FEEDBACK: f64 = 2.0;
const LOG_ROW_LABEL: &str = "Logs";
const LOG_LEVEL_LABEL: &str = "Log level";
const COPYRIGHT: &str = "renameAnt © since 2026.";
const LINK_WEBSITE: &str = "Website";
const LINK_RELEASES: &str = "Releases";
const LINK_ISSUES: &str = "Report a bug";

#[derive(Default)]
pub struct About {
    open: bool,
    panel: Panel,
}

#[derive(Default)]
struct Panel {
    logo: Option<egui::TextureHandle>,
    /// When the environment info was last copied, for the confirmation.
    copied_at: Option<f64>,
    level: LogLevel,
    level_changed: bool,
}

impl About {
    pub fn toggle(&mut self) {
        self.open = !self.open;
        if self.open {
            self.panel.copied_at = None;
        }
    }

    /// Returns whether the panel changed the saved log level.
    pub fn show(&mut self, ctx: &egui::Context, level: &mut LogLevel) -> bool {
        if !self.open {
            return false;
        }
        if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            self.open = false;
            return false;
        }
        // A level saved in the main window is not overridden by a pending change
        // made here.
        if !self.panel.level_changed {
            self.panel.level = *level;
        }

        let mut open = true;
        egui::Window::new(WINDOW_TITLE)
            .auto_sized()
            .collapsible(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .open(&mut open)
            .show(ctx, |ui| {
                // The window frame pads by its own margin; the page adds the rest.
                let page = Margin::same(PAGE_PADDING) - ui.spacing().window_margin;
                egui::Frame::new().inner_margin(page).show(ui, |ui| {
                    ui.set_width(WINDOW_WIDTH - 2.0 * f32::from(PAGE_PADDING));
                    panel_ui(ui, &mut self.panel);
                });
            });
        self.open = open;

        if self.panel.level_changed {
            *level = self.panel.level;
            self.panel.level_changed = false;
            return true;
        }
        false
    }
}

fn panel_ui(ui: &mut egui::Ui, panel: &mut Panel) {
    if panel.logo.is_none() {
        panel.logo = Some(logo::texture(ui.ctx()));
    }
    // Every gap is explicit; egui's own item spacing would otherwise add to it.
    ui.spacing_mut().item_spacing.y = 0.0;

    ui.vertical_centered(|ui| {
        if let Some(logo) = panel.logo.as_ref() {
            let image = egui::Image::new(logo)
                .fit_to_exact_size(Vec2::splat(LOGO_SIZE))
                .alt_text("renameAnt");
            ui.add(image);
        }
        ui.add_space(ROW_SPACING);
        ui.label(
            RichText::new("renameAnt").family(FontFamily::Monospace).size(NAME_FONT_SIZE).strong(),
        );
        ui.add_space(ROW_SPACING);
        ui.label(DESCRIPTION);
    });

    ui.add_space(ROW_SPACING);
    ui.separator();
    ui.add_space(ROW_SPACING);

    ui.horizontal(|ui| {
        label_column(ui, VERSION_LABEL);
        ui.label(RichText::new(env!("CARGO_PKG_VERSION")).strong());
    });
    for (label, path, open_folder) in paths() {
        ui.add_space(ROW_SPACING);
        ui.horizontal(|ui| {
            label_column(ui, label);
            path_value(ui, path, open_folder);
        });
    }
    ui.add_space(ROW_SPACING);
    ui.horizontal(|ui| {
        label_column(ui, LOG_LEVEL_LABEL);
        panel.level_changed |= log_level_combo(ui, &mut panel.level);
    });

    ui.add_space(ROW_SPACING);
    ui.separator();
    ui.add_space(ROW_SPACING);
    copy_system_information(ui, &mut panel.copied_at);

    ui.add_space(ROW_SPACING);
    links_row(ui);

    ui.add_space(ROW_SPACING);
    ui.vertical_centered(|ui| {
        ui.label(format!("{COPYRIGHT} {}.", env!("CARGO_PKG_LICENSE")));
    });
}

/// The button carries the result, so the report goes to the clipboard only.
fn copy_system_information(ui: &mut egui::Ui, copied_at: &mut Option<f64>) {
    let now = ui.ctx().input(|input| input.time);
    if copied_at.is_some_and(|at| now - at >= COPY_FEEDBACK) {
        *copied_at = None;
    }

    let label = if copied_at.is_some() { COPIED_LABEL } else { COPY_LABEL };
    ui.vertical_centered(|ui| {
        // Hold the wider label's width, so the swap cannot resize the button.
        let font = TextStyle::Body.resolve(ui.style());
        let width = [COPY_LABEL, COPIED_LABEL]
            .iter()
            .map(|text| {
                ui.painter()
                    .layout_no_wrap((*text).to_owned(), font.clone(), egui::Color32::PLACEHOLDER)
                    .size()
                    .x
            })
            .fold(0.0, f32::max)
            + 2.0 * style::BUTTON_PADDING.x;
        let button = egui::Button::new(label).min_size(Vec2::new(width, 0.0));
        if ui.add(button).on_hover_text(COPY_HINT).clicked() {
            ui.ctx().copy_text(info());
            *copied_at = Some(now);
        }
    });

    if let Some(at) = *copied_at {
        let remaining = COPY_FEEDBACK - (now - at);
        ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(remaining));
    }
}

/// The title column: every value in the table starts at the same x, and the
/// title stays the muted tier so the value beside it reads first.
fn label_column(ui: &mut egui::Ui, text: &str) {
    let font = TextStyle::Body.resolve(ui.style());
    let color = ui.visuals().text_color();
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, color);
    let width = galley.size().x.max(LABEL_COLUMN_WIDTH);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, galley.size().y), Sense::hover());
    ui.painter().galley(rect.left_top(), galley, color);
}

/// Centred at the foot of the page, and each link names its destination on hover.
fn links_row(ui: &mut egui::Ui) {
    let repository = env!("CARGO_PKG_REPOSITORY");
    let links = [
        (LINK_WEBSITE, repository.to_owned()),
        (LINK_RELEASES, format!("{repository}/releases")),
        (LINK_ISSUES, format!("{repository}/issues/new")),
    ];
    let font = TextStyle::Body.resolve(ui.style());
    let color = ui.visuals().hyperlink_color;
    let width: f32 = links
        .iter()
        .map(|(label, _)| {
            ui.painter().layout_no_wrap((*label).to_owned(), font.clone(), color).size().x
        })
        .sum::<f32>()
        + ui.spacing().item_spacing.x * (links.len() - 1) as f32;

    ui.horizontal(|ui| {
        ui.add_space(((ui.available_width() - width) / 2.0).max(0.0));
        for (label, url) in links {
            if ui.link(label).on_hover_text(url.as_str()).clicked() {
                open_target(std::ffi::OsStr::new(&url));
            }
        }
    });
}

/// `open_folder` marks a path that must not be launched: the binary itself
/// would start a second copy of the app.
fn paths() -> [(&'static str, Option<PathBuf>, bool); 4] {
    [
        ("Binary", std::env::current_exe().ok(), true),
        ("Config", config::default_path().ok(), false),
        ("Journal", renameant_core::journal::default_path().ok(), false),
        (LOG_ROW_LABEL, logging::directory(), false),
    ]
}

fn path_value(ui: &mut egui::Ui, path: Option<PathBuf>, open_folder: bool) {
    let Some(path) = path else {
        ui.weak("unavailable");
        return;
    };

    let text = path.display().to_string();
    let font = TextStyle::Body.resolve(ui.style());
    let color = ui.visuals().hyperlink_color;
    let mut job = egui::text::LayoutJob::simple(text, font, color, f32::INFINITY);
    let wrap_width = ui.available_width() - 2.0 * PATH_PADDING;
    job.wrap = egui::text::TextWrapping::truncate_at_width(wrap_width);
    let galley = ui.painter().layout_job(job);

    // The row is hard to hit at glyph height, so pad the hit area vertically.
    let size = galley.size() + Vec2::splat(2.0 * PATH_PADDING);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    // A long path is truncated, so the hover carries the whole thing.
    let response = response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(format!("{}\nClick to open.", path.display()));
    let underline = if response.hovered() {
        Stroke::new(ui.style().visuals.widgets.hovered.fg_stroke.width, color)
    } else {
        Stroke::NONE
    };
    ui.painter().add(
        egui::epaint::TextShape::new(rect.left_top() + Vec2::splat(PATH_PADDING), galley, color)
            .with_underline(underline),
    );
    if response.clicked() {
        let target = if open_folder { path.parent().unwrap_or(&path) } else { &path };
        open_target(target.as_os_str());
    }
}

fn log_level_combo(ui: &mut egui::Ui, level: &mut LogLevel) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt("log-level")
        .selected_text(level.as_str())
        .show_ui(ui, |ui| {
            for candidate in LogLevel::ALL {
                if ui.selectable_value(level, candidate, candidate.as_str()).changed() {
                    changed = true;
                }
            }
        })
        .response
        .on_hover_text("Messages at this level and above are written to the log file.");
    changed
}

/// One spawn-and-reap for files, folders and URLs: the opener hands off and
/// returns.
fn open_target(target: &std::ffi::OsStr) {
    match Command::new(OPENER).arg(target).spawn() {
        Ok(mut child) => {
            std::thread::spawn(move || {
                let _ = child.wait();
            });
        }
        Err(error) => {
            eprintln!("renameAnt: could not open {}: {error}", Path::new(target).display());
        }
    }
}

fn info() -> String {
    let mut lines = vec![
        format!("renameAnt {}", env!("CARGO_PKG_VERSION")),
        format!("Build: {}", if cfg!(debug_assertions) { "debug" } else { "release" }),
        format!("Install: {}", install_kind()),
    ];
    let os = os_name().unwrap_or_else(|| "unknown".to_owned());
    lines.push(format!("OS: {os} ({})", std::env::consts::ARCH));
    if let Some(kernel) = read_trimmed("/proc/sys/kernel/osrelease") {
        lines.push(format!("Kernel: {kernel}"));
    }
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").ok().map(desktop_name);
    let session = std::env::var("XDG_SESSION_TYPE").ok();
    match (desktop, session) {
        (Some(desktop), Some(session)) => lines.push(format!("Desktop: {desktop} ({session})")),
        (Some(desktop), None) => lines.push(format!("Desktop: {desktop}")),
        (None, Some(session)) => lines.push(format!("Session: {session}")),
        (None, None) => {}
    }
    if let Some(cpu) = cpu_name() {
        lines.push(format!("CPU: {cpu}"));
    }
    if let Some(memory) = memory_gib() {
        lines.push(format!("Memory: {memory:.1} GiB"));
    }
    lines.join("\n")
}

/// KDE names no release in `XDG_CURRENT_DESKTOP`, so ask `plasmashell`.
fn desktop_name(desktop: String) -> String {
    if !desktop.eq_ignore_ascii_case("kde") {
        return desktop;
    }
    match plasma_version() {
        Some(version) => format!("{desktop} Plasma {version}"),
        None => desktop,
    }
}

/// `plasmashell --version` prints `plasmashell 6.7.3`; the version is the last
/// word.
fn plasma_version() -> Option<String> {
    let output = Command::new("plasmashell").arg("--version").output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?;
    Some(text.split_whitespace().last()?.to_owned())
}

/// shortcut: only the AppImage variable and the /usr prefix are checked; a
/// package installed elsewhere reports as a local build.
fn install_kind() -> &'static str {
    if std::env::var_os("APPIMAGE").is_some() {
        "AppImage"
    } else if std::env::current_exe().is_ok_and(|path| path.starts_with("/usr/")) {
        "system package"
    } else {
        "local build"
    }
}

fn read_trimmed(path: &str) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

fn os_name() -> Option<String> {
    os_name_from(&std::fs::read_to_string("/etc/os-release").ok()?)
}

fn os_name_from(os_release: &str) -> Option<String> {
    let line = os_release.lines().find(|line| line.starts_with("PRETTY_NAME="))?;
    Some(line.trim_start_matches("PRETTY_NAME=").trim_matches('"').to_owned())
}

fn cpu_name() -> Option<String> {
    let info = std::fs::read_to_string("/proc/cpuinfo").ok()?;
    let line = info.lines().find(|line| line.starts_with("model name"))?;
    Some(line.split_once(':')?.1.trim().to_owned())
}

fn memory_gib() -> Option<f64> {
    let info = std::fs::read_to_string("/proc/meminfo").ok()?;
    let line = info.lines().find(|line| line.starts_with("MemTotal:"))?;
    let kib: f64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kib / 1024.0 / 1024.0)
}

#[cfg(test)]
mod tests {
    use super::os_name_from;

    #[test]
    fn reads_the_pretty_os_name() {
        assert_eq!(
            os_name_from("NAME=\"CachyOS\"\nPRETTY_NAME=\"CachyOS Linux\"\n"),
            Some("CachyOS Linux".to_owned())
        );
        assert_eq!(os_name_from("NAME=\"CachyOS\"\n"), None);
    }
}
