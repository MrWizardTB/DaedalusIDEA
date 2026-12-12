//! Database tool window (Database artboard; the Daedalus DB edition's
//! client): connection picker (SQLite, MySQL / MariaDB, PostgreSQL) and
//! forms, connection state, Run / Refresh / History; the schema tree
//! (schemas, tables, columns, indexes); the query console (Ctrl+Enter runs
//! the statement at the caret); and the result grid with sorting, row
//! count, timing and Copy as CSV / Markdown. Side by side when wide,
//! stacked when narrow.

use daedalus_core::database::DbTarget;
use daedalus_core::db_ui::DatabaseState;
use daedalus_core::mysql::MySqlConn;
use daedalus_core::postgres::PgConn;
use daedalus_core::{AppState, Command, CommandBus, DbAction, WindowId};
use egui::{Align2, Rect, RichText, ScrollArea, Sense, Stroke, Ui, pos2, vec2};

use crate::theme;
use crate::widgets;

const BAR_H: f32 = 38.0;
const TREE_W: f32 = 240.0;
const ROW_H: f32 = 24.0;
const GRID_ROW_H: f32 = 26.0;
const FOOT_H: f32 = 28.0;

fn act(bus: &mut CommandBus, a: DbAction) {
    bus.push(Command::Db(a));
}

pub fn show(ui: &mut Ui, state: &AppState, bus: &mut CommandBus) {
    let full = ui.available_rect_before_wrap();
    let db = &state.db;
    let bar = Rect::from_min_size(full.min, vec2(full.width(), BAR_H));
    toolbar(ui, bar, state, bus);
    let mut rest = Rect::from_min_max(pos2(full.left(), bar.bottom()), full.max);
    if let Some(form) = &db.mysql_form {
        let h = mysql_form(ui, rest, form, bus);
        rest.min.y += h;
    }
    if let Some(form) = &db.pg_form {
        let h = pg_form(ui, rest, form, bus);
        rest.min.y += h;
    }
    if let Some(path) = &db.sqlite_form {
        let h = sqlite_form(ui, rest, path, bus);
        rest.min.y += h;
    }
    if matches!(db.schema, Some(Err(_)))
        && matches!(db.current, Some(DbTarget::MySql(_) | DbTarget::Postgres(_)))
    {
        let h = password_bar(ui, rest, bus);
        rest.min.y += h;
    }
    if db.current.is_none() {
        let msg = if state.project.root.is_none() && db.targets.is_empty() {
            "Open a project to browse its databases, or add a connection:\n+ SQLite, + MySQL or + PostgreSQL."
        } else {
            "No database yet.\nAdd a .sqlite file and ↻ Refresh, put DB_* keys in .env,\nor add a connection: + SQLite, + MySQL or + PostgreSQL."
        };
        ui.painter().text(
            rest.center(),
            Align2::CENTER_CENTER,
            msg,
            theme::ui_font(13.0),
            theme::text_secondary(),
        );
        ui.allocate_rect(full, Sense::hover());
        return;
    }
    let wide = rest.width() >= 700.0;
    let (tree, work) = if wide {
        let t = Rect::from_min_size(rest.min, vec2(TREE_W, rest.height()));
        ui.painter().vline(
            t.right() + 0.5,
            t.y_range(),
            Stroke::new(1.0, theme::border()),
        );
        (
            t,
            Rect::from_min_max(pos2(t.right() + 1.0, rest.top()), rest.max),
        )
    } else {
        let h = (rest.height() * 0.32).clamp(90.0, 240.0);
        let t = Rect::from_min_size(rest.min, vec2(rest.width(), h));
        ui.painter().hline(
            t.x_range(),
            t.bottom() + 0.5,
            Stroke::new(1.0, theme::border()),
        );
        (
            t,
            Rect::from_min_max(pos2(rest.left(), t.bottom() + 1.0), rest.max),
        )
    };
    let mut tui = ui.new_child(egui::UiBuilder::new().max_rect(tree));
    tui.set_clip_rect(tree);
    tables(&mut tui, db, bus);

    // SQL editor on top, results below.
    let sql_h = (work.height() * 0.3).clamp(70.0, 180.0);
    let sql = Rect::from_min_size(
        work.min + vec2(10.0, 10.0),
        vec2(work.width() - 20.0, sql_h),
    );
    let mut sql_text = db.sql.clone();
    let mut sql_ui = ui.new_child(egui::UiBuilder::new().max_rect(sql));
    let out = ScrollArea::vertical()
        .id_salt("db_sql_scroll")
        .max_height(sql.height())
        .show(&mut sql_ui, |ui| {
            egui::TextEdit::multiline(&mut sql_text)
                .id_salt("db_sql")
                .font(theme::mono(13.0))
                .text_color(theme::text_emphasis())
                .hint_text(
                    RichText::new(
                        "SELECT * FROM table;   Ctrl+Enter runs the statement at the caret, Ctrl+Shift+Enter all",
                    )
                    .color(theme::text_dim()),
                )
                .margin(egui::Margin::symmetric(10, 8))
                .desired_width(sql.width())
                .desired_rows(4)
                .code_editor()
                .show(ui)
        })
        .inner;
    let resp = out.response;
    if resp.changed() {
        act(bus, DbAction::SetSql(sql_text));
    }
    if resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter) && i.modifiers.command) {
        if ui.input(|i| i.modifiers.shift) {
            act(bus, DbAction::Run);
        } else {
            let caret = out
                .cursor_range
                .map_or(db.sql.chars().count(), |r| r.primary.index.0);
            act(bus, DbAction::RunAt(caret));
        }
    }
    let grid = Rect::from_min_max(pos2(work.left(), sql.bottom() + 10.0), work.max);
    ui.painter().hline(
        grid.x_range(),
        grid.top() + 0.5,
        Stroke::new(1.0, theme::border()),
    );
    let mut gui = ui.new_child(egui::UiBuilder::new().max_rect(grid));
    gui.set_clip_rect(grid);
    if db.show_history {
        history(&mut gui, db, bus);
    } else {
        results(&mut gui, db, bus);
    }
    ui.allocate_rect(full, Sense::hover());
}

