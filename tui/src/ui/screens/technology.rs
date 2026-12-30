//! Vista de una tecnología: ficha con logotipo ampliado, su ruta de
//! aprendizaje y, en otra pestaña, todo su material por secciones.
//!
//! Con ancho suficiente la ficha ocupa una columna; si no, se convierte en
//! una cabecera y la lista usa todo el ancho.

use ratatui::Frame;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::explorer::{LevelFilter, Order, Section, StatusFilter, TechnologyView};
use crate::app::{App, QuickTarget};
use crate::domain::Document;
use crate::route::{Availability, Lesson, LessonState, Module};
use crate::technology::TechnologyId;
use crate::technology::classify::names_folder;
use crate::technology::library::Shelf;

use super::hub::actions;
use super::widgets::{learning_badge, relative_day, search_bar, state_badge, state_color, tabs};
use crate::ui::UiState;
use crate::ui::components::{
    self, Row, card_height, empty_state, field, fit, fit_spans, justify, list, pad, progress,
    take_bottom, take_top, text_width, wrap,
};
use crate::ui::logos::{self, Size};
use crate::ui::mouse;
use crate::ui::theme::{Theme, glyph};

pub fn draw(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    _ui: &UiState,
    theme: &Theme,
    id: TechnologyId,
) {
    let Some(shelf) = app.shelf(id) else {
        return;
    };
    if area.width >= 106 && area.height >= 24 {
        // El logotipo ampliado manda en el ancho de la columna.
        let large = area.width >= 146 && area.height >= 34;
        let width = if large { 48 } else { 34 };
        let side = Rect { width, ..area };
        let main = Rect {
            x: area.x + width + 3,
            width: area.width - width - 3,
            ..area
        };
        profile(frame, side, app, shelf, large, theme);
        contents(frame, main, app, shelf, theme);
    } else {
        let rest = banner(frame, area, app, shelf, theme);
        contents(frame, rest, app, shelf, theme);
    }
}

fn contents(frame: &mut Frame, area: Rect, app: &App, shelf: &Shelf, theme: &Theme) {
    let on_route = app.technology.view == TechnologyView::Route;
    let (bar, body) = take_top(area, if area.height >= 20 { 2 } else { 1 });
    let material = format!("Material {}", shelf.progress().1);
    tabs(
        frame,
        bar,
        &[("Ruta", on_route), (&material, !on_route)],
        theme,
    );
    if on_route {
        route(frame, body, app, shelf, theme);
    } else {
        library(frame, body, app, shelf, theme);
    }
}

/// Módulos y lecciones en orden, con su estado.
fn route(frame: &mut Frame, area: Rect, app: &App, shelf: &Shelf, theme: &Theme) {
    let Some(route) = app.route(shelf.id) else {
        return;
    };
    let visible = app.route_lessons(shelf.id);
    let searching = app.search_mode || !app.technology.query.is_empty();
    let area = if searching {
        let (search, rest) = take_top(area, 2);
        search_bar(
            frame,
            search,
            theme,
            &app.technology.query,
            app.search_mode,
            "Buscar una lección…",
            visible.len(),
        );
        rest
    } else {
        area
    };
    if visible.is_empty() {
        empty_state(
            frame,
            area,
            theme,
            "Ninguna lección coincide",
            "Esc limpia la búsqueda.",
        );
        return;
    }
    let current = app.route_selected(shelf.id);
    let next = route.next().map(|lesson| lesson.key);
    let width = (area.width as usize).saturating_sub(3);
    let roomy = area.height >= 16;
    let mut rows = Vec::new();
    let mut selected = None;
    let mut stage = None;
    for (index, module) in route.modules.iter().enumerate() {
        let lessons: Vec<&Lesson> = module
            .lessons
            .iter()
            .filter(|lesson| visible.contains(&lesson.key))
            .collect();
        if lessons.is_empty() {
            continue;
        }
        if stage != Some(module.spec.stage) {
            if stage.is_some() && roomy {
                rows.push(Row::new(Vec::new()).fixed());
            }
            stage = Some(module.spec.stage);
            let title = module.spec.stage.label().to_uppercase();
            let rule = width.saturating_sub(text_width(&title) + 4);
            rows.push(
                Row::new(vec![
                    Span::styled(title, theme.section()),
                    Span::raw(" "),
                    Span::styled(glyph::HRULE.repeat(rule), theme.rule()),
                ])
                .fixed(),
            );
        }
        rows.push(module_row(index, module, theme).fixed());
        for lesson in lessons {
            if current == Some(lesson.key) {
                selected = Some(rows.len());
            }
            rows.push(lesson_row(
                app,
                lesson,
                module.locked(),
                next == Some(lesson.key),
                theme,
            ));
        }
    }
    list(frame, area, theme, rows, selected, true);
}

