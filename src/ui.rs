use ratatui::{
    prelude::*,
    widgets::{Block, BorderType, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap},
};

use crate::app::{App, FocusPane, InputMode, QuickSwitchTarget};

pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();

    let theme_bg = Color::Rgb(20, 20, 22);
    let shell_bg = Color::Rgb(34, 34, 38);
    let accent = Color::Rgb(204, 204, 210);
    let accent_soft = Color::Rgb(78, 78, 84);
    let key_bg = Color::Rgb(94, 94, 102);
    let success = Color::Rgb(63, 185, 80);
    let text = Color::Rgb(228, 228, 232);
    let muted = Color::Rgb(130, 130, 138);
    let warning = Color::Rgb(255, 185, 77);
    let danger = Color::Rgb(255, 113, 113);

    frame.render_widget(Block::default().style(Style::default().bg(theme_bg)), area);

    let vertical = Layout::vertical(if app.input_mode == InputMode::Command {
        vec![
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(5),
            Constraint::Length(6),
        ]
    } else {
        vec![
            Constraint::Length(3),
            Constraint::Min(12),
            Constraint::Length(6),
        ]
    })
    .split(area);

    let (main_area, command_strip, footer_area) = if app.input_mode == InputMode::Command {
        (vertical[1], Some(vertical[2]), vertical[3])
    } else {
        (vertical[1], None, vertical[2])
    };

    let title = Paragraph::new(Line::from(vec![
        Span::styled("VIKUNJA ", Style::default().fg(text).add_modifier(Modifier::BOLD)),
        Span::styled("Command Workspace", Style::default().fg(muted).add_modifier(Modifier::BOLD)),
        Span::raw("   "),
        Span::styled("Calm terminal workspace inspired by Claude Code", Style::default().fg(muted)),
    ]))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(accent_soft))
            .style(Style::default().bg(shell_bg)),
    );
    frame.render_widget(title, vertical[0]);

    let columns = Layout::horizontal([
        Constraint::Percentage(24),
        Constraint::Percentage(42),
        Constraint::Percentage(34),
    ])
    .split(main_area);

    let project_items: Vec<ListItem> = app
        .projects
        .iter()
        .map(|project| {
            let is_selected = app.selected_project_id() == Some(project.id);
            let prefix = if is_selected { "● " } else { "  " };
            let title = format!("{prefix}{}", project.title);
            ListItem::new(Line::from(vec![Span::styled(
                title,
                Style::default().fg(if project.is_archived { muted } else { text }),
            )]))
        })
        .collect();

    let mut project_state = ListState::default().with_selected(Some(app.project_index));
    let project_title = pane_title("Projects", app.focus == FocusPane::Projects, accent, muted);
    let projects = List::new(project_items)
        .block(pane_block(project_title, app.focus == FocusPane::Projects, accent, shell_bg))
        .highlight_style(
            Style::default()
                .fg(text)
                .bg(accent_soft)
                .add_modifier(Modifier::BOLD),
        );
    frame.render_stateful_widget(projects, columns[0], &mut project_state);

    let task_items: Vec<ListItem> = app
        .tasks
        .iter()
        .map(|task| {
            let state_color = if task.done { success } else { warning };
            let due = task
                .due_date
                .map(|dt| dt.format("%b %d").to_string())
                .unwrap_or_else(|| "No due".to_string());

            ListItem::new(Line::from(vec![
                Span::styled(if task.done { "✓ " } else { "○ " }, Style::default().fg(state_color)),
                Span::styled(&task.title, Style::default().fg(text).add_modifier(Modifier::BOLD)),
                Span::styled("  ", Style::default().fg(muted)),
                Span::styled(due, Style::default().fg(muted)),
                Span::styled("  ", Style::default().fg(muted)),
                Span::styled(format!("p{}", task.priority), Style::default().fg(accent)),
            ]))
        })
        .collect();

    let mut task_state = ListState::default().with_selected(Some(app.task_index));
    let task_title = pane_title("Tasks", app.focus == FocusPane::Tasks, accent, muted);
    let tasks = List::new(task_items)
        .block(pane_block(task_title, app.focus == FocusPane::Tasks, accent, shell_bg))
        .highlight_style(
            Style::default()
                .fg(text)
                .bg(accent_soft)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▍");
    frame.render_stateful_widget(tasks, columns[1], &mut task_state);

    let detail_text = if let Some(task) = app.selected_task() {
        let labels = if task.labels.is_empty() {
            "No labels".to_string()
        } else {
            task.labels
                .iter()
                .map(|label| label.title.clone())
                .collect::<Vec<_>>()
                .join(", ")
        };

        vec![
            Line::from(vec![Span::styled(
                &task.title,
                Style::default().fg(text).add_modifier(Modifier::BOLD),
            )]),
            Line::from(vec![
                Span::styled(format!("#{}  ", task.id), Style::default().fg(accent)),
                Span::styled(format!("project {}  ", task.project_id), Style::default().fg(muted)),
                Span::styled(format!("p{}  ", task.priority), Style::default().fg(muted)),
                Span::styled(
                    if task.done { "Done" } else { "Open" },
                    Style::default().fg(if task.done { success } else { warning }),
                ),
            ]),
            Line::from(vec![
                Span::styled("labels  ", Style::default().fg(muted)),
                Span::styled(labels, Style::default().fg(text)),
            ]),
            Line::from(vec![Span::styled(
                if task.description.trim().is_empty() {
                    "No description provided."
                } else {
                    &task.description
                },
                Style::default().fg(text),
            )]),
        ]
    } else {
        vec![
            Line::from(vec![Span::styled(
                "No task selected",
                Style::default().fg(text).add_modifier(Modifier::BOLD),
            )]),
            Line::from(vec![Span::styled(
                "Pick a project and task to inspect details.",
                Style::default().fg(muted),
            )]),
        ]
    };

    let right_panels = Layout::vertical([Constraint::Percentage(68), Constraint::Percentage(32)]).split(columns[2]);

    let inspector_title = pane_title("Inspector", app.focus == FocusPane::Inspector, accent, muted);
    let inspector = Paragraph::new(detail_text)
        .wrap(Wrap { trim: false })
        .block(pane_block(
            inspector_title,
            app.focus == FocusPane::Inspector,
            accent,
            shell_bg,
        ));
    frame.render_widget(inspector, right_panels[0]);

    draw_shortcuts_panel(
        frame,
        right_panels[1],
        app,
        accent,
        accent_soft,
        shell_bg,
        text,
        muted,
        key_bg,
    );

    draw_footer(
        frame, footer_area, app, shell_bg, text, muted, success, warning, key_bg,
    );

    if let Some(strip) = command_strip {
        draw_command_strip(
            frame,
            strip,
            app,
            shell_bg,
            text,
            muted,
            danger,
            accent_soft,
        );
    }

    if app.input_mode == InputMode::CreateTask {
        let popup = centered_rect(62, 28, area);
        frame.render_widget(Clear, popup);
        let modal = Paragraph::new(vec![
            Line::from(vec![Span::styled(
                "New Task",
                Style::default().fg(text).add_modifier(Modifier::BOLD),
            )]),
            Line::from(""),
            Line::from(vec![
                Span::styled("Project  ", Style::default().fg(muted)),
                Span::styled(
                    app.selected_project_title().unwrap_or("No project selected"),
                    Style::default().fg(accent),
                ),
            ]),
            Line::from(""),
            Line::from(vec![Span::styled("Title", Style::default().fg(muted))]),
            Line::from(vec![Span::styled(
                if app.new_task_title.is_empty() {
                    "Start typing..."
                } else {
                    &app.new_task_title
                },
                Style::default().fg(text),
            )]),
            Line::from(""),
            Line::from(vec![Span::styled(
                app.status_line.as_deref().unwrap_or(""),
                Style::default().fg(warning),
            )]),
        ])
        .wrap(Wrap { trim: false })
        .block(
            Block::default()
                .title(" Create Task ")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(accent))
                .style(Style::default().bg(shell_bg)),
        );
        frame.render_widget(modal, popup);
    }

    if app.input_mode == InputMode::QuickSwitch {
        let popup = centered_rect(72, 48, area);
        frame.render_widget(Clear, popup);
        let rows = Layout::vertical([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(2),
        ])
        .split(popup);

        let prompt = Paragraph::new(Line::from(vec![
            Span::styled("Quick Switch", Style::default().fg(accent).add_modifier(Modifier::BOLD)),
            Span::raw("  "),
            Span::styled(
                if app.quick_switch_query.is_empty() {
                    "type to filter projects and tasks"
                } else {
                    &app.quick_switch_query
                },
                Style::default().fg(text),
            ),
        ]))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(accent))
                .style(Style::default().bg(shell_bg)),
        );
        frame.render_widget(prompt, rows[0]);

        let items: Vec<ListItem> = if app.quick_switch_matches.is_empty() {
            vec![ListItem::new(Line::from(vec![Span::styled(
                "No matching project or task",
                Style::default().fg(muted),
            )]))]
        } else {
            app.quick_switch_matches
                .iter()
                .map(|target| quick_switch_item(app, *target, text, muted, success, warning))
                .collect()
        };

        let mut state = ListState::default().with_selected(Some(app.quick_switch_index));
        let list = List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(Style::default().fg(accent_soft))
                    .style(Style::default().bg(shell_bg)),
            )
            .highlight_style(
                Style::default()
                    .fg(text)
                    .bg(accent_soft)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol("▍");
        frame.render_stateful_widget(list, rows[1], &mut state);

        let tip = Paragraph::new(shortcut_line(
            &[("type", "filter"), ("↑↓", "move"), ("enter", "select"), ("esc", "close")],
            key_bg,
            text,
            muted,
        ))
        .block(Block::default().style(Style::default().bg(shell_bg)));
        frame.render_widget(tip, rows[2]);
    }

}