fn toolbar(ui: &mut Ui, bar: Rect, state: &AppState, bus: &mut CommandBus) {
    let db = &state.db;
    ui.painter().rect_filled(bar, 0.0, theme::bg_bar());
    ui.painter().hline(
        bar.x_range(),
        bar.bottom() - 0.5,
        Stroke::new(1.0, theme::border()),
    );
    let mut t = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(bar.shrink2(vec2(12.0, 0.0)))
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    t.spacing_mut().item_spacing.x = 12.0;
    widgets::text(&mut t, "Database", theme::semibold(13.0), theme::accent());
    if let Some(cur) = &db.current {
        let name = match cur {
            DbTarget::Sqlite(p) => p
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            DbTarget::MySql(c) => format!("🐬 {}", c.label()),
            DbTarget::Postgres(c) => format!("🐘 {}", c.label()),
        };
        let resp = t.add(
            egui::Button::new(RichText::new(format!("{name} ▾")).color(theme::text_emphasis()))
                .fill(theme::bg_button())
                .corner_radius(4),
        );
        egui::Popup::menu(&resp).show(|ui| {
            ui.set_min_width(260.0);
            let root = state.project.root.clone().unwrap_or_default();
            for t in &db.targets {
                let label = match t {
                    DbTarget::Sqlite(_) => t.label(&root),
                    DbTarget::MySql(c) if c.from_env => format!("🐬 {}  (.env)", c.label()),
                    DbTarget::MySql(c) => format!("🐬 {}", c.label()),
                    DbTarget::Postgres(c) => format!("🐘 {}", c.label()),
                };
                ui.horizontal(|ui| {
                    if ui
                        .add(egui::Button::new(label).selected(Some(t) == db.current.as_ref()))
                        .clicked()
                    {
                        act(bus, DbAction::Select(t.clone()));
                        ui.close();
                    }
                    if let DbTarget::MySql(c) = t
                        && !c.from_env
                        && ui
                            .small_button("✕")
                            .on_hover_text("Forget this connection")
                            .clicked()
                    {
                        act(bus, DbAction::RemoveMySql(c.clone()));
                        ui.close();
                    }
                    let forget = |ui: &mut Ui| {
                        ui.small_button("✕")
                            .on_hover_text("Forget this connection")
                            .clicked()
                    };
                    match t {
                        DbTarget::Postgres(c) if forget(ui) => {
                            act(bus, DbAction::RemovePostgres(c.clone()));
                            ui.close();
                        }
                        DbTarget::Sqlite(p)
                            if state.config.database.sqlite.contains(p) && forget(ui) =>
                        {
                            act(bus, DbAction::RemoveSqlite(p.clone()));
                            ui.close();
                        }
                        _ => {}
                    }
                });
            }
        });
        let (dot, label, color) = match &db.schema {
            Some(Ok(_)) => ("●", "Connected", theme::success()),
            Some(Err(_)) => ("●", "Error", theme::error()),
            None => ("○", "Connecting…", theme::text_dim()),
        };
        let r = widgets::text(
            &mut t,
            format!("{dot} {label}"),
            theme::ui_font(12.0),
            color,
        );
        if let Some(Err(e)) = &db.schema {
            r.on_hover_text(e);
        } else if let Some(Ok(s)) = &db.schema {
            r.on_hover_text(s.version.clone());
        }
    }
    t.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        if widgets::icon_toggle(
            ui,
            crate::icons::Icon::Minimize,
            theme::text_secondary(),
            false,
            "Hide",
            vec2(22.0, 22.0),
        )
        .clicked()
        {
            bus.push(Command::CloseWindow(WindowId::Database));
        }
        if ui
            .add(egui::Button::new("+ PostgreSQL").selected(db.pg_form.is_some()))
            .on_hover_text("Connect to a PostgreSQL server (uses psql on PATH)")
            .clicked()
        {
            act(bus, DbAction::TogglePostgresForm);
        }
        if ui
            .add(egui::Button::new("+ MySQL").selected(db.mysql_form.is_some()))
            .on_hover_text("Connect to a MySQL or MariaDB server (uses the mysql client on PATH)")
            .clicked()
        {
            act(bus, DbAction::ToggleMySqlForm);
        }
        if ui
            .add(egui::Button::new("+ SQLite").selected(db.sqlite_form.is_some()))
            .on_hover_text("Open a SQLite database file")
            .clicked()
        {
            act(bus, DbAction::ToggleSqliteForm);
        }
        if ui
            .add(egui::Button::new("History").selected(db.show_history))
            .on_hover_text("Queries run in this session")
            .clicked()
        {
            act(bus, DbAction::ToggleHistory);
        }
        if ui
            .button("↻ Refresh")
            .on_hover_text("Rescan the project and reload the schema")
            .clicked()
        {
            act(bus, DbAction::Refresh);
        }
        let can = db.current.is_some() && !db.running && !db.sql.trim().is_empty();
        if ui
            .add_enabled(
                can,
                egui::Button::new(RichText::new("▶ Run").color(theme::success())),
            )
            .on_hover_text(
                "Run everything (Ctrl+Shift+Enter); Ctrl+Enter runs the statement at the caret",
            )
            .clicked()
        {
            act(bus, DbAction::Run);
        }
        if db.running {
            ui.add(egui::Spinner::new().size(12.0));
        }
    });
}

