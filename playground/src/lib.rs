use std::collections::HashMap;

use bitrix_ui::*;
use eframe::egui::{self, Align2, Color32, Rect, pos2, vec2};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Gallery(eframe::WebRunner);

/// `report` receives a property name and its new value when a component changes it.
#[wasm_bindgen]
pub async fn start(
    canvas: web_sys::HtmlCanvasElement,
    report: js_sys::Function,
) -> Result<Gallery, JsValue> {
    let runner = eframe::WebRunner::new();
    runner
        .start(
            canvas,
            Default::default(),
            Box::new(|cc| {
                fonts(&cc.egui_ctx);
                Ok(Box::new(Demo::new(cc.egui_ctx.clone(), report)))
            }),
        )
        .await?;
    Ok(Gallery(runner))
}

#[wasm_bindgen]
impl Gallery {
    /// Open a component or an example and reset its state.
    pub fn show(&self, page: &str) {
        if let Some(mut app) = self.0.app_mut::<Demo>() {
            *app = Demo {
                page: page.into(),
                ..Demo::new(app.ctx.clone(), app.report.clone())
            };
            app.ctx.request_repaint();
        }
    }

    pub fn set(&self, name: &str, value: &str) {
        if let Some(mut app) = self.0.app_mut::<Demo>() {
            app.props.insert(name.into(), value.into());
            app.ctx.request_repaint();
        }
    }

    pub fn theme(&self, accent: u32, speed: f32, face: &str, pack: &str, ease: &str) {
        if let Some(app) = self.0.app_mut::<Demo>() {
            let [_, r, g, b] = accent.to_be_bytes();
            let mut t = Theme {
                text: Color32::from_rgb(r, g, b),
                ..Default::default()
            };
            t.secondary.ink = Some(TEXT);
            t.family = match face {
                "Manrope" => Typeface::Manrope,
                "Onest" => Typeface::Onest,
                "Mono" => Typeface::Mono,
                _ => Typeface::Geist,
            }
            .family();
            match pack {
                "Tabler" => IconSet::Tabler,
                "Phosphor" => IconSet::Phosphor,
                _ => IconSet::Bitrix,
            }
            .install(&app.ctx);
            let curve = match ease {
                "Smooth" => Easing::Smooth,
                "EaseOut" => Easing::EaseOut,
                "EaseIn" => Easing::EaseIn,
                _ => Easing::Linear,
            };
            Effects {
                hover: curve,
                toggle: curve,
                progress: curve,
                ..Default::default()
            }
            .install(&app.ctx);
            t.motion = t.motion.speed(speed);
            t.install(&app.ctx);
        }
    }
}

struct Demo {
    ctx: egui::Context,
    report: js_sys::Function,
    page: String,
    props: HashMap<String, String>,
    qr: Option<Qr>,
    // State of the example screens.
    enabled: bool,
    notify: bool,
    mode: bool,
    lang: usize,
    message: String,
    pin: String,
    stage: usize,
    part: f32,
    playing: bool,
}

impl Demo {
    fn new(ctx: egui::Context, report: js_sys::Function) -> Self {
        Self {
            ctx,
            report,
            page: String::new(),
            props: HashMap::new(),
            qr: None,
            enabled: true,
            notify: false,
            mode: false,
            lang: 0,
            message: String::new(),
            pin: "427".into(),
            stage: 0,
            part: 0.64,
            playing: false,
        }
    }

    fn get(&self, name: &str) -> String {
        self.props.get(name).cloned().unwrap_or_default()
    }

    fn num(&self, name: &str) -> f32 {
        self.get(name).parse().unwrap_or(0.0)
    }

    fn on(&self, name: &str) -> bool {
        self.get(name) == "true"
    }

    fn report(&mut self, name: &str, value: impl ToString) {
        let value = value.to_string();
        let _ = self
            .report
            .call2(&JsValue::NULL, &name.into(), &value.as_str().into());
        self.props.insert(name.into(), value);
    }

    fn color(&self, ui: &egui::Ui) -> Color32 {
        let t = Theme::current(ui.ctx());
        match self.get("color").as_str() {
            "Muted" => t.muted,
            "Error" => t.error,
            _ => t.text,
        }
    }

