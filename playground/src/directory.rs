//! A composed example. Application-specific people and filters live only here.
use bitrix_ui::*;
use eframe::egui::{Align2, Color32, Stroke, Ui, pos2, vec2};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
enum Column {
    Name,
    Role,
    Activity,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
enum Filter {
    All,
    Online,
    Starred,
}
type Person = (&'static str, &'static str, &'static str, u32);
const MEMBERS: [Person; 18] = [
    ("Maya Chen", "maya", "Design", 0),
    ("Theo Brooks", "theo", "Engineering", 12),
    ("Nika Volkov", "nika", "Product", 0),
    ("Leo Park", "leo", "Design", 48),
    ("Ines Costa", "ines", "Engineering", 0),
    ("Eli Wallace", "eli", "Product", 1440),
    ("Ada Laurent", "ada", "Design", 0),
    ("Яна Миронова", "yana", "Engineering", 28),
    ("Omar Patel", "omar", "Operations", 91),
    ("Anna Kim", "anna", "Design", 0),
    ("Jo Lin", "jo", "Product", 52),
    ("Amir Malik", "amir", "Engineering", 0),
    ("Sofi Vega", "sofi", "Design", 120),
    ("Sara Fischer", "sara", "Operations", 300),
    ("Илья Орлов", "ilya", "Product", 0),
    ("Ben Wilson", "ben", "Engineering", 720),
    ("Noah Flynn", "noah", "Design", 18),
    ("Tina Meyer", "tina", "Operations", 0),
];

pub struct Directory {
    ids: Vec<usize>,
    filter: Filter,
    query: String,
    sort: Sort<Column>,
    stars: BTreeSet<usize>,
    page: Page,
}
impl Default for Directory {
    fn default() -> Self {
        Self {
            ids: (0..MEMBERS.len()).collect(),
            filter: Filter::All,
            query: String::new(),
            sort: Sort::default(),
            stars: BTreeSet::from([0, 2, 6, 9, 13]),
            page: Page::new(5),
        }
    }
}

fn portrait(id: usize, style: &str) -> Avatar<'static> {
    let avatar = Avatar::new(MEMBERS[id].0);
    if style == "Initials" || (style == "Mixed" && id % 3 == 1) {
        avatar
    } else {
        avatar.illustration(id as u64)
    }
}

impl Directory {
    pub fn show(&mut self, ui: &mut Ui, style: &str, compact: bool, loading: bool) {
        let max = ui.max_rect();
        let narrow = max.width() < 580.0;
        let x = if narrow { 16.0 } else { 26.0 };
        let w = max.width() - x * 2.0;
        let t = Tokens {
            ink: TEXT,
            muted: Color32::from_gray(162),
            surface: Color32::from_gray(27),
            background: Color32::from_gray(16),
            border: Color32::from_gray(47),
            height: 38.0,
            font_size: 14.0,
            ..Tokens::current(ui)
        };
        ui.painter().rect_filled(max, 0, t.background);
        t.scope(ui, |ui| {
            let p = ui.painter().clone();
            let online = MEMBERS.iter().filter(|m| m.3 == 0).count();
            text("Team members")
                .size(if narrow { 21.0 } else { 24.0 })
                .weight(650.0)
                .color(t.ink)
                .at(&p, pos2(x, 36.0), Align2::LEFT_CENTER);
            let strip = MEMBERS
                .iter()
                .enumerate()
                .filter(|(_, m)| m.3 == 0)
                .map(|(i, _)| portrait(i, style))
                .collect::<Vec<_>>();
            let stack_width = if narrow { 85.0 } else { 143.0 };
            ui.place(
                rect(x + w - stack_width, 17.0, stack_width, 38.0),
                AvatarGroup::new(&strip)
                    .size(if narrow { 28.0 } else { 33.0 })
                    .limit(if narrow { 3 } else { 5 }),
            );
            let tabs = [
                Tab::new(Filter::All, "All").count(MEMBERS.len()),
                Tab::new(Filter::Online, "Online").count(online),
                Tab::new(Filter::Starred, "Starred").count(self.stars.len()),
            ];
            let tw = if narrow { w } else { w.min(316.0) };
            let bar =
                Tabs::new("people-filter", &tabs, &mut self.filter).variant(TabVariant::Segmented);
            if ui.place(rect(x, 76.0, tw, t.height), bar).changed() {
                self.page.reset();
            }
            let (sx, sy, sw) = if narrow {
                (x, 126.0, w)
            } else {
                (x + tw + 16.0, 76.0, w - tw - 16.0)
            };
            if ui
                .place(
                    rect(sx, sy, sw, t.height),
                    Search::new("people-search", &mut self.query, "Search name or role"),
                )
                .changed()
            {
                self.page.reset();
            }
            let top = sy + 54.0;
            let name_w = if narrow { w - 114.0 } else { w * 0.46 };
            let role_w = if narrow { 0.0 } else { w * 0.233 };
            let active_x = x + name_w + role_w;
            for (col, label, start, width) in [
                (Column::Name, "Member", x, name_w),
                (Column::Role, "Role", x + name_w, role_w),
                (
                    Column::Activity,
                    "Activity",
                    active_x,
                    w - name_w - role_w - 30.0,
                ),
            ] {
                if width <= 0.0 {
                    continue;
                }
                let h = SortHeader::new("people", col, label, &mut self.sort);
                if ui
                    .place(rect(start, top, width, 32.0), h)
                    .on_hover_text("Click to sort · Shift-click to add a column")
                    .changed()
                {
                    self.page.reset();
                }
            }
            let q = self.query.to_lowercase();
            let terms = q.split_whitespace().collect::<Vec<_>>();
            let matching = self.sort.rows(
                &self.ids,
                |&index| {
                    let m = MEMBERS[index];
                    let category = match self.filter {
                        Filter::All => true,
                        Filter::Online => m.3 == 0,
                        Filter::Starred => self.stars.contains(&index),
                    };
                    category
                        && (terms.is_empty() || {
                            let haystack = format!("{} {} {}", m.0, m.1, m.2).to_lowercase();
                            terms.iter().all(|word| haystack.contains(word))
                        })
                },
                |col, &lhs, &rhs| {
                    let a = MEMBERS[lhs];
                    let b = MEMBERS[rhs];
                    match col {
                        Column::Name => a.0.cmp(b.0),
                        Column::Role => a.2.cmp(b.2),
                        Column::Activity => a.3.cmp(&b.3),
                    }
                },
            );
            let total = matching.len();
            let start = top + 36.0;
            let foot = max.height() - 58.0;
            let count = if compact { 7 } else { 5 };
            let row_h = (foot - 12.0 - start) / count as f32;
            self.page.resize(count, total);
            let line = |y| p.line_segment([pos2(x, y), pos2(x + w, y)], Stroke::new(1.0, t.border));
            line(start);
            if loading {
                for i in 0..count {
                    let mid = start + (i as f32 + 0.5) * row_h;
                    ui.place(
                        rect(x, mid - 17.0, 34.0, 34.0),
                        Skeleton::new(34.0).radius(17),
                    );
                    ui.place(
                        rect(x + 46.0, mid - 10.0, name_w * 0.48, 10.0),
                        Skeleton::new(10.0),
                    );
                    ui.place(
                        rect(x + 46.0, mid + 6.0, name_w * 0.34, 8.0),
                        Skeleton::new(8.0),
                    );
                    ui.place(rect(active_x, mid - 6.0, 66.0, 12.0), Skeleton::new(12.0));
                }
                return;
            }
            if total == 0 {
                let desc = if self.query.is_empty() {
                    "Star a member to keep them here."
                } else {
                    "Try a different name or role."
                };
                ui.place(
                    rect(x, start + 12.0, w, 190.0),
                    EmptyState::new("No members found", desc).icon(Icon::People),
                );
                if ui
                    .place(
                        rect(x + w / 2.0 - 69.0, start + 187.0, 138.0, 38.0),
                        Field::new("clear").button("Reset filters", Kind::Alt),
                    )
                    .clicked()
                {
                    self.query.clear();
                    self.filter = Filter::All;
                    self.page.reset();
                }
                return;
            }
            for (i, &&id) in self.page.slice(&matching).iter().enumerate() {
                let member = MEMBERS[id];
                let y = start + i as f32 * row_h;
                let mid = y + row_h / 2.0;
                let row = rect(x, y, w, row_h);
                if ui.rect_contains_pointer(row) {
                    p.rect_filled(row.expand2(vec2(7.0, 0.0)), 8, t.surface);
                }
                let detail = if narrow {
                    member.2.to_owned()
                } else {
                    format!("{}@orbit.example", member.1)
                };
                let avatar = portrait(id, style);
                let h = (row_h - 4.0).min(55.0);
                ui.place(
                    rect(x, mid - h * 0.5, name_w - 6.0, h),
                    Identity::new(avatar, &detail).height(h),
                );
                if !narrow {
                    text(member.2)
                        .size(13.5)
                        .color(t.ink)
                        .width(role_w - 4.0)
                        .at(&p, pos2(x + name_w, mid), Align2::LEFT_CENTER);
                }
                let (activity, ink) = match member.3 {
                    0 => ("Online".to_owned(), Presence::Online.color()),
                    n if n < 60 => (format!("{n}m ago"), t.muted),
                    n if n < 1440 => (format!("{}h ago", n / 60), t.muted),
                    _ => ("1d ago".to_owned(), t.muted),
                };
                if member.3 == 0 {
                    p.circle_filled(pos2(active_x + 4.0, mid), 3.3, ink);
                }
                text(&activity).size(13.0).color(ink).at(
                    &p,
                    pos2(active_x + if member.3 == 0 { 14.0 } else { 0.0 }, mid),
                    Align2::LEFT_CENTER,
                );
                let mut star = self.stars.contains(&id);
                let label = format!("Star {}", member.0);
                if ui
                    .place(
                        rect(x + w - 34.0, mid - 17.0, 34.0, 34.0),
                        Favorite::new(id, &label, &mut star).color(Color32::from_rgb(255, 201, 97)),
                    )
                    .changed()
                {
                    if star {
                        self.stars.insert(id);
                    } else {
                        self.stars.remove(&id);
                    }
                    ui.ctx().request_repaint();
                }
                line(y + row_h);
            }
            if ui
                .place(
                    rect(x, foot, w, t.height),
                    Pagination::new("members", &mut self.page, total),
                )
                .changed()
            {
                ui.ctx().request_repaint();
            }
        });
    }
}