fn draw_command_strip(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    shell_bg: Color,
    text: Color,
    muted: Color,
    danger: Color,
    border_muted: Color,
) {
    let feedback = app.status_line.as_deref().unwrap_or("");
    let feedback_style = if feedback.starts_with("Unknown command") {
        danger
    } else {
        muted
    };

    let mut lines = vec![
        Line::from(vec![
            Span::styled("/", Style::default().fg(muted).add_modifier(Modifier::BOLD)),
            Span::styled(
                app.command_input.strip_prefix('/').unwrap_or_default(),
                Style::default().fg(text),
            ),
        ]),
        shortcut_line(
            &[("enter", "run"), ("esc", "cancel"), ("/new", "task"), ("/today", "focus")],
            border_muted,
            text,
            muted,
        ),
    ];

    if !feedback.is_empty() {
        lines.push(Line::from(vec![Span::styled(
            feedback,
            Style::default().fg(feedback_style),
        )]));
    }

    let strip = Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .block(
            Block::default()
                .title(" Command ")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(border_muted))
                .style(Style::default().bg(shell_bg)),
        );
    frame.render_widget(strip, area);
}

fn draw_footer(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    shell_bg: Color,
    text: Color,
    muted: Color,
    success: Color,
    warning: Color,
    key_bg: Color,
) {
    let open_count = app.open_task_count().to_string();
    let done_count = app.done_task_count().to_string();

    let pills = Line::from(vec![
        pill(
            "PROJECT",
            app.selected_project_title().unwrap_or("None"),
            key_bg,
            text,
        ),
        Span::raw(" "),
        pill("TASK", app.selected_task_title().unwrap_or("None"), success, text),
        Span::raw(" "),
        pill("OPEN", &open_count, warning, text),
        Span::raw(" "),
        pill("DONE", &done_count, success, text),
        Span::raw(" "),
        pill("STATE", &app.activity_label, key_bg, text),
    ]);

    let shortcuts_row_a = shortcut_line(
        &[
            ("tab", "pane"),
            ("j/k", "move"),
            ("enter", "inspect"),
            ("/", "commands"),
            ("ctrl+k", "switch"),
        ],
        key_bg,
        text,
        muted,
    );
    let shortcuts_row_b = shortcut_line(
        &[
            ("n", "new"),
            ("space", "toggle"),
            ("r", "sync"),
            ("q", "quit"),
            ("↑↓", "list"),
        ],
        key_bg,
        text,
        muted,
    );
    let footer = Paragraph::new(vec![
        pills,
        shortcuts_row_a,
        shortcuts_row_b,
        Line::from(vec![Span::styled(
            app.status_line.as_deref().unwrap_or("Ready."),
            Style::default().fg(muted),
        )]),
    ])
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(Color::Rgb(56, 56, 62)))
            .style(Style::default().bg(shell_bg)),
    );

    frame.render_widget(footer, area);
}

