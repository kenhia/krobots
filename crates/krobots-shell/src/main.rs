//! `krobots`: the window. Plays one Crossroads segment live and draws its
//! ground truth (WI 5575). See [`options::USAGE`] for the command line.
//!
//! The window is a thin layer: viewport maths ([`viewport`]), colours
//! ([`palette`]), playback ([`playback`]) and the mapping from the
//! segment to things to draw ([`scene`]) are plain, tested functions. It
//! only reads the segment, so a watched segment plays out exactly as
//! `krobots-run` plays it headless.

// Platform-dependent maths stays under the lint here (clippy.toml): this
// crate builds the match and steps the segment. Only `palette`, `viewport`
// and single drawing functions, each marked, may use it.

mod options;
mod palette;
mod playback;
mod png;
mod scene;
mod viewport;

use eframe::egui::{self, Color32, FontId, Pos2, Stroke};
use krobots_run::{setup, Match, Shuffle};
use krobots_sim::segment::Segment;
use krobots_sim::{council, reference};
use krobots_teams::Program;
use options::{Options, Shot, ShotView};
use playback::{speed_label, Clock};
use scene::{Extent, Mark, Pen};
use std::path::Path;
use std::process::ExitCode;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use viewport::{Canvas, Viewport};

/// In an unattended run, at most this many ticks are played a frame on the
/// way to a screenshot, so the window keeps answering its system.
const SHOT_TICKS_A_FRAME: u32 = 1000;
/// Frames drawn before the first screenshot, while the window settles.
const SETTLE_FRAMES: u64 = 5;
/// How long a requested screenshot may take before the run gives up.
const SHOT_TIMEOUT: Duration = Duration::from_secs(10);
/// A fight is framed with this much field around it, metres.
const FIGHT_MARGIN: f64 = 30.0;
const KEYS: &str =
    "Space pause · → step · [ ] speed · F fit · R restart · G swap gates · Tab settings · drag pan · wheel zoom";

/// The zoom factor for one mouse-wheel event.
#[expect(clippy::disallowed_methods, reason = "drawing only")]
fn wheel_zoom(unit: egui::MouseWheelUnit, dy: f32) -> f64 {
    let notches = match unit {
        egui::MouseWheelUnit::Point => f64::from(dy) / 50.0,
        egui::MouseWheelUnit::Line => f64::from(dy),
        egui::MouseWheelUnit::Page => f64::from(dy) * 4.0,
    };
    1.2f64.powf(notches)
}

fn build(o: &Options) -> Result<(Match, Segment), String> {
    let roster = |name: &str| {
        let r = council::fieldable()
            .into_iter()
            .find(|r| r.name == name)
            .ok_or(format!("no roster named {name:?}"))?;
        if reference::is_diagnostic(name) && !o.diagnostic {
            return Err(format!(
                "{name} is a diagnostic roster with no armed unit, not a competitive entry \
                 (ruleset v12 §3.1); watch it with --diagnostic"
            ));
        }
        Ok(r)
    };
    let m = Match {
        seed: o.seed,
        teams: vec![
            (1, o.gates[0], roster(&o.gate1)?),
            (2, o.gates[1], roster(&o.gate2)?),
        ],
        hits: Vec::new(),
        hold_fire: false,
        programs: o.programs.clone(),
        ticks: o.ticks,
        diagnostic: o.diagnostic,
    };
    let s = setup(&m, Shuffle::default()).map_err(|e| format!("setup refused: {e:?}"))?;
    Ok((m, s))
}

/// A screenshot in flight: 0 waiting, 1 saved, 2 failed.
type ShotFlag = Arc<AtomicU8>;

struct Unattended {
    shots: Vec<Shot>,
    next: usize,
    pending: Option<(ShotFlag, Instant)>,
    failed: bool,
}

