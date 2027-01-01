mod directory;
mod showcase;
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
                records: if page == "large-list" {
                    (0..10_000).collect()
                } else {
                    Vec::new()
                },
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

    /// Decoded by the browser. Textures are released on reset or navigation.
    pub fn photo(&self, width: u32, height: u32, rgba: &[u8]) {
        if let Some(mut app) = self.0.app_mut::<Demo>()
            && app.page == "avatar"
        {
            app.photo = if (1..=1024).contains(&width)
                && (1..=1024).contains(&height)
                && rgba.len() == (width * height * 4) as usize
            {
                let image = egui::ColorImage::from_rgba_unmultiplied(
                    [width as usize, height as usize],
                    rgba,
                );
                Some(
                    app.ctx
                        .load_texture("avatar-preview", image, egui::TextureOptions::LINEAR),
                )
            } else {
                None
            };
            app.ctx.request_repaint();
        }
    }

    pub fn theme(
        &self,
        accent: u32,
        speed: f32,
        face: &str,
        pack: &str,
        ease: &str,
        colorful: bool,
    ) {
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
            (if colorful {
                DetailPalette::Colorful
            } else {
                DetailPalette::Bitrix
            })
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
    photo: Option<egui::TextureHandle>,
    directory: directory::Directory,
    showcase: showcase::Showcase,
    order: Sort<usize>,
    page_state: Page,
    records: Vec<usize>,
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
            photo: None,
            directory: Default::default(),
            showcase: Default::default(),
            order: Default::default(),
            page_state: Page::new(10),
            records: Vec::new(),
            enabled: true,
            notify: false,
            mode: false,
            lang: 0,
            message: String::new(),
            pin: String::new(),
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
            "avatar" => {
                let mut portrait = Avatar::new(&label)
                    .size(side)
                    .radius(self.num("radius") as u8);
                if self.on("face") {
                    portrait = portrait.illustration(self.num("seed") as u64);
                }
                portrait = match self.get("presence").as_str() {
                    "Online" => portrait.presence(Presence::Online),
                    "Away" => portrait.presence(Presence::Away),
                    "Busy" => portrait.presence(Presence::Busy),
                    "Offline" => portrait.presence(Presence::Offline),
                    _ => portrait,
                };
                if let Some(image) = &self.photo {
                    portrait = portrait.image(image);
                }
                ui.place(panel, portrait);
            }
            "avatar-group" => {
                let names = ["Ana", "Leo", "Eli", "Paul", "Ada", "Maya", "Luz", "Max"];
                let items = names
                    .iter()
                    .enumerate()
                    .map(|(i, name)| Avatar::new(name).illustration(i as u64))
                    .collect::<Vec<_>>();
                let group = AvatarGroup::new(&items)
                    .limit(self.num("limit") as usize)
                    .overlap(self.num("overlap") / 100.0)
                    .size(side);
                ui.place(Rect::from_center_size(mid, vec2(392., side)), group);
            }
            "identity" => {
                let avatar = Avatar::new(&label).presence(Presence::Online);
                ui.place(
                    area,
                    Identity::new(avatar, &self.get("detail")).height(area.height()),
                );
            }
            "favorite" => {
                let mut starred = self.on("on");
                if ui
                    .place(panel, Favorite::new("person", &label, &mut starred))
                    .changed()
                {
                    self.report("on", starred);
                }
            }
            "search" => {
                let mut value = self.get("value");
                let r = Rect::from_center_size(mid, vec2(area.width(), Tokens::current(ui).height));
                if ui
                    .place(r, Search::new("search", &mut value, &label))
                    .changed()
                {
                    self.report("value", value);
                }
            }
            "chip" => {
                let mut active = self.on("on");
                if ui
                    .place(
                        Rect::from_center_size(mid, vec2(360.0, 40.0)),
                        Chip::new("chip", &label, &mut active),
                    )
                    .changed()
                {
                    self.report("on", active);
                }
            }
            "sort" => {
                let rows = [
                    ("Maya", 32),
                    ("Theo", 15),
                    ("Ada", 32),
                    ("Leo", 24),
                    ("Niko", 61),
                    ("Elise", 42),
                ];
                let columns = [
                    Column::new(0, "Member").weight(2.0),
                    Column::new(1, "Files"),
                ];
                let table = Table::new("sample", &columns)
                    .height(320.0)
                    .row_height(44.0);
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));
                table.header(&mut child, &mut self.order);
                let visible = self.order.rows(
                    &rows,
                    |_| true,
                    |col, a, b| {
                        if *col == 0 {
                            a.0.cmp(b.0)
                        } else {
                            a.1.cmp(&b.1)
                        }
                    },
                );
                table.body(
                    &mut child,
                    &visible,
                    |row| row.0,
                    |ui, col, &&(name, n)| {
                        if *col == 0 {
                            ui.add(Identity::new(Avatar::new(name), "").height(44.0));
                        } else {
                            text(&n.to_string()).at(
                                ui.painter(),
                                ui.max_rect().left_center(),
                                Align2::LEFT_CENTER,
                            );
                        }
                    },
                );
            }
            "pagination" => {
                let total = self.num("total") as usize;
                self.page_state.resize(self.num("perPage") as usize, total);
                ui.place(
                    Rect::from_center_size(mid, vec2(area.width(), Tokens::current(ui).height)),
                    Pagination::new("pages", &mut self.page_state, total),
                );
            }
            "empty-state" => {
                ui.place(
                    area,
                    EmptyState::new(&label, &self.get("detail"))
                        .height(area.height())
                        .icon(self.icon()),
                );
            }
            "skeleton" => {
                ui.place(
                    area,
                    Skeleton::new(area.height()).radius(self.num("radius") as u8),
                );
            }
            "large-list" => {
                let n = self.num("rows") as usize;
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));
                VirtualList::new("log", area.height(), 42.0).show(
                    &mut child,
                    &self.records[..n.min(self.records.len())],
                    |id| *id,
                    |ui, id| {
                        let name = format!("Record {:05}", id + 1);
                        ui.add(
                            Identity::new(Avatar::new(&name).illustration(*id as u64), "")
                                .height(42.0),
                        );
                    },
                );
            }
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
                let items = [
                    Tab::new(0, "Files"),
                    Tab::new(1, "People"),
                    Tab::new(2, "Activity"),
                ];
                let tokens = Tokens {
                    height: area.height(),
                    font_size: self.num("size"),
                    radius: self.num("radius") as u8,
                    ..Tokens::current(ui)
                };
                let tabs = Tabs::new("demo-tabs", &items, &mut at)
                    .manual(self.on("manual"))
                    .variant(if self.on("segmented") {
                        TabVariant::Segmented
                    } else {
                        TabVariant::Underline
                    });
                let disabled = self.on("disabled");
                if tokens.scope(ui, |ui| {
                    if disabled {
                        ui.disable();
                    }
                    ui.place(area, tabs).changed()
                }) {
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
                        hit_padding: 8.0,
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
                .show_with_chevron(
                    ui,
                    "demo",
                    r,
                    "Language",
                    &list,
                    &mut at,
                    self.on("animate"),
                ) {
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
            _ => self.flow(ui, &label),
        }
    }

    /// A widget that takes its place in a column of the given width.
    fn flow(&mut self, ui: &mut egui::Ui, label: &str) {
        let before = self.num("value");
        let mut value = before;
        let props = showcase::Props {
            page: &self.page,
            label,
            width: self.num("width"),
            value: &mut value,
        };
        let event = self.showcase.show(ui, props);
        if value.round() != before.round() {
            self.report("value", value.round());
        }
        if let Some(event) = event {
            self.report("event", event);
        }
    }

    fn pin_demo(&mut self, ui: &mut egui::Ui) {
        let style = PinStyle {
            count: self.num("count") as usize,
            mask: self.on("mask").then_some('•'),
            ..Default::default()
        };
        let keys = KeypadStyle {
            radius: self.num("radius") as u8,
            gap: self.num("gap"),
            digit_size: self.num("size"),
            ..Default::default()
        };
        let busy = self.on("busy");
        let labels = PinLabels::default();
        let top = match self.page.as_str() {
            "pin-input" => 223.,
            "numeric-keypad" => 252. - keys.height() / 2.,
            _ => 0.,
        };
        let mut child =
            ui.new_child(egui::UiBuilder::new().max_rect(rect(X, top, FULL, 628. - top)));
        let result = match self.page.as_str() {
            "numeric-keypad" => {
                let keys = NumericKeypad::new("numbers")
                    .style(keys)
                    .busy(busy)
                    .show(&mut child);
                if let Some(action) = keys.action {
                    self.report(
                        "event",
                        match action {
                            KeypadAction::Cancel => labels.cancel,
                            KeypadAction::Backspace => labels.backspace,
                            KeypadAction::Digit(_) => "Digit",
                        },
                    );
                }
                return;
            }
            "pin-input" => PinInput::new("code", &mut self.pin)
                .style(style)
                .autofocus(true)
                .show(&mut child),
            "pairing" => PinPad::new("pairing", &mut self.pin).show(&mut child),
            _ => {
                let title = self.get("title");
                let hint = self.get("hint");
                let cancel = self.get("cancel");
                let error = self.on("error").then_some("Wrong PIN code");
                let spacing = self.num("spacing");
                PinPad::new("code", &mut self.pin)
                    .labels(PinLabels {
                        title: &title,
                        hint: &hint,
                        cancel: &cancel,
                        ..labels
                    })
                    .input_style(style)
                    .keypad_style(keys)
                    .spacing(spacing)
                    .busy(busy)
                    .error(error)
                    .show(&mut child)
            }
        };
        // The gallery shows a single editor. Refocus it after a page switch,
        // when the previous page's widget may still own focus for one frame.
        if !busy && ui.memory(|m| m.focused().is_none()) {
            result.response.request_focus();
            self.ctx.request_repaint();
        }
        if result.cancelled {
            self.pin.clear();
            self.ctx.request_repaint();
            self.report("event", "Input canceled");
        } else if result.completed {
            self.report("event", "Code entered");
        } else if result.response.changed() {
            self.report("event", "");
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
        let actual = ui.max_rect().width() * ui.ctx().zoom_factor();
        let zoom = if self.page == "directory" {
            (actual / 320.0).min(1.0)
        } else {
            actual / W
        };
        if (zoom - ui.ctx().zoom_factor()).abs() > 0.012 {
            ui.ctx().set_zoom_factor(zoom);
        }
        ui.painter().rect_filled(ui.max_rect(), 0, BG);
        match self.page.as_str() {
            "directory" => {
                let (style, compact, loading) =
                    (self.get("portrait"), self.on("compact"), self.on("loading"));
                self.directory.show(ui, &style, compact, loading);
            }
            "pairing" | "pin-pad" | "pin-input" | "numeric-keypad" => self.pin_demo(ui),
            "settings" | "transfer" => self.example(ui),
            _ => self.component(ui),
        }
    }
}