fn module_row(index: usize, module: &Module, theme: &Theme) -> Row {
    let (done, total) = module.progress();
    let right = if total == 0 {
        vec![Span::styled("por documentar", theme.faint())]
    } else if module.locked() && done < total {
        vec![Span::styled(
            format!("cerrado · faltan {} lecciones", module.missing_before),
            theme.faint(),
        )]
    } else {
        vec![Span::styled(
            format!("{done}/{total}"),
            if done == total {
                theme.success()
            } else {
                theme.muted()
            },
        )]
    };
    Row::new(vec![
        Span::styled(format!("{:02} ", index + 1), theme.muted()),
        Span::styled(module.spec.title, theme.strong()),
    ])
    .right(right)
}

fn lesson_row(app: &App, lesson: &Lesson, locked: bool, next: bool, theme: &Theme) -> Row {
    let missing = !lesson.is_available();
    let dim = missing || (locked && lesson.state == LessonState::Pending);
    let mut left = vec![
        Span::raw("   "),
        state_badge(lesson.state, theme),
        Span::styled(format!(" {}  ", lesson.key.number()), theme.faint()),
        Span::styled(
            lesson.key.spec().title,
            if dim { theme.faint() } else { theme.text() },
        ),
    ];
    if next {
        left.push(Span::styled("  siguiente", theme.info()));
    }
    let mut right = Vec::new();
    if lesson.review {
        right.push(Span::styled(
            format!("{} ", glyph::REVIEW),
            Style::default().fg(theme.purple),
        ));
    }
    if !lesson.exercises.is_empty() {
        right.push(Span::styled(
            format!(
                "{}{}/{}  ",
                glyph::POINTER,
                lesson.solved(),
                lesson.exercises.len()
            ),
            Style::default().fg(theme.aqua),
        ));
    }
    let minutes = lesson
        .readings
        .iter()
        .filter(|reading| reading.primary)
        .find_map(|reading| app.document(reading.document))
        .map(|document| document.reading_minutes.max(1))
        .or(lesson.quiz.as_ref().map(|quiz| i64::from(quiz.minutes)));
    right.push(Span::styled(
        match (lesson.availability(), minutes) {
            (Availability::Missing, _) => "sin contenido".to_string(),
            (Availability::PracticeOnly, _) => "solo práctica".to_string(),
            (_, Some(minutes)) => format!("{minutes:>3} min"),
            _ => String::new(),
        },
        theme.faint(),
    ));
    Row::new(left).right(right)
}

fn title(shelf: &Shelf, theme: &Theme) -> Vec<Span<'static>> {
    let mut spans = vec![Span::styled(shelf.id.name(), theme.title())];
    if shelf.favorite {
        spans.push(Span::styled(
            format!(" {}", glyph::STAR),
            Style::default().fg(theme.warning),
        ));
    }
    spans
}