struct App {
    options: Options,
    m: Match,
    segment: Segment,
    clock: Clock,
    view: Option<Viewport>,
    /// The view follows the window's size until the user pans or zooms.
    fitted: bool,
    settings: bool,
    /// Whether playback was paused before the settings opened.
    paused_before: bool,
    frames: u64,
    unattended: Option<Unattended>,
}

impl App {
    fn new(options: Options, m: Match, segment: Segment) -> Self {
        let mut clock = Clock::default();
        clock.set_speed(options.speed);
        clock.paused = options.paused;
        let unattended = options.unattended().then(|| {
            let mut shots = options.shots.clone();
            // In tick order; a shot at the end comes last.
            shots.sort_by_key(|s| s.at_tick.unwrap_or(u32::MAX));
            Unattended {
                shots,
                next: 0,
                pending: None,
                failed: false,
            }
        });
        Self {
            options,
            m,
            segment,
            clock,
            view: None,
            fitted: true,
            settings: false,
            paused_before: false,
            frames: 0,
            unattended,
        }
    }

    fn restart(&mut self) {
        if let Ok(s) = setup(&self.m, Shuffle::default()) {
            self.segment = s;
        }
    }

    /// Move each entrant with its program and roster. Swapping the program
    /// names alone would assign different random streams.
    fn swap_gates(&mut self) {
        let mut next = self.options.clone();
        next.gates.swap(0, 1);
        match build(&next) {
            Ok((m, segment)) => {
                self.options = next;
                self.m = m;
                self.segment = segment;
                self.fitted = true;
            }
            Err(e) => eprintln!("krobots: could not swap gates: {e}"),
        }
    }

    fn play(&mut self, ticks: u32) {
        for _ in 0..ticks {
            if self.segment.finished() {
                break;
            }
            self.segment.step();
        }
    }

    fn open_settings(&mut self, open: bool) {
        if open && !self.settings {
            self.paused_before = self.clock.paused;
            self.clock.pause();
        } else if !open && self.settings && !self.paused_before {
            self.clock.toggle_pause();
        }
        self.settings = open;
    }

    fn keys(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        use egui::Key;
        let pressed = |k: Key| ctx.input(|i| i.key_pressed(k));
        if pressed(Key::Tab) || pressed(Key::Escape) {
            self.open_settings(!self.settings);
        }
        if pressed(Key::Space) {
            if self.settings {
                self.open_settings(false);
            } else {
                self.clock.toggle_pause();
            }
        }
        if pressed(Key::ArrowRight) || pressed(Key::Period) {
            self.clock.single_step();
        }
        if pressed(Key::OpenBracket) || pressed(Key::Minus) {
            self.clock.slower();
        }
        if pressed(Key::CloseBracket) || pressed(Key::Equals) || pressed(Key::Plus) {
            self.clock.faster();
        }
        if pressed(Key::F) || pressed(Key::Home) {
            self.fitted = true;
        }
        if pressed(Key::R) {
            self.restart();
        }
        if pressed(Key::G) {
            self.swap_gates();
        }
    }

