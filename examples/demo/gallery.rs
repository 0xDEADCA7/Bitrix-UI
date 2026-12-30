use bitrix_ui::*;
use egui::{Align2, ColorImage, Context, Popup, TextureHandle, Ui, load::SizedTexture, vec2};
use std::time::Duration;

pub const NEW: &[&str] = &[
    "Waveform",
    "Spectrum",
    "LevelMeter",
    "ActivityGrid",
    "Sparkline",
    "RateChart",
    "RingProgress",
    "AnimatedCounter",
    "Knob",
    "RangeSlider",
    "HoldButton",
    "ReorderList",
    "LoadingCard",
    "Stepper",
    "ToastStack",
    "Poster",
    "Banner",
    "Filmstrip",
    "ListItem",
    "Menu",
    "DropZone",
    "TileProgress",
    "Card",
];
const WEEK: usize = 7;
const WEEKS: usize = 26;
const SAMPLES: usize = 128;
const BANDS: usize = 36;
/// The disk writes unpacked data, so it is a little busier than the network.
const DISK: f32 = 1.4;
const STEPS: [&str; 3] = ["Выбор", "Передача", "Готово"];
const HOLD: Duration = Duration::from_secs(1);
const ALBUMS: [&str; 3] = ["Тихий океан", "Ночной город", "Северный ветер"];
const ACTIONS: [&str; 3] = ["Слушать", "В избранное", "Открыть папку"];
const LANGUAGES: [&str; 3] = ["Русский", "English", "Deutsch"];
const VOICES: [&str; 2] = ["Обычные", "Живые"];
const FRAMES: usize = 7;
const PICTURE: [usize; 2] = [320, 240];

