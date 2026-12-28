use bitrix_ui::*;
use egui::{Align2, Ui, UiBuilder, pos2};

pub const NAMES: &[&str] = &[
    "Button",
    "Alt",
    "Off",
    "IconButton",
    "Switch",
    "Choice",
    "Dropdown",
    "Checkbox",
    "Radio",
    "TextField",
    "Password",
    "Slider",
    "IndexedTabs",
    "Badge",
    "ProgressBar",
    "Spinner",
    "Search",
    "Chip",
    "Favorite",
    "Tabs",
    "Underline",
    "Avatar",
    "Illustration",
    "AvatarGroup",
    "Identity",
    "SortHeader",
    "Pagination",
    "VirtualList",
    "Table",
    "EmptyState",
    "Skeleton",
    "PinCells",
    "NumericKeypad",
    "PinInput",
    "PinPad",
    "Progress",
    "Waiting",
    "Done",
    "Failed",
    "Qr",
    "Text",
    "Icons",
    "Mark",
    "Row",
    "Plate",
    "FieldButton",
    "FieldCheckbox",
    "FieldRadio",
    "FieldSlider",
    "FieldInput",
    "Scroll",
];

pub struct Legacy {
    toggle: bool,
    at: usize,
    value: f32,
    input: String,
    pin: String,
    page: Page,
    sort: Sort<usize>,
    qr: Qr,
}
impl Default for Legacy {
    fn default() -> Self {
        Self {
            toggle: true,
            at: 0,
            value: 0.62,
            input: "Studio".into(),
            pin: "826".into(),
            page: Page::new(10),
            sort: Sort::default(),
            qr: Qr::new("https://example.org").unwrap(),
        }
    }
}
pub fn height(name: &str) -> f32 {
    match name {
        "PinPad" => 644.,
        "NumericKeypad" => 380.,
        "Progress" | "Qr" | "Waiting" | "Done" | "Failed" => FULL,
        "Table" | "EmptyState" | "VirtualList" | "Scroll" => 156.,
        "Icons" => 112.,
        _ => 64.,
    }
}
impl Legacy {
    pub fn draw(&mut self, parent: &mut Ui, name: &str, area: egui::Rect) {
        let ui = &mut parent.new_child(UiBuilder::new().id_salt(name).max_rect(area));
        let center = area.center();
        let r = egui::Rect::from_center_size(center, egui::vec2(area.width(), 44.));
        let c = Control::new(name, r);
        let small = egui::Rect::from_center_size(center, egui::Vec2::splat(44.));
        let field = Field::new(name);
        let people = ["Alex Lane", "Emma Ross", "Jack Lin"];
        let options = ["Files", "People", "Activity"];
        let label = "Send files";
        match name {
            "Button" | "Alt" | "Off" => {
                button(
                    ui,
                    r,
                    label,
                    match name {
                        "Button" => Kind::Main,
                        "Alt" => Kind::Alt,
                        _ => Kind::Off,
                    },
                );
            }
            "IconButton" => {
                icon_button(ui, small, Icon::Settings, "Settings", SURFACE, TEXT);
            }
            "Switch" => {
                switch(ui, center + egui::vec2(22., 0.), &mut self.toggle, "Sync");
            }
            "Choice" => {
                choice(
                    ui,
                    r.right_center(),
                    &mut self.toggle,
                    "Mode",
                    ["Local", "Cloud"],
                    [80., 80.],
                );
            }
            "Dropdown" => {
                dropdown(ui, name, r, "View", &options, &mut self.at);
            }
            "Checkbox" => {
                c.checkbox(ui, "Remember me", &mut self.toggle);
            }
            "Radio" => {
                c.radio(ui, "Local", &mut self.at, 0);
            }
            "TextField" | "Password" => {
                c.text_field(ui, "Name", &mut self.input, name == "Password");
            }
            "Slider" => {
                c.slider(ui, "Level", &mut self.value, 0.0..=1., 0.);
            }
            "IndexedTabs" => {
                c.tabs(ui, &options, &mut self.at);
            }
            "Badge" => c.badge(ui, "Online"),
            "ProgressBar" => {
                Control::new(name, r.shrink2(egui::vec2(0., 18.))).progress_bar(ui, self.value)
            }
            "Spinner" => Control::new(name, small).spinner(ui),
            "Search" => {
                ui.add(Search::new(name, &mut self.input, "Search"));
            }
            "Chip" => {
                ui.add(Chip::new(name, "Shared", &mut self.toggle));
            }
            "Favorite" => {
                ui.add(Favorite::new(name, "Star", &mut self.toggle));
            }
            "Tabs" | "Underline" => {
                let items = [
                    Tab::new(0, options[0]),
                    Tab::new(1, options[1]).count(3),
                    Tab::new(2, options[2]),
                ];
                ui.add(
                    Tabs::new(name, &items, &mut self.at).variant(if name == "Tabs" {
                        TabVariant::Segmented
                    } else {
                        TabVariant::Underline
                    }),
                );
            }
            "Avatar" => {
                ui.add(Avatar::new(people[0]).presence(Presence::Online));
            }
            "Illustration" => {
                ui.add(Avatar::new(people[0]).illustration(5));
            }
            "AvatarGroup" => {
                ui.add(AvatarGroup::new(&people.map(Avatar::new)));
            }
            "Identity" => {
                ui.add(Identity::new(Avatar::new(people[0]), "Designer"));
            }
            "SortHeader" => {
                ui.add(SortHeader::new(name, 0, "Name", &mut self.sort));
            }
            "Pagination" => {
                ui.add(Pagination::new(name, &mut self.page, 56));
            }
            "VirtualList" | "Scroll" => {
                if name == "Scroll" {
                    scroll_style(ui);
                }
                VirtualList::new(name, area.height(), 48.).show(
                    ui,
                    &[0, 1, 2, 3, 4, 5],
                    |i| *i,
                    |ui, i| {
                        ui.add(Identity::new(Avatar::new(people[i % 3]), "").height(46.));
                    },
                );
            }
            "Table" => {
                let columns = [Column::new(0, "Member"), Column::new(1, "Files")];
                let table = Table::new(name, &columns).height(110.);
                table.header(ui, &mut self.sort);
                let rows = self.sort.rows(&people, |_| true, |_, a, b| a.cmp(b));
                table.body(
                    ui,
                    &rows,
                    |s| **s,
                    |ui, k, s| {
                        text(if *k == 0 { s } else { "24" }).at(
                            ui.painter(),
                            ui.max_rect().left_center(),
                            Align2::LEFT_CENTER,
                        );
                    },
                );
            }
            "EmptyState" => {
                ui.add(EmptyState::new("No files", "Add your first file"));
            }
            "Skeleton" => {
                ui.add(Skeleton::new(44.));
            }
            "PinCells" => PinStyle::default().paint(ui.painter(), area, &self.pin, true),
            "NumericKeypad" => {
                NumericKeypad::new(name).show(ui);
            }
            "PinInput" => {
                PinInput::new(name, &mut self.pin).autofocus(false).show(ui);
            }
            "PinPad" => {
                PinPad::new(name, &mut self.pin).autofocus(false).show(ui);
            }
            "Progress" => progress_in(ui, name, area, self.value),
            "Waiting" => waiting_in(ui, area, "Waiting"),
            "Done" => done_in(ui, area, "Done"),
            "Failed" => failed_in(ui, area, "Failed", "Try again"),
            "Qr" => self.qr.paint(ui.painter(), area),
            "Text" => {
                text("Bitrix Shift").at(ui.painter(), center, Align2::CENTER_CENTER);
            }
            "Mark" => mark(ui.painter(), small),
            "Row" => row(ui, r),
            "Plate" => {
                let resp = hit(ui, name, r, "Plate", true);
                plate(ui, &resp, 14, RAISED);
            }
            "Icons" => {
                use Icon::*;
                for (i, s) in [
                    P2p, Lan, Torrent, Tor, Ngrok, Plus, Close, Minimize, Settings, Copy, Check,
                    Back, Image, Paste, Folder, People, Lock,
                ]
                .into_iter()
                .enumerate()
                {
                    icon(
                        ui.painter(),
                        s,
                        area.min
                            + pos2(20. + (i % 8) as f32 * 46., 16. + (i / 8) as f32 * 38.)
                                .to_vec2(),
                        24.,
                        TEXT,
                    );
                }
            }
            "FieldButton" => {
                ui.add(field.button(label, Kind::Main));
            }
            "FieldCheckbox" => {
                ui.add(field.checkbox("Sync", &mut self.toggle));
            }
            "FieldRadio" => {
                ui.add(field.radio("Local", &mut self.at, 0));
            }
            "FieldSlider" => {
                ui.add(field.slider("Level", &mut self.value, 0.0..=1., 0.));
            }
            "FieldInput" => {
                ui.add(field.input("Name", &mut self.input, false));
            }
            _ => unreachable!(),
        }
    }
}