fn tables(ui: &mut Ui, db: &DatabaseState, bus: &mut CommandBus) {
    let r = ui.max_rect();
    let (head, _) = ui.allocate_exact_size(vec2(r.width(), 28.0), Sense::hover());
    let schema = match &db.schema {
        Some(Ok(s)) => s,
        Some(Err(e)) => {
            ui.add(
                egui::Label::new(
                    RichText::new(e)
                        .color(theme::error())
                        .font(theme::ui_font(12.0)),
                )
                .wrap(),
            );
            return;
        }
        None => return,
    };
    ui.painter().text(
        pos2(head.left() + 12.0, head.center().y),
        Align2::LEFT_CENTER,
        format!("Schema · {} tables", schema.tables.len()),
        theme::ui_font(12.0),
        theme::text_secondary(),
    );
    // PostgreSQL: one level per schema; others: the tables directly.
    let mut groups: Vec<(&str, Vec<&daedalus_core::database::Table>)> = Vec::new();
    for t in &schema.tables {
        match groups.iter_mut().find(|(s, _)| *s == t.schema) {
            Some((_, v)) => v.push(t),
            None => groups.push((&t.schema, vec![t])),
        }
    }
    ScrollArea::vertical()
        .id_salt("db_tables")
        .auto_shrink(false)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (sname, list) in groups {
                let mut indent = 0.0;
                if !sname.is_empty() {
                    let key = format!("schema:{sname}");
                    let open = db.expanded.contains(&key);
                    if tree_row(
                        ui,
                        0.0,
                        Some(open),
                        sname,
                        &format!("{} tables", list.len()),
                        theme::accent(),
                    )
                    .clicked()
                    {
                        act(bus, DbAction::ToggleTable(key));
                    }
                    if !open {
                        continue;
                    }
                    indent = 14.0;
                }
                for t in list {
                    let key = t.key();
                    let open = db.expanded.contains(&key);
                    let extra = match (t.view, t.rows) {
                        (true, _) => "view".to_owned(),
                        (false, Some(n)) if n > 100_000 => "100k+ rows".to_owned(),
                        (false, Some(n)) => format!("{n} rows"),
                        _ => String::new(),
                    };
                    let color = if t.view {
                        theme::syntax::ty()
                    } else {
                        theme::text_emphasis()
                    };
                    let resp = tree_row(ui, indent, Some(open), &t.name, &extra, color)
                        .on_hover_text("Click: columns and indexes · Double-click: query");
                    if resp.double_clicked() {
                        act(
                            bus,
                            DbAction::QueryTable {
                                schema: t.schema.clone(),
                                name: t.name.clone(),
                            },
                        );
                    } else if resp.clicked() {
                        act(bus, DbAction::ToggleTable(key));
                    }
                    if !open {
                        continue;
                    }
                    for c in &t.columns {
                        let ty = if c.not_null {
                            format!("{} not null", c.ty)
                        } else {
                            c.ty.clone()
                        };
                        leaf(
                            ui,
                            indent,
                            if c.primary_key { "🔑" } else { "·" },
                            &c.name,
                            &ty.to_lowercase(),
                        );
                    }
                    for i in &t.indexes {
                        let what = if i.unique {
                            format!("unique ({})", i.columns)
                        } else {
                            format!("({})", i.columns)
                        };
                        leaf(ui, indent, "⚡", &i.name, &what);
                    }
                }
            }
        });
}

