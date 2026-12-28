mod common;
use bitrix_ui::*;
use common::{click, frame, key};
use egui::{Color32, Context, Event, Key, Ui};

#[test]
fn sort_is_stable_multi_column_and_never_mutates_input() {
    let source = [
        ("A", 2, 0),
        ("C", 1, 1),
        ("C", 1, 2),
        ("B", 1, 3),
        ("Z", 9, 4),
    ];
    let mut order = Sort::<u8>::default();
    let ids = |sort: &Sort<u8>| {
        sort.rows(
            &source,
            |r| r.1 < 5,
            |key, a, b| {
                if *key == 1 {
                    a.1.cmp(&b.1)
                } else {
                    a.0.cmp(b.0)
                }
            },
        )
        .iter()
        .map(|r| r.2)
        .collect::<Vec<_>>()
    };
    order.cycle(1, false);
    order.cycle(0, true);
    assert_eq!(ids(&order), [3, 1, 2, 0]);
    order.cycle(0, true);
    assert_eq!(ids(&order), [1, 2, 3, 0]);
    order.cycle(0, true);
    assert_eq!(order.columns(), &[(1, Direction::Ascending)]);
    order.cycle(1, false);
    order.cycle(1, false);
    assert_eq!(ids(&order), [0, 1, 2, 3]);
    assert_eq!(source[0], ("A", 2, 0));
}

#[test]
fn pages_clamp_and_preserve_first_record_after_resize() {
    let mut page = Page::new(0);
    assert_eq!(page.size(), 1);
    assert_eq!(page.range(0), 0..0);
    page.go_to(usize::MAX, usize::MAX);
    assert_eq!(page.range(usize::MAX), usize::MAX - 1..usize::MAX);
    page.resize(10, 55);
    assert_eq!(page.range(55), 50..55);
    page.resize(7, 55);
    assert_eq!(page.range(55), 49..55);
    assert_eq!(page.slice(&[42, 43]), [42, 43]);
    assert_eq!(page.index(), 0);
}

#[test]
fn initials_handle_cyrillic_graphemes_and_empty_input() {
    assert_eq!(initials("  яна  ивановна Миронова "), "ЯМ");
    assert_eq!(initials("n\u{303}ina"), "N\u{303}");
    assert_eq!(initials("👩‍💻 Doe"), "👩‍💻D");
    assert_eq!(initials(" "), "?");
}

#[test]
fn virtual_list_calls_only_visible_rows_with_stable_keys() {
    let ctx = Context::default();
    let mut rows: Vec<_> = (0..10000).collect();
    let mut ids = Vec::new();
    for _ in 0..2 {
        let mut count = 0;
        frame(&ctx, vec![], |ui| {
            count = 0;
            VirtualList::new("log", 160.0, 40.0).show(
                ui,
                &rows,
                |r| *r,
                |ui, r| {
                    count += 1;
                    if *r == 0 {
                        ids.push(ui.make_persistent_id("edit"));
                    }
                },
            );
        });
        println!("visible callback count: {count}");
        assert!((3..=6).contains(&count));
        rows.swap(0, 1);
    }
    assert!(ids.len() >= 2);
    assert!(ids.iter().all(|id| *id == ids[0]));
}

#[test]
fn narrow_table_hides_optional_cells_and_clips_each_scope() {
    let ctx = Context::default();
    let mut order = Sort::default();
    let columns = [
        Column::new(1, "Name"),
        Column::new(2, "Age").hide_below(500.),
    ];
    let mut visited = Vec::new();
    frame(&ctx, vec![], |ui| {
        visited.clear();
        let table = Table::new("t", &columns);
        table.header(ui, &mut order);
        table.body(
            ui,
            &[7, 9],
            |r| *r,
            |ui, key, r| {
                visited.push((*key, *r));
                assert!(ui.max_rect().contains_rect(ui.clip_rect()));
            },
        );
    });
    assert_eq!(visited, [(1, 7), (1, 9)]);
}

#[test]
fn tokens_are_inherited_and_never_leak_to_siblings() {
    let ctx = Context::default();
    frame(&ctx, vec![], |ui| {
        let old = Tokens::current(ui);
        let compact = Tokens {
            height: 28.0,
            accent: Color32::LIGHT_BLUE,
            ..old
        };
        compact.scope(ui, |ui| {
            let mut on = false;
            let response = ui.add(Field::new(4).checkbox("Upload", &mut on));
            assert_eq!(response.rect.height(), 28.);
            ui.vertical(|ui| assert_eq!(Tokens::current(ui), compact));
            old.scope(ui, |ui| assert_eq!(Tokens::current(ui), old));
            assert_eq!(Tokens::current(ui), compact);
        });
        assert_eq!(Tokens::current(ui), old);
    });
}

