use crate::selection::{self, CategoryRow, EntryRow, Selection};
use crate::{animation, details, pane};
use bevy::{prelude::*, ui::UiSystems};
use bevy_widgetry::scroll_area::WidgetryScrollAreaPlugin;
use mota_database::Database;
use viewer_widgets as ui;

/// 数据库选择、条目详情与视口状态。
pub struct DatabaseViewPlugin;

impl Plugin for DatabaseViewPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<WidgetryScrollAreaPlugin>() {
            app.add_plugins(WidgetryScrollAreaPlugin);
        }
        app.init_resource::<Selection>()
            .add_systems(
                Update,
                (selection::highlight, details::refresh).run_if(resource_changed::<Selection>),
            )
            .add_systems(Update, animation::update.after(details::refresh))
            .add_systems(PostUpdate, pane::remember.after(UiSystems::Layout));
    }
}

/// 为每个分类保留独立的条目列表，共用一个详情栏。
pub fn mount(world: &mut World, parent: Entity, database: Database) -> Result {
    let page = world
        .spawn((
            Name::new("DatabaseBrowser"),
            ChildOf(parent),
            Node {
                width: percent(100),
                height: percent(100),
                column_gap: px(1),
                ..default()
            },
            BackgroundColor(Color::srgb_u8(51, 60, 78)),
        ))
        .id();
    let categories = pane::create(world, page, "DatabaseCategories", percent(18), ui::PANEL)?;
    let middle = world
        .spawn((
            Name::new("DatabaseEntries"),
            ChildOf(page),
            Node {
                width: percent(25),
                min_width: px(0),
                ..default()
            },
            BackgroundColor(ui::PANEL),
        ))
        .id();
    let details = pane::create(
        world,
        page,
        "DatabaseDetails",
        percent(57),
        Color::srgb_u8(19, 23, 32),
    )?;
    pane::heading(&mut world.commands(), &categories, "数据分类");
    let mut initial = Selection::default();
    for category in database {
        let list = pane::create(
            world,
            middle,
            &format!("DatabaseList({})", category.name),
            percent(100),
            ui::PANEL,
        )?;
        let mut c = world.commands();
        pane::heading(
            &mut c,
            &list,
            &format!("{} · {}", category.name, category.entries.len()),
        );
        let category_row = ui::button(
            &mut c,
            categories.body,
            format!("Category({})", category.name),
            Color::NONE,
        );
        ui::text(&mut c, category_row, category.name, 16., ui::INK);
        let mut selected = None;
        for entry in category.entries {
            let row = ui::button(
                &mut c,
                list.body,
                format!("Entry({})", entry.name),
                Color::NONE,
            );
            ui::text(&mut c, row, &entry.name, 16., ui::INK);
            c.entity(row)
                .insert(EntryRow(entry))
                .observe(selection::choose_entry);
            selected.get_or_insert(row);
        }
        if selected.is_none() {
            ui::text(&mut c, list.body, "该分类下暂无数据", 16., ui::MUTED);
        }
        c.entity(category_row)
            .insert(CategoryRow {
                list: list.root,
                selected,
            })
            .observe(selection::choose_category);
        if initial.category.is_none() {
            initial = Selection {
                category: Some(category_row),
                entry: selected,
            };
        }
    }
    let header = world
        .spawn((
            Name::new("DatabaseHeader"),
            Node {
                flex_direction: FlexDirection::Column,
                max_height: percent(60),
                flex_shrink: 0.,
                ..default()
            },
        ))
        .id();
    world.entity_mut(details.root).insert_child(0, header);
    world.insert_resource(details::Panel {
        pane: details,
        header,
    });
    world.insert_resource(initial);
    world.flush();
    Ok(())
}