    /// Pan and zoom from the pointer over the field.
    fn pointer(&mut self, ui: &egui::Ui, response: &egui::Response, view: &mut Viewport) {
        if response.dragged() {
            let d = response.drag_delta();
            if d != egui::Vec2::ZERO {
                view.pan([f64::from(d.x), f64::from(d.y)]);
                self.fitted = false;
            }
        }
        let Some(at) = response.hover_pos() else {
            return;
        };
        let factor: f64 = ui.input(|i| {
            i.events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::MouseWheel { unit, delta, .. } => Some(wheel_zoom(*unit, delta.y)),
                    _ => None,
                })
                .product()
        });
        if factor != 1.0 {
            view.zoom_about([f64::from(at.x), f64::from(at.y)], factor);
            self.fitted = false;
        }
    }

    fn field_size(&self) -> [f64; 2] {
        let f = self.segment.field();
        [f.width, f.height]
    }

    /// The view a screenshot asks for, on this canvas.
    fn shot_view(&self, view: ShotView, canvas: Canvas) -> Viewport {
        let field = self.field_size();
        match view {
            ShotView::Fit => Viewport::fit(field, canvas),
            ShotView::Fight => match scene::latest_fight(&self.segment) {
                Some((a, b)) => Viewport::framing(field, canvas, a, b, FIGHT_MARGIN, 0.0),
                None => Viewport::fit(field, canvas),
            },
            ShotView::At(centre, scale) => {
                let mut v = Viewport::fit(field, canvas);
                v.centre = centre;
                v.scale = scale;
                v.on_canvas(canvas)
            }
        }
    }

    fn canvas(&mut self, ui: &mut egui::Ui) {
        let rect = ui.max_rect();
        let response = ui.allocate_rect(rect, egui::Sense::click_and_drag());
        let canvas = Canvas::new(
            [f64::from(rect.min.x), f64::from(rect.min.y)],
            [f64::from(rect.width()), f64::from(rect.height())],
        );
        let mut view = match self.view {
            Some(v) if !self.fitted => v.on_canvas(canvas),
            _ => Viewport::fit(self.field_size(), canvas),
        };
        if self.unattended.is_none() {
            self.pointer(ui, &response, &mut view);
        }
        if let Some(u) = &self.unattended {
            if let Some(shot) = u.shots.get(u.next) {
                if self.reached(shot) {
                    view = self.shot_view(shot.view, canvas);
                }
            }
        }
        self.view = Some(view);
        let painter = ui.painter_at(rect);
        for mark in scene::marks(&self.segment) {
            paint(&painter, &view, &mark);
        }
        self.overlay(&painter, rect);
    }

    fn reached(&self, shot: &Shot) -> bool {
        self.segment.finished() || shot.at_tick.is_some_and(|t| self.segment.tick() >= t)
    }

    /// The panels over the field: status at the top left, teams at the top
    /// right, the ending in the middle, and the keys at the bottom.
    fn overlay(&self, painter: &egui::Painter, rect: egui::Rect) {
        let s = &self.segment;
        let mut status = vec![
            (
                format!("Crossroads · seed {}", self.m.seed),
                palette::SECONDARY_TEXT,
                13.0,
            ),
            (
                format!("tick {} / {}", s.tick(), s.tick_limit()),
                Color32::from_gray(225),
                16.0,
            ),
        ];
        let speed = speed_label(self.clock.speed());
        let state = if s.finished() {
            "ended".to_string()
        } else if self.clock.paused {
            format!("{speed} · paused")
        } else {
            speed
        };
        status.push((state, palette::SECONDARY_TEXT, 13.0));
        if !s.scored() {
            status.push(("unscored".into(), palette::SECONDARY_TEXT, 13.0));
        }
        panel(
            painter,
            rect.left_top() + egui::vec2(10.0, 44.0),
            egui::Align2::LEFT_TOP,
            &status,
            None,
        );

        let mut rows = Vec::new();
        let mut swatches = Vec::new();
        for t in scene::team_lines(s) {
            swatches.push((rows.len(), t.colour));
            rows.push((
                format!("{}  {}  ·  gate {}", t.roster, t.raw, t.gate),
                Color32::from_gray(235),
                16.0,
            ));
            rows.push((
                format!(
                    "{} · active {} · stunned {} · disabled {} · waiting {}",
                    t.program, t.active, t.stunned, t.disabled, t.waiting
                ),
                palette::SECONDARY_TEXT,
                12.5,
            ));
        }
        panel(
            painter,
            rect.right_top() + egui::vec2(-10.0, 10.0),
            egui::Align2::RIGHT_TOP,
            &rows,
            Some(&swatches),
        );

        if let Some(line) = scene::ending_line(s) {
            let mut rows = vec![(line, Color32::from_gray(235), 16.0)];
            for t in scene::team_lines(s) {
                rows.push((
                    format!("gate {} · {}: {}", t.gate, t.roster, t.raw),
                    t.colour,
                    15.0,
                ));
            }
            if self.unattended.is_none() {
                rows.push((
                    "G  ·  Play the other side".into(),
                    palette::SECONDARY_TEXT,
                    13.0,
                ));
            }
            panel(
                painter,
                rect.center_top() + egui::vec2(0.0, 80.0),
                egui::Align2::CENTER_TOP,
                &rows,
                None,
            );
        }

        if self.unattended.is_none() {
            painter.text(
                rect.left_bottom() + egui::vec2(10.0, -8.0),
                egui::Align2::LEFT_BOTTOM,
                KEYS,
                FontId::proportional(12.0),
                palette::faded(palette::SECONDARY_TEXT, 0.7),
            );
        }
    }

    fn settings_window(&mut self, ctx: &egui::Context) {
        let mut open = true;
        let mut fit = false;
        let mut restart = false;
        let mut swap = false;
        egui::Window::new("settings")
            .title_bar(false)
            .resizable(false)
            .anchor(egui::Align2::LEFT_TOP, [10.0, 10.0])
            .show(ctx, |ui| {
                ui.heading("Settings");
                ui.label(
                    egui::RichText::new(format!(
                        "{} ({}) v {} ({}) · seed {}",
                        self.options.gate1,
                        self.options.programs[0].name(),
                        self.options.gate2,
                        self.options.programs[1].name(),
                        self.m.seed
                    ))
                    .color(palette::SECONDARY_TEXT),
                );
                ui.horizontal(|ui| {
                    ui.label("speed");
                    for (i, s) in playback::SPEEDS.iter().enumerate() {
                        ui.selectable_value(&mut self.clock.speed, i, speed_label(*s));
                    }
                });
                ui.separator();
                ui.horizontal(|ui| {
                    open = !ui.button("Close").on_hover_text("Tab or Esc").clicked();
                    fit = ui.button("Fit field").on_hover_text("F").clicked();
                    restart = ui.button("Restart").on_hover_text("R").clicked();
                    swap = ui
                        .button("Swap gates")
                        .on_hover_text("G · Restart on the other side")
                        .clicked();
                });
                ui.label(egui::RichText::new(KEYS).weak().small());
            });
        if fit {
            self.fitted = true;
        }
        if restart {
            self.restart();
        }
        if swap {
            self.swap_gates();
            open = false;
        }
        if !open {
            self.open_settings(false);
        }
    }

    /// The unattended run: play to each shot, save it, and close after the
    /// last.
    fn unattended_frame(&mut self, ctx: &egui::Context) {
        let frames = self.frames;
        let Some(u) = &mut self.unattended else {
            return;
        };
        if let Some((flag, since)) = &u.pending {
            match flag.load(Ordering::Acquire) {
                0 if since.elapsed() < SHOT_TIMEOUT => return,
                0 => {
                    eprintln!("krobots: a screenshot did not arrive in {SHOT_TIMEOUT:?}");
                    u.failed = true;
                    u.next += 1;
                }
                1 => u.next += 1,
                _ => {
                    u.failed = true;
                    u.next += 1;
                }
            }
            u.pending = None;
        }
        let Some(shot) = u.shots.get(u.next).cloned() else {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        };
        if self.reached(&shot) {
            if frames < SETTLE_FRAMES {
                return;
            }
            if shot.at_tick.is_some_and(|t| t > self.segment.tick()) {
                eprintln!(
                    "krobots: the segment ended after {} ticks, before tick {}; shooting the end",
                    self.segment.tick(),
                    shot.at_tick.unwrap_or_default()
                );
            }
            let flag: ShotFlag = Arc::new(AtomicU8::new(0));
            let (done, file, tick) = (flag.clone(), shot.file.clone(), self.segment.tick());
            ctx.request_screenshot(move |image| {
                let ok = match save(&file, &image) {
                    Ok(()) => {
                        println!(
                            "krobots: saved {}x{} frame after tick {} to {}",
                            image.width(),
                            image.height(),
                            tick,
                            file.display()
                        );
                        true
                    }
                    Err(e) => {
                        eprintln!("krobots: could not save {}: {e}", file.display());
                        false
                    }
                };
                done.store(if ok { 1 } else { 2 }, Ordering::Release);
            });
            if let Some(u) = &mut self.unattended {
                u.pending = Some((flag, Instant::now()));
            }
        } else {
            let to = shot.at_tick.unwrap_or(u32::MAX);
            let n = to
                .saturating_sub(self.segment.tick())
                .min(SHOT_TICKS_A_FRAME);
            self.play(n.max(1));
        }
    }
}