pub struct Gallery {
    progress: f32,
    volume: f32,
    range: [f32; 2],
    items: [&'static str; 3],
    count: u64,
    step: usize,
    toasts: ToastStack,
    wave: [f32; SAMPLES],
    levels: [f32; BANDS],
    activity: [usize; WEEK * WEEKS],
    album: usize,
    frame: usize,
    language: usize,
    lively: bool,
    subtitles: bool,
    picture: Option<TextureHandle>,
    /// Show the menu at once, for a screenshot.
    pub open_menu: bool,
}

impl Default for Gallery {
    fn default() -> Self {
        let mut toasts = ToastStack::new();
        toasts.push("Файлы добавлены", Duration::from_secs(4));
        toasts.push("Ссылка скопирована", Duration::from_secs(6));
        let mut gallery = Self {
            progress: 0.62,
            volume: 0.74,
            range: [0.18, 0.78],
            items: ["Запись.wav", "Обложка.png", "Заметки.txt"],
            count: 12849,
            step: 1,
            toasts,
            wave: std::array::from_fn(|i| {
                let x = i as f32;
                (x * 0.42).sin().abs() * 0.22 + ((x * 0.13).sin() * (x * 0.76).cos()).abs() * 0.78
            }),
            levels: [0.; BANDS],
            activity: std::array::from_fn(|i| {
                let level = (i * i / 13 + i * 31 + i / 5) % 7;
                if level > 4 { 0 } else { level }
            }),
            album: 0,
            frame: 1,
            language: 0,
            lively: false,
            subtitles: true,
            picture: None,
            open_menu: false,
        };
        gallery.refresh();
        gallery
    }
}
impl Gallery {
    fn refresh(&mut self) {
        self.levels = std::array::from_fn(|i| {
            let x = i as f32 + self.count as f32;
            self.volume * (0.1 + 0.68 * (x * 0.18).sin().abs() + 0.22 * (x * 3.49).cos().abs())
        });
    }
    /// A drawn landscape instead of an album cover.
    fn picture(&mut self, ctx: &Context) -> Option<SizedTexture> {
        let texture = self.picture.get_or_insert_with(|| {
            let [width, height] = PICTURE;
            let pixels = (0..width * height).map(|i| {
                let (x, y) = ((i % width) as f32, (i / width) as f32);
                let hill = |scale: f32, top: f32| y > top + 24. * (x / scale).sin();
                match (hill(31., 180.), hill(57., 130.)) {
                    (true, _) => RAISED,
                    (_, true) => MUTED.lerp_to_gamma(RAISED, 0.5),
                    _ => MUTED.lerp_to_gamma(TEXT, y / height as f32),
                }
            });
            let image = ColorImage::new(PICTURE, pixels.collect());
            ctx.load_texture("album", image, Default::default())
        });
        Some(SizedTexture::from_handle(texture))
    }
    pub fn component(&mut self, ui: &mut Ui, name: &str) {
        match name {
            "Waveform" => {
                ui.add(Waveform::new(name, &self.wave, &mut self.progress));
            }
            "Spectrum" => {
                ui.add(Spectrum::new(name, &self.levels));
            }
            "LevelMeter" => {
                ui.add(LevelMeter::new(name, self.volume));
            }
            "ActivityGrid" => {
                ui.add(ActivityGrid::new(name, &self.activity, WEEK, WEEKS));
            }
            "Sparkline" => {
                ui.add(Sparkline::new(name, &self.levels));
            }
            "RateChart" => {
                let disk = self.levels.map(|level| level * DISK);
                let chart = RateChart::new(name, &self.levels).line(&disk);
                ui.add(chart.label("Сеть и диск"));
            }
            "RingProgress" => {
                ui.add(RingProgress::new(name, self.progress));
            }
            "AnimatedCounter" => {
                ui.add(AnimatedCounter::new(name, self.count));
            }
            "Knob" => {
                if ui
                    .add(Knob::new(name, &mut self.volume, 0.0..=1.))
                    .changed()
                {
                    self.refresh();
                }
            }
            "RangeSlider" => {
                ui.add(RangeSlider::new(name, &mut self.range, 0.0..=1.));
            }
            "HoldButton" => {
                if ui
                    .add(HoldButton::new(name, "Удерживайте 1 секунду", HOLD))
                    .changed()
                {
                    self.step = (self.step + 1) % STEPS.len();
                    self.toasts.push(STEPS[self.step], Duration::from_secs(3));
                    ui.ctx().request_repaint();
                }
            }
            "ReorderList" => {
                ui.add(ReorderList::new(name, &mut self.items));
            }
            "LoadingCard" => {
                ui.add(LoadingCard::new());
            }
            "Stepper" => {
                ui.add(Stepper::new(name, &STEPS, self.step));
            }
            "ToastStack" => self.toasts.show(ui),
            "Poster" => {
                let picture = self.picture(ui.ctx());
                let style = WidgetStyle {
                    width: Some((FULL - 2. * GAP) / 3.),
                    ..Default::default()
                };
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = GAP;
                    let [ready, loading, empty] = ALBUMS;
                    ui.add(Poster::new(ready, ready, picture).style(style));
                    let part = Some(self.progress);
                    let poster = Poster::new(loading, loading, picture).faded(true);
                    ui.add(poster.badge("Загрузка").part(part).style(style));
                    ui.add(Poster::new(empty, empty, None).style(style));
                });
            }
            "Banner" => {
                let picture = self.picture(ui.ctx());
                let banner = Banner::new(name, ALBUMS[self.album], picture);
                ui.add(banner.caption("Альбом, 2026"));
            }
            "Filmstrip" => {
                let pictures = [self.picture(ui.ctx()); FRAMES];
                ui.add(Filmstrip::new(name, &pictures, &mut self.frame).label("Снимки"));
            }
            "ListItem" => {
                let picture = self.picture(ui.ctx());
                for (index, album) in ALBUMS.into_iter().enumerate() {
                    let item = ListItem::new(album, album)
                        .picture(picture)
                        .note(["", "62%", ""][index])
                        .selected(index == self.album)
                        .faded(index == 1);
                    if ui.add(item).clicked() {
                        self.album = index;
                    }
                }
            }
            "Menu" => {
                let button = ui.add(Field::new(name).button("Действия", Kind::Alt));
                if self.open_menu {
                    Popup::open_id(ui.ctx(), Popup::default_response_id(&button));
                    ui.add_space(ACTIONS.len() as f32 * DropdownStyle::default().row_height + GAP);
                }
                if let Some(action) = Menu::new(&ACTIONS).on_click().show(ui, &button) {
                    self.toasts.push(ACTIONS[action], Duration::from_secs(3));
                }
            }
            "DropZone" => {
                let zone = DropZone::new(name, "Перетащите сюда видео или аудио");
                if ui.add(zone.note("или нажмите, чтобы выбрать")).clicked() {
                    self.toasts.push("Файлы добавлены", Duration::from_secs(3));
                }
            }
            "TileProgress" => {
                let known = TileProgress::new("known", Some(self.progress));
                ui.add(known.label("Загрузка"));
                ui.add(TileProgress::new("unknown", None).label("Подготовка"));
            }
            "Card" => {
                Card::new().rows().show(ui, |ui| self.settings(ui));
            }
            _ => unreachable!(),
        }
    }

    fn settings(&mut self, ui: &mut Ui) {
        const PICK: f32 = 148.;
        const VOICE: f32 = 80.;
        const SWITCH: f32 = 44.;
        let style = DropdownStyle {
            fill: Some(Tokens::current(ui).surface),
            ..Default::default()
        };
        let place = Setting::new("Язык").control(PICK).show(ui);
        let language = &mut self.language;
        style.show(ui, "language", place, "Язык", &LANGUAGES, language);

        let row = Setting::new("Голоса").control(2. * VOICE);
        let edge = row.show(ui).right_center();
        choice(ui, edge, &mut self.lively, "Голоса", VOICES, [VOICE; 2]);

        let row = Setting::new("Субтитры").note("Файл появится рядом с видео");
        let edge = row.control(SWITCH).show(ui).right_center();
        switch(ui, edge, &mut self.subtitles, "Субтитры");
    }

    pub fn signal(&mut self, ui: &mut Ui) {
        caption(
            ui,
            "Фрагмент",
            &format!(
                "{:.0}% — {:.0}%",
                self.range[0] * 100.,
                self.range[1] * 100.
            ),
        );
        self.component(ui, "Waveform");
        self.component(ui, "RangeSlider");
        caption(
            ui,
            "Спектр",
            &format!("Громкость  {:.0}%", self.volume * 100.),
        );
        self.component(ui, "Spectrum");
        self.component(ui, "LevelMeter");
        ui.horizontal(|ui| {
            self.component(ui, "Knob");
            self.component(ui, "RingProgress");
            ui.vertical(|ui| {
                self.component(ui, "AnimatedCounter");
                self.component(ui, "Sparkline");
            });
        });
        if ui
            .add(Field::new("update").button("Обновить данные", Kind::Main))
            .clicked()
        {
            self.count += 37;
            self.progress = (self.progress + 0.11).fract();
            self.activity.rotate_left(WEEK);
            self.refresh();
            ui.ctx().request_repaint();
        }
    }
    pub fn process(&mut self, ui: &mut Ui) {
        self.component(ui, "Stepper");
        caption(ui, "Нагрузка", "Сеть и диск");
        self.component(ui, "RateChart");
        caption(ui, "Очередь", "Перетащите строку");
        self.component(ui, "ReorderList");
        self.component(ui, "HoldButton");
        self.component(ui, "LoadingCard");
        if ui
            .add(Field::new("notify").button("Добавить уведомление", Kind::Alt))
            .clicked()
        {
            self.toasts
                .push("Очередь обновлена", Duration::from_secs(4));
        }
        self.component(ui, "ToastStack");
    }
    pub fn shelf(&mut self, ui: &mut Ui) {
        for name in ["Banner", "Poster", "ListItem", "Menu", "ToastStack"] {
            self.component(ui, name);
        }
    }
    pub fn form(&mut self, ui: &mut Ui) {
        self.component(ui, "DropZone");
        self.component(ui, "Card");
        Card::new().show(ui, |ui| {
            let percent = format!("{:.0}%", self.progress * 100.);
            caption(ui, "Тихий океан.mp4", &percent);
            self.component(ui, "TileProgress");
            ui.horizontal(|ui| {
                for label in ["Остановить", "Открыть папку"] {
                    ui.add(Field::new(label).fit().button(label, Kind::Alt));
                }
            });
        });
    }
    pub fn grid(&mut self, ui: &mut Ui) {
        caption(ui, "Активность", "26 недель");
        self.component(ui, "ActivityGrid");
        caption(ui, "Снимки", "Семь кадров");
        self.component(ui, "Filmstrip");
    }
}

pub fn caption(ui: &mut Ui, label: &str, value: &str) {
    let t = Tokens::current(ui);
    let (area, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), t.font_size + t.gap),
        egui::Sense::hover(),
    );
    text(label).size(t.font_size).weight(600.).at(
        ui.painter(),
        area.left_center(),
        Align2::LEFT_CENTER,
    );
    text(value).size(t.font_size).color(t.muted).at(
        ui.painter(),
        area.right_center(),
        Align2::RIGHT_CENTER,
    );
}
