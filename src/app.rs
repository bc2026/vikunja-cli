use std::time::Duration;

use anyhow::{Context, Result};
use crossterm::{
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

use crate::{
    api::VikunjaClient,
    models::{CreateTaskRequest, Project, Task, UpdateTaskRequest},
    ui,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusPane {
    Projects,
    Tasks,
    Inspector,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Normal,
    CreateTask,
    Command,
    QuickSwitch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickSwitchTarget {
    Project(usize),
    Task(usize),
}

pub struct App {
    pub client: VikunjaClient,
    pub projects: Vec<Project>,
    pub tasks: Vec<Task>,
    pub project_index: usize,
    pub task_index: usize,
    pub focus: FocusPane,
    pub input_mode: InputMode,
    pub new_task_title: String,
    pub command_input: String,
    pub quick_switch_query: String,
    pub quick_switch_matches: Vec<QuickSwitchTarget>,
    pub quick_switch_index: usize,
    pub status_line: Option<String>,
    pub activity_label: String,
    should_quit: bool,
}

impl App {
    pub async fn bootstrap(client: VikunjaClient) -> Result<Self> {
        let mut app = Self {
            client,
            projects: Vec::new(),
            tasks: Vec::new(),
            project_index: 0,
            task_index: 0,
            focus: FocusPane::Projects,
            input_mode: InputMode::Normal,
            new_task_title: String::new(),
            command_input: String::new(),
            quick_switch_query: String::new(),
            quick_switch_matches: Vec::new(),
            quick_switch_index: 0,
            status_line: None,
            activity_label: "Idle".to_string(),
            should_quit: false,
        };

        app.refresh().await?;
        Ok(app)
    }

    pub fn selected_project_id(&self) -> Option<i64> {
        self.projects.get(self.project_index).map(|project| project.id)
    }

    pub fn selected_project_title(&self) -> Option<&str> {
        self.projects.get(self.project_index).map(|project| project.title.as_str())
    }

    pub fn selected_task(&self) -> Option<&Task> {
        self.tasks.get(self.task_index)
    }

    pub fn selected_task_title(&self) -> Option<&str> {
        self.tasks.get(self.task_index).map(|task| task.title.as_str())
    }

    pub fn open_task_count(&self) -> usize {
        self.tasks.iter().filter(|task| !task.done).count()
    }

    pub fn done_task_count(&self) -> usize {
        self.tasks.iter().filter(|task| task.done).count()
    }

    pub fn command_placeholder(&self) -> &'static str {
        "/new Draft task title | /done | /open | /refresh | /projects | /today"
    }

    pub fn command_hint(&self) -> &'static str {
        "slash commands: /new, /done, /open, /refresh, /projects, /today"
    }

    pub fn quick_switch_selected(&self) -> Option<QuickSwitchTarget> {
        self.quick_switch_matches.get(self.quick_switch_index).copied()
    }

    pub async fn refresh(&mut self) -> Result<()> {
        self.activity_label = "Syncing".to_string();
        self.projects = self.client.projects().await?;
        if self.project_index >= self.projects.len() && !self.projects.is_empty() {
            self.project_index = self.projects.len() - 1;
        }
        self.reload_tasks().await?;
        self.activity_label = "Synced".to_string();
        self.status_line = Some("Synced with Vikunja.".to_string());
        Ok(())
    }

    async fn reload_tasks(&mut self) -> Result<()> {
        self.tasks = self.client.tasks(self.selected_project_id()).await?;
        if self.task_index >= self.tasks.len() && !self.tasks.is_empty() {
            self.task_index = self.tasks.len() - 1;
        }
        if self.tasks.is_empty() {
            self.task_index = 0;
        }
        self.rebuild_quick_switch_matches();
        Ok(())
    }

    pub async fn run(mut self) -> Result<()> {
        enable_raw_mode().context("failed to enable raw mode")?;
        let mut stdout = std::io::stdout();
        execute!(stdout, EnterAlternateScreen).context("failed to enter alternate screen")?;

        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend).context("failed to initialize terminal ui")?;

        let result = self.event_loop(&mut terminal).await;

        disable_raw_mode().ok();
        execute!(terminal.backend_mut(), LeaveAlternateScreen).ok();
        terminal.show_cursor().ok();

        result
    }

    async fn event_loop(
        &mut self,
        terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
    ) -> Result<()> {
        while !self.should_quit {
            terminal.draw(|frame| ui::draw(frame, self))?;

            if event::poll(Duration::from_millis(200))? {
                let Event::Key(key) = event::read()? else {
                    continue;
                };

                if key.kind != KeyEventKind::Press {
                    continue;
                }

                match self.input_mode {
                    InputMode::Normal => self.handle_normal_key(key).await?,
                    InputMode::CreateTask => self.handle_create_key(key).await?,
                    InputMode::Command => self.handle_command_key(key).await?,
                    InputMode::QuickSwitch => self.handle_quick_switch_key(key).await?,
                }
            }
        }

        Ok(())
    }

    async fn handle_normal_key(&mut self, key: KeyEvent) -> Result<()> {
        match key {
            KeyEvent {
                code: KeyCode::Char('q'),
                modifiers: KeyModifiers::NONE,
                ..
            } => self.should_quit = true,
            KeyEvent {
                code: KeyCode::Char('r'),
                modifiers: KeyModifiers::NONE,
                ..
            } => {
                self.refresh().await?;
            }
            KeyEvent {
                code: KeyCode::Tab, ..
            } => {
                self.focus = match self.focus {
                    FocusPane::Projects => FocusPane::Tasks,
                    FocusPane::Tasks => FocusPane::Inspector,
                    FocusPane::Inspector => FocusPane::Projects,
                };
            }
            KeyEvent {
                code: KeyCode::Char('j'),
                modifiers: KeyModifiers::NONE,
                ..
            }
            | KeyEvent {
                code: KeyCode::Down,
                ..
            } => self.move_next().await?,
            KeyEvent {
                code: KeyCode::Char('k'),
                modifiers: KeyModifiers::NONE,
                ..
            }
            | KeyEvent {
                code: KeyCode::Up, ..
            } => self.move_previous().await?,
            KeyEvent {
                code: KeyCode::Enter,
                ..
            } => self.inspect_selected().await?,
            KeyEvent {
                code: KeyCode::Char('n'),
                modifiers: KeyModifiers::NONE,
                ..
            } => {
                self.input_mode = InputMode::CreateTask;
                self.new_task_title.clear();
                self.status_line = Some("Create a task in the selected project.".to_string());
            }
            KeyEvent {
                code: KeyCode::Char(' '),
                modifiers: KeyModifiers::NONE,
                ..
            } => {
                self.toggle_done().await?;
            }
            KeyEvent {
                code: KeyCode::Char('/'),
                modifiers: KeyModifiers::NONE,
                ..
            } => {
                self.input_mode = InputMode::Command;
                self.command_input = "/".to_string();
                self.status_line = Some("Command palette ready.".to_string());
            }
            KeyEvent {
                code: KeyCode::Char('k'),
                modifiers,
                ..
            } if modifiers.contains(KeyModifiers::CONTROL) => {
                self.input_mode = InputMode::QuickSwitch;
                self.quick_switch_query.clear();
                self.rebuild_quick_switch_matches();
                self.quick_switch_index = 0;
                self.status_line = Some("Quick switch opened.".to_string());
            }
            _ => {}
        }

        Ok(())
    }

    async fn handle_create_key(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Esc => {
                self.input_mode = InputMode::Normal;
                self.status_line = Some("Task creation cancelled.".to_string());
            }
            KeyCode::Enter => {
                let title = self.new_task_title.trim().to_string();
                let project_id = self
                    .selected_project_id()
                    .context("select a project before creating a task")?;

                if title.is_empty() {
                    self.status_line = Some("Task title cannot be empty.".to_string());
                    return Ok(());
                }

                self.activity_label = "Creating".to_string();
                self.client
                    .create_task(
                        project_id,
                        &CreateTaskRequest {
                            title,
                            description: String::new(),
                            priority: 0,
                        },
                    )
                    .await?;

                self.input_mode = InputMode::Normal;
                self.new_task_title.clear();
                self.reload_tasks().await?;
                self.activity_label = "Ready".to_string();
                self.status_line = Some("Task created.".to_string());
            }
            KeyCode::Backspace => {
                self.new_task_title.pop();
            }
            KeyCode::Char(ch) => {
                self.new_task_title.push(ch);
            }
            _ => {}
        }

        Ok(())
    }

    async fn handle_command_key(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Esc => {
                self.input_mode = InputMode::Normal;
                self.command_input.clear();
                self.status_line = Some("Command cancelled.".to_string());
            }
            KeyCode::Enter => {
                let command = self.command_input.trim().to_string();
                self.command_input.clear();
                self.input_mode = InputMode::Normal;
                self.run_command(command).await?;
            }
            KeyCode::Backspace => {
                self.command_input.pop();
            }
            KeyCode::Char(ch) => {
                self.command_input.push(ch);
            }
            _ => {}
        }

        Ok(())
    }

    async fn handle_quick_switch_key(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Esc => {
                self.input_mode = InputMode::Normal;
                self.quick_switch_query.clear();
                self.rebuild_quick_switch_matches();
                self.status_line = Some("Quick switch closed.".to_string());
            }
            KeyCode::Enter => {
                if let Some(target) = self.quick_switch_selected() {
                    self.apply_quick_switch_target(target).await?;
                    self.input_mode = InputMode::Normal;
                    self.quick_switch_query.clear();
                    self.rebuild_quick_switch_matches();
                }
            }
            KeyCode::Backspace => {
                self.quick_switch_query.pop();
                self.rebuild_quick_switch_matches();
            }
            KeyCode::Char('j') if key.modifiers.is_empty() && self.quick_switch_query.is_empty() => {
                self.move_quick_switch_next();
            }
            KeyCode::Char('k') if key.modifiers.is_empty() && self.quick_switch_query.is_empty() => {
                self.move_quick_switch_previous();
            }
            KeyCode::Down => self.move_quick_switch_next(),
            KeyCode::Up => self.move_quick_switch_previous(),
            KeyCode::Char(ch) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.quick_switch_query.push(ch);
                self.rebuild_quick_switch_matches();
            }
            _ => {}
        }

        Ok(())
    }

    async fn run_command(&mut self, command: String) -> Result<()> {
        let trimmed = command.trim();
        if trimmed.is_empty() || trimmed == "/" {
            self.status_line = Some("No command entered.".to_string());
            return Ok(());
        }

        let mut parts = trimmed.splitn(2, ' ');
        let verb = parts.next().unwrap_or_default();
        let rest = parts.next().unwrap_or("").trim();

        match verb {
            "/refresh" | "/sync" => {
                self.refresh().await?;
            }
            "/projects" => {
                self.focus = FocusPane::Projects;
                self.status_line = Some(format!("{} projects loaded.", self.projects.len()));
            }
            "/today" => {
                let lower_due = "today";
                if let Some(index) = self.tasks.iter().position(|task| {
                    task.title.to_lowercase().contains(lower_due)
                        || task
                            .due_date
                            .map(|date| date.date_naive() <= chrono::Local::now().date_naive())
                            .unwrap_or(false)
                }) {
                    self.task_index = index;
                    self.focus = FocusPane::Tasks;
                    self.status_line = Some("Jumped to today-focused task.".to_string());
                } else {
                    self.status_line = Some("No task matched today.".to_string());
                }
            }
            "/done" => {
                if self.selected_task().is_some() {
                    let task_done = self.selected_task().map(|task| task.done).unwrap_or(false);
                    if !task_done {
                        self.toggle_done().await?;
                    } else {
                        self.status_line = Some("Selected task is already done.".to_string());
                    }
                }
            }
            "/open" => {
                if let Some(task) = self.selected_task().cloned() {
                    if task.done {
                        let updated = self
                            .client
                            .update_task(
                                task.id,
                                &UpdateTaskRequest {
                                    title: task.title,
                                    description: task.description,
                                    done: false,
                                    priority: task.priority,
                                    percent_done: 0.0,
                                    project_id: task.project_id,
                                },
                            )
                            .await?;
                        if let Some(slot) = self.tasks.get_mut(self.task_index) {
                            *slot = updated;
                        }
                        self.status_line = Some("Task reopened.".to_string());
                    } else {
                        self.status_line = Some("Selected task is already open.".to_string());
                    }
                }
            }
            "/new" => {
                if !rest.is_empty() {
                    let project_id = self
                        .selected_project_id()
                        .context("select a project before creating a task")?;
                    self.client
                        .create_task(
                            project_id,
                            &CreateTaskRequest {
                                title: rest.to_string(),
                                description: String::new(),
                                priority: 0,
                            },
                        )
                        .await?;
                    self.reload_tasks().await?;
                    self.status_line = Some(format!("Created task: {}", rest));
                } else {
                    self.input_mode = InputMode::CreateTask;
                    self.status_line = Some("Type a task title.".to_string());
                }
            }
            _ => {
                self.status_line = Some(format!("Unknown command: {}", trimmed));
            }
        }

        Ok(())
    }

    fn rebuild_quick_switch_matches(&mut self) {
        let query = self.quick_switch_query.to_lowercase();
        let mut matches = Vec::new();

        for (index, project) in self.projects.iter().enumerate() {
            let haystack = format!("project {}", project.title.to_lowercase());
            if query.is_empty() || haystack.contains(&query) {
                matches.push(QuickSwitchTarget::Project(index));
            }
        }

        for (index, task) in self.tasks.iter().enumerate() {
            let haystack = format!(
                "task {} {}",
                task.title.to_lowercase(),
                task.description.to_lowercase()
            );
            if query.is_empty() || haystack.contains(&query) {
                matches.push(QuickSwitchTarget::Task(index));
            }
        }

        self.quick_switch_matches = matches;
        if self.quick_switch_index >= self.quick_switch_matches.len() {
            self.quick_switch_index = self.quick_switch_matches.len().saturating_sub(1);
        }
    }

    fn move_quick_switch_next(&mut self) {
        if self.quick_switch_index + 1 < self.quick_switch_matches.len() {
            self.quick_switch_index += 1;
        }
    }

    fn move_quick_switch_previous(&mut self) {
        if self.quick_switch_index > 0 {
            self.quick_switch_index -= 1;
        }
    }

    async fn apply_quick_switch_target(&mut self, target: QuickSwitchTarget) -> Result<()> {
        match target {
            QuickSwitchTarget::Project(index) => {
                self.project_index = index;
                self.focus = FocusPane::Projects;
                self.reload_tasks().await?;
                self.status_line = Some(format!(
                    "Switched to project: {}",
                    self.projects[index].title
                ));
            }
            QuickSwitchTarget::Task(index) => {
                self.task_index = index;
                self.focus = FocusPane::Tasks;
                self.status_line = Some(format!(
                    "Jumped to task: {}",
                    self.tasks[index].title
                ));
            }
        }

        Ok(())
    }

    async fn move_next(&mut self) -> Result<()> {
        match self.focus {
            FocusPane::Projects => {
                if self.project_index + 1 < self.projects.len() {
                    self.project_index += 1;
                    self.reload_tasks().await?;
                }
            }
            FocusPane::Tasks | FocusPane::Inspector => {
                if self.task_index + 1 < self.tasks.len() {
                    self.task_index += 1;
                }
            }
        }
        Ok(())
    }

    async fn move_previous(&mut self) -> Result<()> {
        match self.focus {
            FocusPane::Projects => {
                if self.project_index > 0 {
                    self.project_index -= 1;
                    self.reload_tasks().await?;
                }
            }
            FocusPane::Tasks | FocusPane::Inspector => {
                if self.task_index > 0 {
                    self.task_index -= 1;
                }
            }
        }
        Ok(())
    }

    async fn inspect_selected(&mut self) -> Result<()> {
        if let Some(task_id) = self.selected_task().map(|task| task.id) {
            self.activity_label = "Inspecting".to_string();
            let task = self.client.task(task_id).await?;
            if let Some(slot) = self.tasks.get_mut(self.task_index) {
                *slot = task;
            }
            self.focus = FocusPane::Inspector;
            self.activity_label = "Ready".to_string();
            self.status_line = Some("Loaded task details.".to_string());
        }
        Ok(())
    }

    async fn toggle_done(&mut self) -> Result<()> {
        let Some(task) = self.selected_task().cloned() else {
            return Ok(());
        };

        self.activity_label = if task.done {
            "Reopening".to_string()
        } else {
            "Completing".to_string()
        };

        let updated = self
            .client
            .update_task(
                task.id,
                &UpdateTaskRequest {
                    title: task.title,
                    description: task.description,
                    done: !task.done,
                    priority: task.priority,
                    percent_done: if task.done { 0.0 } else { 1.0 },
                    project_id: task.project_id,
                },
            )
            .await?;

        if let Some(slot) = self.tasks.get_mut(self.task_index) {
            *slot = updated;
        }

        self.activity_label = "Ready".to_string();
        self.status_line = Some("Task state updated.".to_string());
        Ok(())
    }
}