/// A tree row with a disclosure arrow, a name and a right-aligned note.
fn tree_row(
    ui: &mut Ui,
    indent: f32,
    open: Option<bool>,
    name: &str,
    note: &str,
    color: egui::Color32,
) -> egui::Response {
    let (row, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(row, 0.0, theme::hover());
    }
    let p = ui.painter();
    if let Some(open) = open {
        p.text(
            pos2(row.left() + 14.0 + indent, row.center().y),
            Align2::CENTER_CENTER,
            if open { "▾" } else { "▸" },
            theme::ui_font(11.0),
            theme::text_secondary(),
        );
    }
    let name_r = p.text(
        pos2(row.left() + 26.0 + indent, row.center().y),
        Align2::LEFT_CENTER,
        name,
        theme::ui_font(13.0),
        color,
    );
    if name_r.right() + 70.0 < row.right() {
        p.text(
            pos2(row.right() - 10.0, row.center().y),
            Align2::RIGHT_CENTER,
            note,
            theme::ui_font(11.0),
            theme::text_dim(),
        );
    }
    resp
}

/// A column or index line under an open table.
fn leaf(ui: &mut Ui, indent: f32, mark: &str, name: &str, detail: &str) {
    let (cr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 20.0), Sense::hover());
    let p = ui.painter();
    p.text(
        pos2(cr.left() + 34.0 + indent, cr.center().y),
        Align2::CENTER_CENTER,
        mark,
        theme::ui_font(10.0),
        theme::accent(),
    );
    let n = p.text(
        pos2(cr.left() + 44.0 + indent, cr.center().y),
        Align2::LEFT_CENTER,
        name,
        theme::mono(12.0),
        theme::text(),
    );
    p.text(
        pos2(n.right() + 8.0, cr.center().y),
        Align2::LEFT_CENTER,
        detail,
        theme::mono(11.0),
        theme::text_dim(),
    );
}