#[test]
fn search_clears_on_escape_and_returns_focus() {
    let ctx = Context::default();
    let mut query = String::from("Maya");
    frame(&ctx, vec![], |ui| {
        ui.add(Search::new("q", &mut query, "Search"))
            .request_focus()
    });
    frame(&ctx, key(Key::Escape), |ui| {
        let response = ui.add(Search::new("q", &mut query, "Search"));
        assert!(response.changed());
        assert!(response.has_focus());
    });
    assert_eq!(query, "");
}

#[test]
fn tab_selection_survives_reordering_and_skips_disabled_values() {
    let ctx = Context::default();
    let mut selected = "a";
    let mut tabs = [
        Tab::new("a", "One"),
        Tab::new("b", "Two").disabled(),
        Tab::new("c", "Three"),
    ];
    let draw = |events: Vec<Event>, tabs: &[Tab<'_, &'static str>], selected: &mut &'static str| {
        frame(&ctx, events, |ui| {
            ui.add(Tabs::new(3, tabs, selected));
        });
    };
    draw(vec![], &tabs, &mut selected);
    draw(click(50., 16.), &tabs, &mut selected);
    draw(key(Key::ArrowRight), &tabs, &mut selected);
    assert_eq!(selected, "c");
    tabs.swap(0, 2);
    draw(vec![], &tabs, &mut selected);
    assert_eq!(selected, "c");
    draw(key(Key::ArrowRight), &tabs, &mut selected);
    assert_eq!(selected, "a");
}

#[test]
fn manual_tabs_commit_only_on_activation() {
    let ctx = Context::default();
    let tabs = [Tab::new(0, "First"), Tab::new(1, "Next")];
    let mut selected = 0;
    for (events, expected) in [
        (vec![], 0),
        (click(60., 20.), 0),
        (key(Key::ArrowRight), 0),
        (key(Key::Enter), 1),
    ] {
        frame(&ctx, events, |ui| {
            ui.add(Tabs::new("tabs", &tabs, &mut selected).manual(true));
        });
        assert_eq!(selected, expected);
    }
}

#[test]
fn action_ids_follow_records_when_rows_move() {
    let ctx = Context::default();
    let mut starred = [false, false];
    let mut draw = |ui: &mut Ui, order: [usize; 2]| {
        for id in order {
            ui.add(Favorite::new(id, "Star", &mut starred[id]));
        }
    };
    frame(&ctx, vec![], |ui| draw(ui, [0, 1]));
    frame(&ctx, click(16., 18.), |ui| draw(ui, [0, 1]));
    frame(&ctx, vec![], |ui| draw(ui, [1, 0]));
    assert_eq!(starred, [true, false]);
}

#[test]
fn one_tab_stop_per_group_and_disabled_actions_do_not_change_state() {
    let ctx = Context::default();
    let mut selected = 0;
    let mut next_has_focus = false;
    let mut pinned = false;
    for events in [vec![], click(50., 16.), key(Key::Tab)] {
        frame(&ctx, events, |ui| {
            let items = [Tab::new(0, "A"), Tab::new(1, "B"), Tab::new(2, "C")];
            ui.add(Tabs::new("cursor", &items, &mut selected));
            ui.add_enabled(false, Favorite::new("off", "Disabled", &mut pinned));
            next_has_focus = ui
                .add(Field::new("next").button("Continue", Kind::Alt))
                .has_focus();
        });
    }
    assert!(next_has_focus);
    assert!(!pinned);
    assert_eq!(selected, 0);
}

#[test]
fn pagination_buttons_change_only_within_bounds() {
    let ctx = Context::default();
    let mut page = Page::new(10);
    for (events, index) in [
        (vec![], 0),
        (click(420., 20.), 1),
        (click(420., 20.), 1),
        (click(378., 20.), 0),
    ] {
        frame(&ctx, events, |ui| {
            ui.add(Pagination::new("p", &mut page, 12));
        });
        assert_eq!(page.index(), index);
    }
}