fn draw_shortcuts_panel(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    accent: Color,
    _accent_soft: Color,
    shell_bg: Color,
    text: Color,
    muted: Color,
    key_bg: Color,
) {
    let mode_label = match app.input_mode {
        InputMode::Normal => "Normal",
        InputMode::CreateTask => "Create Task",
        InputMode::Command => "Command",
        InputMode::QuickSwitch => "Quick Switch",
    };

    let focus_label = match app.focus {
        FocusPane::Projects => "Projects",
        FocusPane::Tasks => "Tasks",
        FocusPane::Inspector => "Inspector",
    };

    let lines = vec![
        Line::from(vec![
            Span::styled("Mode  ", Style::default().fg(muted)),
            Span::styled(mode_label, Style::default().fg(accent).add_modifier(Modifier::BOLD)),
            Span::raw("  "),
            Span::styled("Focus  ", Style::default().fg(muted)),
            Span::styled(focus_label, Style::default().fg(text)),
        ]),
        Line::from(""),
        shortcut_line(
            &[
                ("tab", "pane"),
                ("j/k", "move"),
                ("enter", "inspect"),
                ("/", "commands"),
                ("ctrl+k", "switch"),
            ],
            key_bg,
            text,
            muted,
        ),
        shortcut_line(
            &[
                ("n", "new"),
                ("space", "toggle"),
                ("r", "sync"),
                ("q", "quit"),
                ("esc", "cancel"),
            ],
            key_bg,
            text,
            muted,
        ),
        shortcut_line(
            &[("type", "filter/title"), ("backspace", "edit"), ("enter", "run/save/jump"), ("esc", "cancel"), ("/today", "focus"), ("/new", "task")],
            key_bg,
            text,
            muted,
        ),
    ];

    let panel = Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .block(
            Block::default()
                .title(" Shortcuts ")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(Color::Rgb(56, 56, 62)))
                .style(Style::default().bg(shell_bg)),
        );
    frame.render_widget(panel, area);
}