fn history(ui: &mut Ui, db: &DatabaseState, bus: &mut CommandBus) {
    let r = ui.max_rect();
    let mut u = ui.new_child(egui::UiBuilder::new().max_rect(r.shrink2(vec2(12.0, 8.0))));
    u.horizontal(|ui| {
        widgets::text(
            ui,
            format!("History · {} queries this session", db.history.len()),
            theme::semibold(12.0),
            theme::text_secondary(),
        );
        if ui.small_button("Clear").clicked() {
            act(bus, DbAction::ClearHistory);
        }
    });
    ScrollArea::vertical()
        .id_salt("db_history")
        .auto_shrink(false)
        .show(&mut u, |ui| {
            if db.history.is_empty() {
                widgets::text(
                    ui,
                    "Nothing run yet.",
                    theme::ui_font(12.0),
                    theme::text_dim(),
                );
            }
            for (i, h) in db.history.iter().enumerate().rev() {
                let (outcome, color) = match &h.outcome {
                    Ok(s) => (s.as_str(), theme::text_dim()),
                    Err(e) => (e.as_str(), theme::error()),
                };
                let first = h.sql.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
                let resp = ui
                    .add(
                        egui::Button::new(
                            RichText::new(first)
                                .font(theme::mono(12.0))
                                .color(theme::text()),
                        )
                        .frame(false),
                    )
                    .on_hover_text(format!("{}\n\nClick: put it back in the console", h.sql));
                if resp.clicked() {
                    act(bus, DbAction::UseHistory(i));
                }
                widgets::text(
                    ui,
                    format!("    {} · {outcome} · {} ms", h.target, h.elapsed_ms),
                    theme::ui_font(11.0),
                    color,
                );
                ui.add_space(4.0);
            }
        });
}