/// Reparto de documentos por estado; omite los que están a cero.
fn states(shelf: &Shelf, theme: &Theme) -> Vec<Span<'static>> {
    let mut spans: Vec<Span> = Vec::new();
    for (count, label, color) in [
        (shelf.pending, "pendiente", theme.fg),
        (shelf.in_progress, "en curso", theme.blue),
        (shelf.review, "por repasar", theme.purple),
        (shelf.learned, "aprendido", theme.green),
    ] {
        if count == 0 {
            continue;
        }
        if !spans.is_empty() {
            spans.push(Span::styled(format!(" {} ", glyph::SEP), theme.faint()));
        }
        spans.push(Span::styled(
            // «en curso» y «por repasar» no cambian con la cantidad.
            if count > 1 && !label.contains(' ') {
                format!("{count} {label}s")
            } else {
                format!("{count} {label}")
            },
            Style::default().fg(color),
        ));
    }
    spans
}

/// Lecciones completadas de las que tienen contenido.
fn progress_line(app: &App, shelf: &Shelf, width: usize, theme: &Theme) -> Vec<Span<'static>> {
    let Some(route) = app.route(shelf.id) else {
        return Vec::new();
    };
    let (done, total) = route.progress();
    let label = format!("  {done}/{total}");
    let mut spans = progress(
        route.ratio(),
        width.saturating_sub(text_width(&label)).min(30),
        theme.green,
        theme,
    );
    spans.push(Span::styled(label, theme.muted()));
    spans
}

/// Columna izquierda: logotipo, descripción, cifras y selección.
fn profile(frame: &mut Frame, area: Rect, app: &App, shelf: &Shelf, large: bool, theme: &Theme) {
    let wanted = if large { Size::Large } else { Size::Full };
    let size =
        logos::fitting(shelf.id, wanted, area.width, area.height / 2).unwrap_or(Size::Compact);
    let (_, height) = logos::measure(shelf.id, size);
    let (art, rest) = take_top(area, height + 1);
    logos::draw(frame, art, theme, shelf.id, size, theme.bg, false);

    let width = area.width as usize;
    let mut lines = vec![Line::from(title(shelf, theme))];
    for line in wrap(shelf.id.get().description, width) {
        lines.push(Line::from(Span::styled(line, theme.muted())));
    }
    lines.push(Line::from(""));
    let label = 13;
    let value = width - label;
    let mut last_activity = match shelf.last_activity {
        Some(at) => Span::styled(relative_day(at), theme.text()),
        None => Span::styled("todavía ninguna", theme.faint()),
    };
    if let Some(document) = shelf.last_document.and_then(|id| app.document(id)) {
        last_activity = Span::styled(
            fit(
                &format!("{} · {}", last_activity.content, document.title),
                value,
            ),
            theme.text(),
        );
    }
    if !shelf.is_empty() {
        lines.push(field(
            "lecciones",
            progress_line(app, shelf, value, theme),
            label,
            theme,
        ));
    }
    if let Some(route) = app.route(shelf.id) {
        let (done, total) = route.modules_done();
        if total > 0 {
            lines.push(field(
                "módulos",
                vec![Span::styled(format!("{done}/{total}"), theme.text())],
                label,
                theme,
            ));
        }
        let (solved, exercises) = route.exercises();
        if exercises > 0 {
            lines.push(field(
                "ejercicios",
                vec![Span::styled(
                    format!("{solved}/{exercises} en Code Lab"),
                    Style::default().fg(theme.aqua),
                )],
                label,
                theme,
            ));
        }
        lines.push(field(
            "dominio",
            vec![Span::styled(route.mastery().label(), theme.strong())],
            label,
            theme,
        ));
        if route.missing() > 0 {
            lines.push(field(
                "por escribir",
                vec![Span::styled(
                    format!("{} lecciones sin explicación", route.missing()),
                    theme.faint(),
                )],
                label,
                theme,
            ));
        }
    }
    let mut documents = vec![Span::styled(shelf.documents.to_string(), theme.text())];
    for (index, span) in states(shelf, theme).into_iter().enumerate() {
        if index == 0 {
            documents.push(Span::styled(format!(" {} ", glyph::SEP), theme.faint()));
        }
        documents.push(span);
    }
    for (index, line) in chunk(documents, value).into_iter().enumerate() {
        lines.push(field(
            if index == 0 { "documentos" } else { "" },
            line,
            label,
            theme,
        ));
    }
    lines.push(field("actividad", vec![last_activity], label, theme));
    lines.push(Line::from(""));
    for line in chunk(actions(app, theme, shelf.id), width) {
        lines.push(Line::from(fit_spans(line, width)));
    }
    let (facts, rest) = take_top(rest, lines.len() as u16 + 1);
    frame.render_widget(Paragraph::new(lines), facts);

    // Abajo, el detalle de lo seleccionado si queda sitio.
    let lines = selection(app, width, theme);
    let needed = card_height(lines.len() as u16);
    if !lines.is_empty() && rest.height + 1 >= needed {
        let (_, bottom) = take_bottom(rest, needed.min(rest.height));
        let body = components::card(frame, bottom, theme, "Selección", "", false);
        frame.render_widget(Paragraph::new(lines), body);
    }
}