    fn icon(&self) -> Icon {
        match self.get("icon").as_str() {
            "P2p" => Icon::P2p,
            "Lan" => Icon::Lan,
            "Torrent" => Icon::Torrent,
            "Tor" => Icon::Tor,
            "Ngrok" => Icon::Ngrok,
            "Plus" => Icon::Plus,
            "Close" => Icon::Close,
            "Minimize" => Icon::Minimize,
            "Settings" => Icon::Settings,
            "Copy" => Icon::Copy,
            "Check" => Icon::Check,
            "Back" => Icon::Back,
            "Image" => Icon::Image,
            "Paste" => Icon::Paste,
            "People" => Icon::People,
            "Lock" => Icon::Lock,
            _ => Icon::Folder,
        }
    }

    /// One widget in the middle of a 440 x 504 canvas, drawn from the page's properties.
    fn component(&mut self, ui: &mut egui::Ui) {
        let p = ui.painter().clone();
        let mid = pos2(220.0, 252.0);
        let label = self.get("label");
        let area = Rect::from_center_size(mid, vec2(self.num("width"), self.num("height")));
        let control = Control::new(&self.page, area)
            .enabled(!self.on("disabled"))
            .style(ControlStyle {
                radius: self.num("radius") as u8,
                size: self.num("size"),
                ..Default::default()
            });
        let side = self.num("side");
        let panel = Rect::from_center_size(mid, vec2(side, side));
        match self.page.as_str() {
            "checkbox" => {
                let mut value = self.on("on");
                if control.checkbox(ui, &label, &mut value).changed() {
                    self.report("on", value);
                }
            }
            "radio" => {
                let mut at = self.num("selected") as usize;
                for (i, name) in ["Private", "Team", "Anyone"].iter().enumerate() {
                    let r = Rect::from_center_size(
                        mid + vec2(0.0, (i as f32 - 1.0) * 44.0),
                        vec2(area.width(), 36.0),
                    );
                    if Control::new(("visibility", i), r)
                        .enabled(!self.on("disabled"))
                        .radio(ui, name, &mut at, i)
                        .changed()
                    {
                        self.report("selected", at);
                    }
                }
            }
            "tabs" => {
                let mut at = self.num("selected") as usize;
                if control.tabs(ui, &["Files", "People", "Activity"], &mut at) {
                    self.report("selected", at);
                }
            }
            "text-field" => {
                let mut value = self.get("value");
                if control
                    .text_field(ui, &label, &mut value, self.on("mask"))
                    .changed()
                {
                    self.report("value", value);
                }
            }
            "slider" => {
                let mut value = self.num("value");
                if control
                    .slider(ui, &label, &mut value, 0.0..=100.0, 1.0)
                    .changed()
                {
                    self.report("value", value.round());
                }
            }
            "badge" => control.badge(ui, &label),
            "bar" => control.progress_bar(ui, self.num("value") / 100.0),
            "spinner" => Control::new("spinner", panel).spinner(ui),

            "button" => {
                let kind = match self.get("kind").as_str() {
                    "Alt" => Kind::Alt,
                    "Off" => Kind::Off,
                    _ => Kind::Main,
                };
                let style = ButtonStyle {
                    radius: Some(self.num("radius") as u8),
                    size: Some(self.num("size")),
                    weight: Some(self.num("weight")),
                    ..Default::default()
                };
                if styled_button(ui, area, &label, kind, &style) {
                    self.report("event", "Clicked");
                }
            }
            "icon-button" => {
                let t = Theme::current(ui.ctx());
                let fill = match self.get("fill").as_str() {
                    "Background" => t.background,
                    _ => t.surface,
                };
                let side = self.num("size");
                let r = Rect::from_center_size(mid, vec2(side, side));
                if icon_button(ui, r, self.icon(), &label, fill, t.text) {
                    self.report("event", "Clicked");
                }
            }
            "switch" => {
                let mut on = self.on("on");
                if switch_in(
                    ui,
                    "notify",
                    area,
                    &mut on,
                    "Notifications",
                    SwitchStyle {
                        radius: self.num("radius") as u8,
                        knob_radius: self.num("knob") as u8,
                        padding: self.num("pad"),
                        ..Default::default()
                    },
                )
                .changed()
                {
                    self.report("on", on);
                }
            }
            "choice" => {
                let (a, b, w) = (self.get("left"), self.get("right"), self.num("option"));
                let mut right = self.on("on");
                let at = mid + vec2(w + 3.0, 0.0);
                if choice(ui, at, &mut right, "Access", [&a, &b], [w, w]) {
                    self.report("on", right);
                }
            }
            "dropdown" => {
                let all = self.get("options");
                let list: Vec<_> = all.split(',').map(str::trim).collect();
                let mut at = (self.num("selected") as usize).min(list.len() - 1);
                let r = area.translate(vec2(0.0, -132.0));
                if (DropdownStyle {
                    max_rows: self.num("limit") as usize,
                    row_height: self.num("rowHeight"),
                    ..Default::default()
                })
                .show(ui, "demo", r, "Language", &list, &mut at)
                {
                    self.report("selected", at);
                }
            }
            "text" => {
                text(&label)
                    .size(self.num("size"))
                    .weight(self.num("weight"))
                    .color(self.color(ui))
                    .width(self.num("width"))
                    .rows(self.num("rows") as usize)
                    .at(&p, mid, Align2::CENTER_CENTER);
            }
            "icon" => icon(&p, self.icon(), mid, self.num("size"), self.color(ui)),
            "surface" => row(ui, area),
            "mark" => {
                let side = self.num("size");
                mark(&p, Rect::from_center_size(mid, vec2(side, side)));
            }
            "scrollbar" => {
                let place = egui::UiBuilder::new().max_rect(area);
                let mut child = ui.new_child(place);
                scroll_style(&mut child);
                egui::ScrollArea::vertical().show(&mut child, |ui| {
                    for i in 1..=self.num("rows") as usize {
                        let size = vec2(ui.available_width(), 52.0);
                        let (r, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                        text(&format!("Item {i}")).at(
                            ui.painter(),
                            r.left_center(),
                            Align2::LEFT_CENTER,
                        );
                    }
                });
            }
            "pin-cells" => {
                let old = self.get("digits");
                let mut pin = old.clone();
                type_digits(ui, &mut pin, self.num("count") as usize);
                if pin != old {
                    self.report("digits", &pin);
                }
                PinStyle {
                    count: self.num("count") as usize,
                    mask: self.on("mask").then_some('•'),
                    gap: self.num("gap"),
                    ..Default::default()
                }
                .paint(&p, area, &pin, self.on("active"));
            }
            "qr-code" => {
                let link = self.get("link");
                if !self.qr.as_ref().is_some_and(|q| q.is_for(&link)) {
                    self.qr = Qr::new(&link);
                }
                match &self.qr {
                    Some(qr) => qr.paint(&p, panel),
                    None => {
                        text("This text does not fit in a QR code").at(
                            &p,
                            mid,
                            Align2::CENTER_CENTER,
                        );
                    }
                }
            }
            "progress" => {
                if self.on("play") {
                    self.part += ui.input(|i| i.stable_dt).min(0.1) * 0.14;
                    if self.part > 1.08 {
                        self.part = 0.0;
                    }
                    let now = (self.part.min(1.0) * 100.0).floor();
                    if now != self.num("value") {
                        self.report("value", now);
                    }
                    ui.ctx().request_repaint();
                } else {
                    self.part = self.num("value") / 100.0;
                }
                progress_in(ui, "demo", panel, self.part);
            }
            "waiting" => waiting_in(ui, panel, &label),
            "done" => done_in(ui, panel, &label),
            "failed" => failed_in(ui, panel, &label, &self.get("message")),
            _ => {}
        }
    }

    fn example(&mut self, ui: &mut egui::Ui) {
        let p = ui.painter();
        let theme = Theme::current(ui.ctx());
        let ink = theme.text;
        let title = |s: &str| label(ui, 24., 40., s, 25., 600., TEXT);
        let sub = |s: &str| label(ui, 24., 76., s, 15., 400., MUTED);
        let btn = |y, s: &str, kind| button(ui, rect(X, y, FULL, 54.), s, kind);
        match self.page.as_str() {
            "settings" => {
                title("Transfer settings");
                sub("Choose how you receive files.");
                icon(p, Icon::Settings, pos2(396., 41.), 26., ink);
                for (y, ic, s, v) in [
                    (143., Icon::Lock, "Require PIN", &mut self.enabled),
                    (213., Icon::Folder, "Auto-save files", &mut self.notify),
                ] {
                    icon(p, ic, pos2(38., y), 22., MUTED);
                    label(ui, 66., y, s, 16., 500., TEXT);
                    switch(ui, pos2(413., y), v, s);
                }
                for y in [178., 248., 318.] {
                    p.line_segment([pos2(24., y), pos2(416., y)], (1., RAISED));
                }
                label(ui, 24., 283., "Access", 16., 500., TEXT);
                choice(
                    ui,
                    pos2(416., 283.),
                    &mut self.mode,
                    "Access",
                    ["Private", "Public"],
                    [88., 86.],
                );
                label(ui, 24., 360., "Language", 16., 500., TEXT);
                dropdown(
                    ui,
                    "lang",
                    rect(236., 338., 180., 44.),
                    "Language",
                    &["English", "Deutsch", "Polski"],
                    &mut self.lang,
                );
                if btn(450., "Save settings", Kind::Main) {
                    self.message = "Saved for this session".into()
                }
            }
            "pairing" => {
                title("Pairing code");
                sub("Type six digits or use the keypad.");
                type_digits(ui, &mut self.pin, 6);
                pin_cells(p, 127., &self.pin, true);
                for (j, s) in [
                    "1", "2", "3", "4", "5", "6", "7", "8", "9", "Clear", "0", "Delete",
                ]
                .into_iter()
                .enumerate()
                {
                    if button(
                        ui,
                        rect(
                            X + (j % 3) as f32 * 134.,
                            224. + (j / 3) as f32 * 64.,
                            124.,
                            53.,
                        ),
                        s,
                        Kind::Alt,
                    ) {
                        match s {
                            "Clear" => self.pin.clear(),
                            "Delete" => {
                                self.pin.pop();
                            }
                            _ if self.pin.len() < 6 => self.pin.push_str(s),
                            _ => {}
                        }
                    }
                }
                if self.pin.len() == 6 {
                    label(ui, 24., 513., "Code complete", 16., 500., ink)
                }
            }
            _ => {
                if self.stage == 0 && self.playing {
                    self.part = (self.part + ui.input(|i| i.stable_dt) * 0.14).min(1.);
                    if self.part >= 1. {
                        self.stage = 2;
                        self.playing = false
                    }
                    ui.ctx().request_repaint();
                }
                match self.stage {
                    0 => progress(ui, self.part),
                    1 => waiting(ui, "Waiting for a peer"),
                    2 => done(ui, "Transfer complete"),
                    _ => failed(
                        ui,
                        "Transfer failed",
                        "The connection was interrupted. Try again.",
                    ),
                }
                if dropdown(
                    ui,
                    "state",
                    rect(24., 476., 190., 52.),
                    "Transfer state",
                    &["Progress", "Waiting", "Complete", "Failed"],
                    &mut self.stage,
                ) {
                    self.playing = false;
                    if self.part >= 1. {
                        self.part = 0.64
                    }
                }
                if button(
                    ui,
                    rect(226., 476., 190., 52.),
                    if self.stage != 0 {
                        "Restart"
                    } else if self.playing {
                        "Pause"
                    } else {
                        "Play"
                    },
                    Kind::Main,
                ) {
                    if self.stage != 0 {
                        self.stage = 0;
                        self.part = 0.;
                        self.playing = true
                    } else {
                        self.playing = !self.playing
                    }
                }
            }
        }
        if self.page == "settings" {
            label(ui, 24., 530., &self.message, 15., 500., ink);
        }
    }
}

fn type_digits(ui: &egui::Ui, pin: &mut String, count: usize) {
    ui.input(|i| {
        for e in &i.events {
            match e {
                egui::Event::Text(s) => pin.extend(
                    s.chars()
                        .filter(char::is_ascii_digit)
                        .take(count.saturating_sub(pin.len())),
                ),
                egui::Event::Key {
                    key: egui::Key::Backspace,
                    pressed: true,
                    ..
                } => {
                    pin.pop();
                }
                _ => {}
            }
        }
    });
}

fn label(ui: &egui::Ui, x: f32, y: f32, s: &str, size: f32, weight: f32, c: Color32) {
    text(s)
        .size(size)
        .weight(weight)
        .color(c)
        .at(ui.painter(), pos2(x, y), Align2::LEFT_CENTER);
}

impl eframe::App for Demo {
    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(self)
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let zoom = ui.max_rect().width() * ui.ctx().zoom_factor() / W;
        if (zoom - ui.ctx().zoom_factor()).abs() > 0.012 {
            ui.ctx().set_zoom_factor(zoom);
        }
        ui.painter().rect_filled(ui.max_rect(), 0, BG);
        match self.page.as_str() {
            "settings" | "pairing" | "transfer" => self.example(ui),
            _ => self.component(ui),
        }
    }
}