fn results(ui: &mut Ui, db: &DatabaseState, bus: &mut CommandBus) {
    let r = ui.max_rect();
    let foot = Rect::from_min_max(pos2(r.left(), r.bottom() - FOOT_H), r.max);
    ui.painter().hline(
        foot.x_range(),
        foot.top() + 0.5,
        Stroke::new(1.0, theme::border()),
    );
    let body = Rect::from_min_max(r.min, pos2(r.right(), foot.top()));
    let res = match &db.result {
        None => {
            ui.painter().text(
                body.center(),
                Align2::CENTER_CENTER,
                "Run a query to see results",
                theme::ui_font(13.0),
                theme::text_secondary(),
            );
            return;
        }
        Some(Err(e)) => {
            let mut e_ui = ui.new_child(egui::UiBuilder::new().max_rect(body.shrink(12.0)));
            e_ui.add(
                egui::Label::new(
                    RichText::new(e)
                        .font(theme::mono(12.0))
                        .color(theme::error()),
                )
                .wrap(),
            );
            return;
        }
        Some(Ok(res)) => res,
    };
    let summary = match (res.columns.is_empty(), res.affected) {
        (true, Some(n)) => format!(
            "{n} row{} affected · {} ms",
            if n == 1 { "" } else { "s" },
            res.elapsed_ms
        ),
        _ => format!(
            "{}{} row{} · {} ms{}",
            res.rows.len(),
            if res.truncated { "+" } else { "" },
            if res.rows.len() == 1 { "" } else { "s" },
            res.elapsed_ms,
            res.affected
                .map(|n| format!(" · {n} changed"))
                .unwrap_or_default()
        ),
    };
    ui.painter().text(
        pos2(foot.left() + 12.0, foot.center().y),
        Align2::LEFT_CENTER,
        summary,
        theme::ui_font(12.0),
        theme::text_dim(),
    );
    if res.columns.is_empty() {
        return;
    }
    let mut fui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(foot.shrink2(vec2(10.0, 2.0)))
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
    );
    if fui
        .small_button("Copy Markdown")
        .on_hover_text("The grid as a Markdown table")
        .clicked()
    {
        fui.ctx()
            .copy_text(daedalus_core::database::to_markdown(res));
    }
    if fui
        .small_button("Copy CSV")
        .on_hover_text("The grid as CSV")
        .clicked()
    {
        fui.ctx().copy_text(daedalus_core::database::to_csv(res));
    }
    // Column widths from the header and the first rows.
    let font = theme::mono(12.5);
    let width_of = |s: &str| {
        ui.painter()
            .layout_no_wrap(s.to_owned(), font.clone(), theme::text())
            .size()
            .x
    };
    let widths: Vec<f32> = (0..res.columns.len())
        .map(|c| {
            let mut w = width_of(&res.columns[c]);
            for row in res.rows.iter().take(50) {
                w = w.max(width_of(row.get(c).map_or("", String::as_str)));
            }
            (w + 28.0).clamp(60.0, 320.0)
        })
        .collect();
    let total: f32 = widths.iter().sum();
    let mut gui = ui.new_child(egui::UiBuilder::new().max_rect(body));
    ScrollArea::both()
        .id_salt("db_grid")
        .auto_shrink(false)
        .show(&mut gui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let (head, _) =
                ui.allocate_exact_size(vec2(total.max(body.width()), GRID_ROW_H), Sense::hover());
            ui.painter().rect_filled(head, 0.0, theme::bg_card());
            let mut x = head.left();
            for (i, (c, w)) in res.columns.iter().zip(&widths).enumerate() {
                let cell = Rect::from_min_size(pos2(x, head.top()), vec2(*w, GRID_ROW_H));
                let resp = ui
                    .interact(cell, ui.scope_id().with(("db_sort", i)), Sense::click())
                    .on_hover_text("Sort by this column (again: descending)");
                if resp.hovered() {
                    ui.painter().rect_filled(cell, 0.0, theme::hover());
                }
                if resp.clicked() {
                    act(bus, DbAction::Sort(i));
                }
                let arrow = match db.sort {
                    Some((s, false)) if s == i => " ▲",
                    Some((s, true)) if s == i => " ▼",
                    _ => "",
                };
                ui.painter().text(
                    pos2(x + 12.0, head.center().y),
                    Align2::LEFT_CENTER,
                    format!("{c}{arrow}"),
                    theme::semibold(12.0),
                    theme::text_secondary(),
                );
                x += w;
            }
            for (i, row) in res.rows.iter().enumerate() {
                let (rr, resp) = ui
                    .allocate_exact_size(vec2(total.max(body.width()), GRID_ROW_H), Sense::hover());
                if !ui.is_rect_visible(rr) {
                    continue;
                }
                let p = ui.painter();
                if resp.hovered() {
                    p.rect_filled(rr, 0.0, theme::hover());
                } else if i % 2 == 1 {
                    p.rect_filled(rr, 0.0, theme::bg_editor().gamma_multiply(1.15));
                }
                p.hline(
                    rr.x_range(),
                    rr.bottom() - 0.5,
                    Stroke::new(1.0, theme::bg_card()),
                );
                let mut x = rr.left();
                for (v, w) in row.iter().zip(&widths) {
                    let color = if v == "NULL" {
                        theme::text_dim()
                    } else {
                        theme::text()
                    };
                    let cell = Rect::from_min_size(pos2(x, rr.top()), vec2(*w, GRID_ROW_H));
                    p.with_clip_rect(cell.shrink2(vec2(4.0, 0.0)).intersect(p.clip_rect()))
                        .text(
                            pos2(x + 12.0, rr.center().y),
                            Align2::LEFT_CENTER,
                            v,
                            font.clone(),
                            color,
                        );
                    x += w;
                }
            }
        });
}