/// Reparte en líneas los grupos separados por `·`, sin partir ninguno.
fn chunk(spans: Vec<Span<'static>>, width: usize) -> Vec<Vec<Span<'static>>> {
    let mut pieces: Vec<Vec<Span>> = vec![Vec::new()];
    let mut separators = Vec::new();
    for span in spans {
        if span.content.trim() == glyph::SEP {
            separators.push(span);
            pieces.push(Vec::new());
        } else if let Some(piece) = pieces.last_mut() {
            piece.push(span);
        }
    }
    let mut lines: Vec<Vec<Span>> = Vec::new();
    for (index, piece) in pieces.into_iter().enumerate() {
        let extra = components::spans_width(&piece) + 3;
        match lines.last_mut() {
            Some(line) if components::spans_width(line) + extra <= width => {
                line.push(separators[index - 1].clone());
                line.extend(piece);
            }
            _ => lines.push(piece),
        }
    }
    lines.retain(|line| !line.is_empty());
    lines
}

/// Qué es el elemento seleccionado: tipo de material y por qué está aquí.
fn selection(app: &App, width: usize, theme: &Theme) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    if app.technology.view == TechnologyView::Route {
        let lesson = app
            .technology
            .id
            .and_then(|id| app.route_selected(id))
            .and_then(|key| app.lesson(key));
        let Some(lesson) = lesson else {
            return lines;
        };
        let spec = lesson.key.spec();
        lines.push(Line::from(Span::styled(
            fit(&format!("{} {}", lesson.key.number(), spec.title), width),
            theme.strong(),
        )));
        lines.push(Line::from(vec![
            state_badge(lesson.state, theme),
            Span::styled(
                format!(" {}", lesson.state.label()),
                Style::default().fg(state_color(lesson.state, theme)),
            ),
        ]));
        for line in wrap(spec.summary, width).into_iter().take(3) {
            lines.push(Line::from(Span::styled(line, theme.muted())));
        }
        lines.push(Line::from(Span::styled(
            fit(&spec.concepts.join(" · "), width),
            theme.faint(),
        )));
        return lines;
    }
    match &app.technology.selected {
        Some(QuickTarget::Document(id)) => {
            let Some(document) = app.document(*id) else {
                return lines;
            };
            lines.push(Line::from(Span::styled(
                fit(&document.title, width),
                theme.strong(),
            )));
            lines.push(Line::from(Span::styled(
                fit(&document.path, width),
                theme.faint(),
            )));
            let mut facts = Vec::new();
            if let Some(profile) = app.library.profile(*id) {
                facts.push(profile.kind.label().to_string());
                if let Some(level) = profile.level {
                    facts.push(level.label().to_string());
                }
            }
            facts.push(format!("{} min", document.reading_minutes.max(1)));
            if let Some(evidence) = app.evidence(*id) {
                facts.push(evidence.label().to_string());
            }
            for line in wrap(&facts.join(" · "), width) {
                lines.push(Line::from(Span::styled(line, theme.muted())));
            }
            let excerpt = document.excerpt.trim();
            if document.is_stub || excerpt.is_empty() {
                lines.push(Line::from(Span::styled("documento vacío", theme.faint())));
            } else {
                for line in wrap(excerpt, width).into_iter().take(3) {
                    lines.push(Line::from(Span::styled(line, theme.muted())));
                }
            }
        }
        Some(QuickTarget::Lesson(id)) => {
            let lesson = app
                .library
                .shelves
                .iter()
                .flat_map(|shelf| &shelf.lessons)
                .find(|lesson| lesson.id == *id);
            if let Some(lesson) = lesson {
                lines.push(Line::from(Span::styled(
                    fit(&lesson.title, width),
                    theme.strong(),
                )));
                lines.push(Line::from(Span::styled(
                    fit(
                        &format!("lección con cuestionario · {} min", lesson.minutes),
                        width,
                    ),
                    Style::default().fg(theme.blue),
                )));
            }
        }
        Some(QuickTarget::Exercise(id)) => {
            let exercise = app
                .library
                .shelves
                .iter()
                .flat_map(|shelf| &shelf.exercises)
                .find(|exercise| exercise.id == *id);
            if let Some(exercise) = exercise {
                lines.push(Line::from(Span::styled(
                    fit(&exercise.title, width),
                    theme.strong(),
                )));
                lines.push(Line::from(Span::styled(
                    fit(&format!("problema con pruebas · {}", exercise.topic), width),
                    Style::default().fg(theme.aqua),
                )));
            }
        }
        _ => {}
    }
    lines
}