/// A panel of text lines over the field, anchored at `at`; `swatches`
/// puts a team-colour dot before the given rows.
#[expect(clippy::disallowed_methods, reason = "drawing only")]
fn panel(
    painter: &egui::Painter,
    at: Pos2,
    align: egui::Align2,
    rows: &[(String, Color32, f32)],
    swatches: Option<&[(usize, Color32)]>,
) {
    let pad = 8.0;
    let dot = if swatches.is_some() { 16.0 } else { 0.0 };
    let galleys: Vec<_> = rows
        .iter()
        .map(|(text, colour, size)| {
            painter.layout_no_wrap(text.clone(), FontId::proportional(*size), *colour)
        })
        .collect();
    let width = galleys.iter().map(|g| g.size().x).fold(0.0, f32::max) + dot;
    let height: f32 = galleys.iter().map(|g| g.size().y + 2.0).sum();
    let size = egui::vec2(width + 2.0 * pad, height + 2.0 * pad);
    let rect = align.anchor_size(at, size);
    painter.rect_filled(rect, 6.0, palette::panel());
    let mut y = rect.min.y + pad;
    for (i, g) in galleys.into_iter().enumerate() {
        let h = g.size().y;
        if let Some(c) = swatches.and_then(|s| s.iter().find(|(r, _)| *r == i).map(|x| x.1)) {
            painter.circle_filled(Pos2::new(rect.min.x + pad + 5.0, y + h / 2.0), 5.0, c);
        }
        painter.galley(Pos2::new(rect.min.x + pad + dot, y), g, Color32::WHITE);
        y += h + 2.0;
    }
}