fn quick_switch_item(
    app: &App,
    target: QuickSwitchTarget,
    text: Color,
    muted: Color,
    success: Color,
    warning: Color,
) -> ListItem<'static> {
    match target {
        QuickSwitchTarget::Project(index) => {
            let project = &app.projects[index];
            ListItem::new(Line::from(vec![
                Span::styled("▣ ", Style::default().fg(success)),
                Span::styled(project.title.clone(), Style::default().fg(text)),
                Span::raw("  "),
                Span::styled("project", Style::default().fg(muted)),
            ]))
        }
        QuickSwitchTarget::Task(index) => {
            let task = &app.tasks[index];
            ListItem::new(Line::from(vec![
                Span::styled(
                    if task.done { "✓ " } else { "○ " },
                    Style::default().fg(if task.done { success } else { warning }),
                ),
                Span::styled(task.title.clone(), Style::default().fg(text)),
                Span::raw("  "),
                Span::styled("task", Style::default().fg(muted)),
            ]))
        }
    }
}

fn pill<'a>(label: &'a str, value: &'a str, label_color: Color, value_color: Color) -> Span<'a> {
    Span::styled(
        format!(" {} {} ", label, value),
        Style::default()
            .fg(value_color)
            .bg(label_color)
            .add_modifier(Modifier::BOLD),
    )
}

fn shortcut_line(items: &[(&str, &str)], key_bg: Color, text: Color, muted: Color) -> Line<'static> {
    let mut spans: Vec<Span<'static>> = Vec::new();

    for (index, (key, label)) in items.iter().enumerate() {
        if index > 0 {
            spans.push(Span::raw("  "));
        }
        spans.push(Span::styled(
            format!(" {} ", key),
            Style::default()
                .fg(text)
                .bg(key_bg)
                .add_modifier(Modifier::BOLD),
        ));
        spans.push(Span::raw(" "));
        spans.push(Span::styled((*label).to_string(), Style::default().fg(muted)));
    }

    Line::from(spans)
}

fn pane_title<'a>(label: &'a str, focused: bool, accent: Color, muted: Color) -> Line<'a> {
    Line::from(vec![Span::styled(
        label,
        Style::default()
            .fg(if focused { accent } else { muted })
            .add_modifier(Modifier::BOLD),
    )])
}

fn pane_block<'a>(title: Line<'a>, focused: bool, accent: Color, bg: Color) -> Block<'a> {
    Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(if focused {
            accent
        } else {
            Color::Rgb(52, 52, 58)
        }))
        .style(Style::default().bg(bg))
}

fn centered_rect(horizontal: u16, vertical: u16, area: Rect) -> Rect {
    let vertical_layout = Layout::vertical([
        Constraint::Percentage((100 - vertical) / 2),
        Constraint::Percentage(vertical),
        Constraint::Percentage((100 - vertical) / 2),
    ])
    .split(area);

    Layout::horizontal([
        Constraint::Percentage((100 - horizontal) / 2),
        Constraint::Percentage(horizontal),
        Constraint::Percentage((100 - horizontal) / 2),
    ])
    .split(vertical_layout[1])[1]
}