/// Cabecera para anchos medios y pequeños: logotipo y cifras en paralelo.
fn banner(frame: &mut Frame, area: Rect, app: &App, shelf: &Shelf, theme: &Theme) -> Rect {
    let size = if area.width >= 84 && area.height >= 26 {
        Some(Size::Full)
    } else if area.width >= 60 && area.height >= 18 {
        Some(Size::Compact)
    } else {
        None
    };
    let Some(size) = size else {
        let (header, rest) = take_top(area, 3);
        let mut left = vec![logos::mark(shelf.id, theme, false), Span::raw("  ")];
        left.extend(title(shelf, theme));
        let mut second = vec![Span::styled(
            format!("{} documentos  ", shelf.documents),
            theme.muted(),
        )];
        second.extend(states(shelf, theme));
        let width = header.width as usize;
        frame.render_widget(
            Paragraph::new(vec![
                justify(left, progress_line(app, shelf, 16, theme), width),
                Line::from(fit_spans(second, width)),
            ]),
            header,
        );
        return rest;
    };
    let (logo_width, logo_height) = logos::measure(shelf.id, size);
    let (header, rest) = take_top(area, logo_height.max(5) + 1);
    logos::draw(frame, header, theme, shelf.id, size, theme.bg, false);
    let text = Rect {
        x: header.x + logo_width + 3,
        width: header.width - logo_width - 3,
        ..header
    };
    let width = text.width as usize;
    let mut facts = vec![Span::styled(
        format!("{} documentos", shelf.documents),
        theme.strong(),
    )];
    let split = states(shelf, theme);
    if !split.is_empty() {
        facts.push(Span::styled(format!(" {} ", glyph::SEP), theme.faint()));
        facts.extend(split);
    }
    let mut bar = progress_line(app, shelf, width.saturating_sub(16).min(40), theme);
    if let Some(at) = shelf.last_activity {
        bar.push(Span::styled(
            format!("  {} {}", glyph::SEP, relative_day(at)),
            theme.faint(),
        ));
    }
    let mut lines = vec![
        Line::from(title(shelf, theme)),
        Line::from(Span::styled(
            fit(shelf.id.get().description, width),
            theme.muted(),
        )),
        Line::from(fit_spans(facts, width)),
        Line::from(fit_spans(bar, width)),
        Line::from(fit_spans(actions(app, theme, shelf.id), width)),
    ];
    if logo_height >= 7 {
        lines.insert(2, Line::from(""));
    }
    frame.render_widget(Paragraph::new(lines), text);
    rest
}