fn pos(view: &Viewport, p: [f64; 2]) -> Pos2 {
    let s = view.to_screen(p);
    Pos2::new(s[0] as f32, s[1] as f32)
}

fn size(view: &Viewport, e: Extent) -> f32 {
    e.on(view) as f32
}

fn stroke(view: &Viewport, pen: Pen) -> Stroke {
    Stroke::new(size(view, pen.width), pen.colour)
}

/// Draws one mark.
#[expect(clippy::disallowed_methods, reason = "drawing only")]
fn paint(painter: &egui::Painter, view: &Viewport, mark: &Mark) {
    match mark {
        Mark::Disc {
            centre,
            radius,
            fill,
            edge,
        } => {
            let (c, r) = (pos(view, *centre), size(view, *radius));
            painter.circle_filled(c, r, *fill);
            if let Some(e) = edge {
                painter.circle_stroke(c, r, stroke(view, *e));
            }
        }
        Mark::Ring {
            centre,
            radius,
            pen,
        } => {
            painter.circle_stroke(pos(view, *centre), size(view, *radius), stroke(view, *pen));
        }
        Mark::Line { from, to, pen } => {
            painter.line_segment([pos(view, *from), pos(view, *to)], stroke(view, *pen));
        }
        Mark::Polygon { points, fill, edge } => {
            let points: Vec<Pos2> = points.iter().map(|p| pos(view, *p)).collect();
            painter.add(egui::Shape::convex_polygon(
                points,
                *fill,
                stroke(view, *edge),
            ));
        }
        Mark::Arc {
            centre,
            radius,
            start,
            sweep,
            pen,
        } => {
            let (c, r) = (pos(view, *centre), size(view, *radius));
            let n = ((sweep.abs() / std::f64::consts::TAU) * 32.0)
                .ceil()
                .max(1.0) as usize;
            let points: Vec<Pos2> = (0..=n)
                .map(|k| {
                    let a = start + sweep * k as f64 / n as f64;
                    c + egui::vec2(a.cos() as f32, a.sin() as f32) * r
                })
                .collect();
            if *sweep > 0.0 {
                painter.add(egui::Shape::line(points, stroke(view, *pen)));
            }
        }
        Mark::Cross { centre, half, pen } => {
            let (c, h) = (pos(view, *centre), size(view, *half));
            let s = stroke(view, *pen);
            painter.line_segment([c + egui::vec2(-h, -h), c + egui::vec2(h, h)], s);
            painter.line_segment([c + egui::vec2(-h, h), c + egui::vec2(h, -h)], s);
        }
    }
}