const FORM_H: f32 = 76.0;

/// New MySQL connection: host, port, user, password, database; Connect.
/// Returns the height it took.
fn mysql_form(ui: &mut Ui, rest: Rect, form: &MySqlConn, bus: &mut CommandBus) -> f32 {
    let r = Rect::from_min_size(rest.min, vec2(rest.width(), FORM_H));
    ui.painter().rect_filled(r, 0.0, theme::bg_bar());
    ui.painter().hline(
        r.x_range(),
        r.bottom() - 0.5,
        Stroke::new(1.0, theme::border()),
    );
    let mut f = form.clone();
    let mut changed = false;
    let mut connect = false;
    let mut cancel = false;
    let mut u = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(r.shrink2(vec2(12.0, 8.0)))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    u.set_clip_rect(r);
    widgets::text(
        &mut u,
        "New MySQL / MariaDB connection (the password is kept for this session only)",
        theme::ui_font(12.0),
        theme::text_secondary(),
    );
    u.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let mut field = |ui: &mut Ui, label: &str, v: &mut String, w: f32, pw: bool| {
            ui.label(RichText::new(label).color(theme::text_dim()));
            let resp = ui.add(
                egui::TextEdit::singleline(v)
                    .id_salt(("mysql_form", label))
                    .desired_width(w)
                    .password(pw),
            );
            changed |= resp.changed();
            connect |= resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        };
        field(ui, "Host", &mut f.host, 120.0, false);
        let mut port = f.port.to_string();
        field(ui, "Port", &mut port, 50.0, false);
        if let Ok(p) = port.trim().parse() {
            f.port = p;
        } else if port.trim().is_empty() {
            f.port = 0;
        }
        field(ui, "User", &mut f.user, 90.0, false);
        let mut pw = f.password.clone().unwrap_or_default();
        field(ui, "Password", &mut pw, 100.0, true);
        f.password = (!pw.is_empty()).then_some(pw);
        field(ui, "Database", &mut f.database, 110.0, false);
        connect |= ui
            .add_enabled(
                f.validate().is_ok(),
                egui::Button::new(RichText::new("Connect").color(theme::success())),
            )
            .clicked();
        cancel = ui.button("Cancel").clicked();
    });
    if changed {
        act(bus, DbAction::SetMySqlForm(f));
    }
    if connect {
        act(bus, DbAction::AddMySql);
    } else if cancel {
        act(bus, DbAction::ToggleMySqlForm);
    }
    FORM_H
}

/// A one-line form row; returns the height it took.
fn form_frame(ui: &mut Ui, rest: Rect, h: f32, title: &str, body: impl FnOnce(&mut Ui)) -> f32 {
    let r = Rect::from_min_size(rest.min, vec2(rest.width(), h));
    ui.painter().rect_filled(r, 0.0, theme::bg_bar());
    ui.painter().hline(
        r.x_range(),
        r.bottom() - 0.5,
        Stroke::new(1.0, theme::border()),
    );
    let mut u = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(r.shrink2(vec2(12.0, 8.0)))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    u.set_clip_rect(r);
    widgets::text(&mut u, title, theme::ui_font(12.0), theme::text_secondary());
    u.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        body(ui);
    });
    h
}