// ── Biblioteca ──────────────────────────────────────────────────────────

fn library(frame: &mut Frame, area: Rect, app: &App, shelf: &Shelf, theme: &Theme) {
    let state = &app.technology;
    let (search, body) = take_top(area, 1);
    let shown = state.items().count();
    search_bar(
        frame,
        search,
        theme,
        &state.query,
        app.search_mode,
        &format!("Buscar en {}…", shelf.id),
        shown,
    );
    let (filters, body) = take_top(body, 2);
    let filter = |key: &'static str, label: &'static str, value: &'static str, on: bool| {
        vec![
            Span::styled(format!("{key} "), theme.key()),
            Span::styled(label, theme.faint()),
            Span::styled(
                format!("{value}   "),
                if on {
                    Style::default().fg(theme.fg).add_modifier(Modifier::BOLD)
                } else {
                    theme.muted()
                },
            ),
        ]
    };
    let mut spans = filter(
        "s",
        "estado ",
        state.status.label(),
        state.status != StatusFilter::All,
    );
    spans.extend(filter(
        "d",
        "nivel ",
        state.level.label(),
        state.level != LevelFilter::All,
    ));
    spans.extend(filter(
        "o",
        "orden ",
        state.order.label(),
        state.order != Order::Natural,
    ));
    let total = shelf.progress().1;
    let count = if shown == total {
        Vec::new()
    } else {
        vec![Span::styled(format!("{shown} de {total}"), theme.muted())]
    };
    let width = filters.width as usize;
    frame.render_widget(
        Paragraph::new(justify(spans, count, width)),
        Rect {
            height: filters.height.min(1),
            ..filters
        },
    );
    for (key, text) in [
        ('s', format!("s estado {}", state.status.label())),
        ('d', format!("d nivel {}", state.level.label())),
        ('o', format!("o orden {}", state.order.label())),
    ] {
        if let Some(found) = mouse::find(frame, filters, &text) {
            mouse::press(found, KeyCode::Char(key));
        }
    }

    if shown == 0 {
        let folder = format!(
            "Pulsa n para crear la primera nota en {}/.",
            shelf.id.get().home
        );
        if state.filtered() {
            empty_state(
                frame,
                body,
                theme,
                "Nada coincide con estos filtros",
                "Esc los quita y vuelve a mostrar todo.",
            );
        } else {
            empty_state(
                frame,
                body,
                theme,
                &format!("Todavía no hay documentación de {}", shelf.id),
                &folder,
            );
        }
        return;
    }

    let mut rows = Vec::new();
    let mut selected = None;
    let width = body.width as usize - 3;
    for group in &state.groups {
        if !rows.is_empty() && body.height >= 16 {
            rows.push(Row::new(Vec::new()).fixed());
        }
        rows.push(heading(group.section, group.items.len(), width, theme).fixed());
        for item in &group.items {
            if state.selected.as_ref() == Some(item) {
                selected = Some(rows.len());
            }
            rows.push(item_row(app, shelf, item, width, theme));
        }
    }
    list(frame, body, theme, rows, selected, true);
}

fn heading(section: Section, count: usize, width: usize, theme: &Theme) -> Row {
    let title = section.label().to_uppercase();
    let count = count.to_string();
    let rule = width.saturating_sub(text_width(&title) + text_width(&count) + 3);
    let style = if section.is_lab() {
        Style::default().fg(theme.aqua).add_modifier(Modifier::BOLD)
    } else {
        theme.section()
    };
    Row::new(vec![
        Span::styled(title, style),
        Span::raw(" "),
        Span::styled(glyph::HRULE.repeat(rule), theme.rule()),
    ])
    .right(vec![Span::styled(count, theme.faint())])
}