fn save(path: &Path, image: &egui::ColorImage) -> std::io::Result<()> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)?;
    }
    let rgb: Vec<u8> = image
        .pixels()
        .iter()
        .flat_map(|p| [p.r(), p.g(), p.b()])
        .collect();
    let mut file = std::io::BufWriter::new(std::fs::File::create(path)?);
    png::write_rgb(&mut file, image.width() as u32, image.height() as u32, &rgb)
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.frames += 1;
        if self.unattended.is_some() {
            self.unattended_frame(&ctx);
        } else {
            self.keys(&ctx);
            let dt = ctx.input(|i| i.stable_dt);
            // A long frame counts as a tenth of a second.
            let dt = if dt < 0.1 { dt } else { 0.1 };
            let ticks = self.clock.ticks_for(f64::from(dt));
            self.play(ticks);
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(palette::BACKGROUND))
            .show(ui, |ui| self.canvas(ui));
        if self.unattended.is_none() {
            if self.settings {
                self.settings_window(&ctx);
            } else {
                let open = egui::Area::new(egui::Id::unique("open settings"))
                    .anchor(egui::Align2::LEFT_TOP, [10.0, 10.0])
                    .show(&ctx, |ui| {
                        ui.button(egui::RichText::new("Settings").weak())
                            .on_hover_text(KEYS)
                            .clicked()
                    })
                    .inner;
                if open {
                    self.open_settings(true);
                }
            }
        }
        ctx.request_repaint();
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let options = match options::parse(&args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("krobots: {e}\n\n{}", options::USAGE);
            return ExitCode::FAILURE;
        }
    };
    if options.help {
        println!("{}", options::USAGE);
        let names: Vec<String> = council::fieldable()
            .into_iter()
            .map(|r| {
                if reference::is_diagnostic(&r.name) {
                    format!("{} (diagnostic only: needs --diagnostic)", r.name)
                } else {
                    r.name
                }
            })
            .collect();
        println!(
            "\nrosters: {}\nprograms: {}",
            names.join(", "),
            Program::names()
        );
        return ExitCode::SUCCESS;
    }
    let (m, segment) = match build(&options) {
        Ok(x) => x,
        Err(e) => {
            eprintln!("krobots: {e}");
            return ExitCode::FAILURE;
        }
    };
    let native = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("krobots")
            .with_inner_size(options.size),
        ..Default::default()
    };
    let failed = Arc::new(AtomicU8::new(0));
    let report = failed.clone();
    let result = eframe::run_native(
        "krobots",
        native,
        Box::new(move |cc| {
            let render = cc
                .wgpu_render_state
                .as_ref()
                .ok_or("krobots needs the wgpu renderer")?;
            let info = render.adapter.get_info();
            println!(
                "krobots: drawing on {} ({:?}, {:?})",
                info.name, info.backend, info.device_type
            );
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(Watch {
                app: App::new(options, m, segment),
                failed: report,
            }))
        }),
    );
    match result {
        Ok(()) if failed.load(Ordering::Acquire) == 0 => ExitCode::SUCCESS,
        Ok(()) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("krobots: {e}");
            ExitCode::FAILURE
        }
    }
}

