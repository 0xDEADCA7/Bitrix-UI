use bitrix_ui::*;
use eframe::egui::{self, Align2, Color32, pos2};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Gallery(eframe::WebRunner);

#[wasm_bindgen]
pub async fn start(canvas: web_sys::HtmlCanvasElement) -> Result<Gallery, JsValue> {
    let runner = eframe::WebRunner::new();
    runner
        .start(
            canvas,
            Default::default(),
            Box::new(|cc| {
                fonts(&cc.egui_ctx);
                Ok(Box::new(Demo::new(cc.egui_ctx.clone())))
            }),
        )
        .await?;
    Ok(Gallery(runner))
}

#[wasm_bindgen]
impl Gallery {
    #[allow(clippy::too_many_arguments)]
    pub fn configure(
        &self,
        page: u8,
        accent: u32,
        radius: u8,
        size: u8,
        motion: bool,
        mono: bool,
        reset: bool,
    ) {
        if let Some(mut app) = self.0.app_mut::<Demo>() {
            if reset {
                *app = Demo::new(app.ctx.clone());
            }
            let mut t = Theme::default();
            let color = Color32::from_rgb((accent >> 16) as u8, (accent >> 8) as u8, accent as u8);
            t.text = color;
            t.secondary.ink = Some(TEXT);
            t.primary.radius = Some(radius);
            t.primary.size = Some(size as f32);
            if mono {
                t.family = egui::FontFamily::Monospace;
            }
            if !motion {
                t.motion = Motion::OFF;
            }
            t.install(&app.ctx);
            app.page = page;
        }
    }
}

struct Demo {
    ctx: egui::Context,
    page: u8,
    enabled: bool,
    notify: bool,
    mode: bool,
    lang: usize,
    message: String,
    pin: String,
    qr: Qr,
    stage: usize,
    part: f32,
    playing: bool,
}
impl Demo {
    fn new(ctx: egui::Context) -> Self {
        Self {
            ctx,
            page: 0,
            enabled: true,
            notify: false,
            mode: false,
            lang: 0,
            message: String::new(),
            pin: "427".into(),
            qr: Qr::new("https://github.com/0xDEADCA7/Bitrix-UI").unwrap(),
            stage: 0,
            part: 0.64,
            playing: false,
        }
    }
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
        let p = ui.painter();
        p.rect_filled(ui.max_rect(), 0, BG);
        let theme = Theme::current(ui.ctx());
        let ink = theme.text;
        let title = |s: &str| label(ui, 24., 40., s, 25., 600., TEXT);
        let sub = |s: &str| label(ui, 24., 76., s, 15., 400., MUTED);
        let btn = |y, s: &str, kind| button(ui, rect(X, y, FULL, 54.), s, kind);
        match self.page {
            0 => {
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
            1 => {
                title("Buttons");
                sub("Click a button to test its action.");
                for (j, s, k) in [
                    (0, "Continue", Kind::Main),
                    (1, "Cancel", Kind::Alt),
                    (2, "Disabled", Kind::Off),
                ] {
                    if btn(127. + j as f32 * 68., s, k) {
                        self.message = format!("{s} clicked");
                    }
                }
                label(ui, 24., 378., "Icon buttons", 16., 500., TEXT);
                for (j, (ic, s)) in [
                    (Icon::Plus, "Add"),
                    (Icon::Folder, "Folder"),
                    (Icon::Copy, "Copy"),
                    (Icon::Lock, "Lock"),
                    (Icon::Check, "Confirm"),
                    (Icon::Close, "Close"),
                ]
                .into_iter()
                .enumerate()
                {
                    if icon_button(
                        ui,
                        rect(24. + j as f32 * 68., 412., 52., 52.),
                        ic,
                        s,
                        SURFACE,
                        ink,
                    ) {
                        self.message = format!("{s} clicked");
                    }
                }
            }
            2 => {
                title("Vector icons");
                sub("Select an icon to inspect its name.");
                for (i, (ic, s)) in [
                    (Icon::P2p, "P2p"),
                    (Icon::Lan, "Lan"),
                    (Icon::Torrent, "Torrent"),
                    (Icon::Tor, "Tor"),
                    (Icon::Ngrok, "Ngrok"),
                    (Icon::Plus, "Plus"),
                    (Icon::Close, "Close"),
                    (Icon::Minimize, "Minimize"),
                    (Icon::Settings, "Settings"),
                    (Icon::Copy, "Copy"),
                    (Icon::Check, "Check"),
                    (Icon::Back, "Back"),
                    (Icon::Image, "Image"),
                    (Icon::Paste, "Paste"),
                    (Icon::Folder, "Folder"),
                    (Icon::People, "People"),
                    (Icon::Lock, "Lock"),
                ]
                .into_iter()
                .enumerate()
                {
                    let r = rect(
                        24. + (i % 4) as f32 * 100.,
                        111. + (i / 4) as f32 * 79.,
                        91.,
                        68.,
                    );
                    if icon_button(
                        ui,
                        r,
                        ic,
                        s,
                        if self.message == s { RAISED } else { SURFACE },
                        ink,
                    ) {
                        self.message = s.into()
                    }
                }
            }
            3 => {
                title("Pairing code");
                sub("Type six digits or use the keypad.");
                ui.input(|i| {
                    for e in &i.events {
                        match e {
                            egui::Event::Text(s) => self.pin.extend(
                                s.chars()
                                    .filter(char::is_ascii_digit)
                                    .take(6 - self.pin.len()),
                            ),
                            egui::Event::Key {
                                key: egui::Key::Backspace,
                                pressed: true,
                                ..
                            } => {
                                self.pin.pop();
                            }
                            _ => {}
                        }
                    }
                });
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
            4 => {
                title("QR code");
                sub("Scan to open the Bitrix UI repository.");
                self.qr.paint(p, rect(48., 110., 344., 344.));
                if btn(478., "Open repository", Kind::Main) {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(
                        "https://github.com/0xDEADCA7/Bitrix-UI",
                    ))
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
        if self.page < 3 {
            label(ui, 24., 530., &self.message, 15., 500., ink);
        }
    }
}