/// New PostgreSQL connection: host, port, user, database, password for the
/// session or the name of an environment variable that holds it.
fn pg_form(ui: &mut Ui, rest: Rect, form: &PgConn, bus: &mut CommandBus) -> f32 {
    let mut f = form.clone();
    let (mut changed, mut connect, mut cancel) = (false, false, false);
    let h = form_frame(
        ui,
        rest,
        FORM_H,
        "New PostgreSQL connection (password: typed for this session, or an environment variable; never saved)",
        |ui| {
            let mut field = |ui: &mut Ui, label: &str, v: &mut String, w: f32, pw: bool| {
                ui.label(RichText::new(label).color(theme::text_dim()));
                let resp = ui.add(
                    egui::TextEdit::singleline(v)
                        .id_salt(("pg_form", label))
                        .desired_width(w)
                        .password(pw),
                );
                changed |= resp.changed();
                connect |= resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            };
            field(ui, "Host", &mut f.host, 110.0, false);
            let mut port = f.port.to_string();
            field(ui, "Port", &mut port, 44.0, false);
            f.port = port.trim().parse().unwrap_or(0);
            field(ui, "User", &mut f.user, 80.0, false);
            field(ui, "Database", &mut f.database, 90.0, false);
            let mut pw = f.password.clone().unwrap_or_default();
            field(ui, "Password", &mut pw, 90.0, true);
            f.password = (!pw.is_empty()).then_some(pw);
            field(ui, "or env var", &mut f.password_env, 110.0, false);
            connect |= ui
                .add_enabled(
                    f.validate().is_ok(),
                    egui::Button::new(RichText::new("Connect").color(theme::success())),
                )
                .clicked();
            cancel = ui.button("Cancel").clicked();
        },
    );
    if changed {
        act(bus, DbAction::SetPostgresForm(f));
    }
    if connect {
        act(bus, DbAction::AddPostgres);
    } else if cancel {
        act(bus, DbAction::TogglePostgresForm);
    }
    h
}

/// Open a SQLite file by path (relative to the project, or absolute).
fn sqlite_form(ui: &mut Ui, rest: Rect, path: &str, bus: &mut CommandBus) -> f32 {
    let mut p = path.to_owned();
    let (mut changed, mut open, mut cancel) = (false, false, false);
    let h = form_frame(ui, rest, FORM_H, "Open a SQLite database file", |ui| {
        ui.label(RichText::new("Path").color(theme::text_dim()));
        let resp = ui.add(
            egui::TextEdit::singleline(&mut p)
                .id_salt("sqlite_form")
                .hint_text("data/app.sqlite or /full/path.db")
                .desired_width(320.0),
        );
        changed = resp.changed();
        open = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        open |= ui
            .button(RichText::new("Open").color(theme::success()))
            .clicked();
        cancel = ui.button("Cancel").clicked();
    });
    if changed {
        act(bus, DbAction::SetSqliteForm(p));
    }
    if open {
        act(bus, DbAction::AddSqlite);
    } else if cancel {
        act(bus, DbAction::ToggleSqliteForm);
    }
    h
}

/// Shown when a server connection failed: type the password for this
/// session and reconnect.
fn password_bar(ui: &mut Ui, rest: Rect, bus: &mut CommandBus) -> f32 {
    let id = egui::Id::unique("db_session_password");
    let mut pw: String = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    let mut go = false;
    let h = form_frame(
        ui,
        rest,
        FORM_H,
        "Could not connect. If it needs a password, type it for this session (not saved):",
        |ui| {
            let resp = ui.add(
                egui::TextEdit::singleline(&mut pw)
                    .id_salt("db_pw")
                    .password(true)
                    .desired_width(200.0),
            );
            go = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            go |= ui.button("Reconnect").clicked();
        },
    );
    if go {
        act(bus, DbAction::SetPassword(std::mem::take(&mut pw)));
    }
    ui.data_mut(|d| d.insert_temp(id, pw));
    h
}