/// The app, reporting a failed unattended run to `main` when it closes.
struct Watch {
    app: App,
    failed: Arc<AtomicU8>,
}

impl eframe::App for Watch {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.app.ui(ui, frame);
        if self.app.unattended.as_ref().is_some_and(|u| u.failed) {
            self.failed.store(1, Ordering::Release);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wheel_notch_zooms_by_a_fifth_either_way() {
        assert!((wheel_zoom(egui::MouseWheelUnit::Line, 1.0) - 1.2).abs() < 1e-12);
        assert!((wheel_zoom(egui::MouseWheelUnit::Line, -1.0) - 1.0 / 1.2).abs() < 1e-12);
        assert!((wheel_zoom(egui::MouseWheelUnit::Point, 50.0) - 1.2).abs() < 1e-12);
        assert_eq!(wheel_zoom(egui::MouseWheelUnit::Point, 0.0), 1.0);
    }

    /// Compare the viewer directly with both legs recorded by the evaluator
    /// at council-freeze-01. Reversing the program list changes the seeds.
    #[test]
    fn both_sides_of_the_featured_rounds_match_the_frozen_run() {
        for (seed, gates, hashes) in [
            (
                "1119",
                "1-2",
                [0x0883_b4c5_5988_bf12, 0x043d_e748_d37a_bfeb],
            ),
            (
                "1117",
                "2-3",
                [0x2cad_9b9b_1c95_83f5, 0x49e0_c553_ddbc_35e9],
            ),
        ] {
            let args = [
                "--seed",
                seed,
                "--gates",
                gates,
                "--program1",
                "longwatch",
                "--gate1",
                "Longwatch",
                "--program2",
                "switchback",
                "--gate2",
                "Switchback",
            ];
            let o = options::parse(&args.map(String::from)).unwrap();
            let original = o.gates;
            let (m, s) = build(&o).unwrap();
            let mut app = App::new(o, m, s);
            for expected in hashes {
                app.play(app.segment.tick_limit());
                assert!(app.segment.finished());
                assert_eq!(
                    app.segment.state_hash(),
                    expected,
                    "{seed} {:?}",
                    app.options.gates
                );
                app.swap_gates();
                assert_eq!(app.segment.tick(), 0);
            }
            assert_eq!(app.options.gates, original);
        }
    }

    #[test]
    fn the_viewer_plays_the_segment_krobots_run_plays() {
        // Watching changes nothing: the same options give the same final
        // state as krobots-run's headless play (the replay tests pin its
        // hashes), drawing every frame along the way.
        let o =
            options::parse(&["--seed".into(), "7".into(), "--ticks".into(), "600".into()]).unwrap();
        let (_, mut watched) = build(&o).unwrap();
        while !watched.finished() {
            watched.step();
            let _ = scene::marks(&watched);
            let _ = scene::team_lines(&watched);
            let _ = scene::latest_fight(&watched);
        }
        // Written out here, not taken from `build`: a fault in how the
        // window makes its match would otherwise be on both sides.
        let expected = Match {
            seed: 7,
            teams: vec![
                (1, 1, reference::balanced()),
                (2, 2, reference::scout_net()),
            ],
            hits: Vec::new(),
            hold_fire: false,
            programs: vec![Program::Wanderer, Program::Hunter],
            ticks: Some(600),
            diagnostic: false,
        };
        let headless = krobots_run::play(&expected, Shuffle::default()).unwrap();
        assert_eq!(watched.state_hash(), headless.state_hash());
    }

    #[test]
    fn settings_pause_and_restore() {
        let o = Options::default();
        let (m, s) = build(&o).unwrap();
        let mut app = App::new(o, m, s);
        assert!(!app.clock.paused);
        app.open_settings(true);
        assert!(app.clock.paused && app.settings);
        app.open_settings(false);
        assert!(!app.clock.paused && !app.settings);
        app.clock.toggle_pause();
        app.open_settings(true);
        app.open_settings(false);
        assert!(app.clock.paused, "stays paused if it was");
    }
}