fn item_row(app: &App, shelf: &Shelf, item: &QuickTarget, width: usize, theme: &Theme) -> Row {
    match item {
        QuickTarget::Document(id) => match app.document(*id) {
            Some(document) => document_row(document, shelf.id, width, theme),
            None => Row::new(Vec::new()),
        },
        QuickTarget::Lesson(id) => {
            let Some(lesson) = shelf.lessons.iter().find(|lesson| lesson.id == *id) else {
                return Row::new(Vec::new());
            };
            Row::new(vec![
                Span::styled(format!("{} ", glyph::LOCK), Style::default().fg(theme.blue)),
                Span::styled(lesson.title.clone(), theme.text()),
            ])
            .right(vec![
                Span::styled(
                    lesson.status.label(),
                    Style::default().fg(theme.lesson_status(lesson.status)),
                ),
                Span::styled(format!("  {:>3} min", lesson.minutes), theme.faint()),
            ])
        }
        QuickTarget::Exercise(id) => {
            let Some(exercise) = shelf.exercises.iter().find(|exercise| exercise.id == *id) else {
                return Row::new(Vec::new());
            };
            Row::new(vec![
                Span::styled(
                    format!("{} ", glyph::POINTER),
                    Style::default().fg(theme.aqua),
                ),
                Span::styled(exercise.title.clone(), theme.text()),
            ])
            .right(vec![
                Span::styled(
                    exercise.status.label(),
                    Style::default().fg(theme.exercise_status(exercise.status)),
                ),
                Span::styled(
                    format!("  {}", pad(exercise.difficulty.label(), 7)),
                    Style::default().fg(theme.difficulty(exercise.difficulty)),
                ),
            ])
        }
        _ => Row::new(Vec::new()),
    }
}

/// El título siempre entero; la carpeta ocupa solo lo que sobra.
fn document_row(document: &Document, id: TechnologyId, width: usize, theme: &Theme) -> Row {
    let mut left = vec![
        learning_badge(document.status, theme),
        Span::raw(" "),
        Span::styled(
            document.title.clone(),
            if document.is_stub {
                theme.faint()
            } else {
                theme.text()
            },
        ),
    ];
    if document.favorite {
        left.push(Span::styled(
            format!(" {}", glyph::STAR),
            Style::default().fg(theme.warning),
        ));
    }
    let time = if document.is_stub {
        "  vacío".to_string()
    } else {
        format!("  {:>3} min", document.reading_minutes.max(1))
    };
    let room = width.saturating_sub(components::spans_width(&left) + text_width(&time) + 2);
    let folder = trail(&document.path, id);
    let mut right = Vec::new();
    if room >= 8 && !folder.is_empty() {
        right.push(Span::styled(fit(&folder, room.min(48)), theme.faint()));
    }
    right.push(Span::styled(time, theme.faint()));
    Row::new(left).right(right)
}

/// Carpetas que sitúan el documento dentro de la tecnología, como mucho dos.
/// Un README ya se llama como su carpeta, así que esa se omite.
fn trail(path: &str, id: TechnologyId) -> String {
    let mut parts: Vec<&str> = path.split('/').collect();
    let file = parts.pop().unwrap_or("").to_lowercase();
    let home = parts
        .iter()
        .position(|folder| names_folder(Some(folder), id))
        .map_or(0, |index| index + 1);
    // Los README de la propia carpeta conservan de dónde vienen.
    if file == "readme.md" && parts.len() > home {
        parts.pop();
    } else if file == "readme.md" {
        parts.pop();
        return parts.join(" › ");
    }
    let skip = home.max(parts.len().saturating_sub(2)).min(parts.len());
    parts[skip..].join(" › ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trails_omit_what_the_screen_already_says() {
        let js = TechnologyId::parse("js").unwrap();
        for (path, expected) in [
            ("development/javascript/README.md", "development"),
            ("development/javascript/closures.md", ""),
            ("development/javascript/4 POO/readme.md", ""),
            (
                "development/javascript/3 Control/3 Ciclos/readme.md",
                "3 Control",
            ),
            ("development/javascript/a/b/c/x.md", "b › c"),
            ("notas/web/x.md", "notas › web"),
        ] {
            assert_eq!(trail(path, js), expected, "{path}");
        }
    }
}
