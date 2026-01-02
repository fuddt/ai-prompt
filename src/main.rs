use std::io::{self, stdout};
use std::time::Duration;

use arboard::Clipboard;
use clap::Parser;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::ExecutableCommand;
use ratatui::prelude::*;
use ratatui::widgets::*;

mod templates;
use templates::TemplateKind;

/// A CLI/TUI tool to generate prompt templates for AI.
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// The type of template to generate (basic, agent, code, long)
    template: Option<String>,
}

fn main() -> io::Result<()> {
    let args = Args::parse();

    if let Some(template_name) = args.template {
        // CLI mode
        let kind = match template_name.as_str() {
            "basic" => Some(TemplateKind::Basic),
            "agent" => Some(TemplateKind::Agent),
            "code" => Some(TemplateKind::Code),
            "long" => Some(TemplateKind::Long),
            _ => None,
        };

        if let Some(kind) = kind {
            match kind.content() {
                Ok(content) => print!("{}", content),
                Err(e) => {
                    eprintln!("Error reading template: {}", e);
                    std::process::exit(1);
                }
            }
        } else {
            eprintln!("Error: Invalid template name '{}'", template_name);
            eprintln!("Available templates: basic, agent, code, long");
            std::process::exit(1);
        }
    } else {
        // TUI mode
        App::run()?;
    }

    Ok(())
}

struct App {
    should_quit: bool,
    state: ListState,
    items: &'static [TemplateKind],
}

impl App {
    fn new() -> Self {
        Self {
            should_quit: false,
            state: ListState::default(),
            items: TemplateKind::all(),
        }
    }

    pub fn run() -> io::Result<()> {
        let mut terminal = init_terminal()?;
        let mut app = App::new();
        app.state.select(Some(0));

        while !app.should_quit {
            terminal.draw(|frame| app.ui(frame))?;
            app.handle_events()?;
        }

        restore_terminal()?;
        Ok(())
    }

    fn ui(&mut self, frame: &mut Frame) {
        let items: Vec<ListItem> = self
            .items
            .iter()
            .map(|i| {
                let text = i.to_string();
                ListItem::new(text).style(Style::default().fg(Color::White))
            })
            .collect();

        let list = List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Select a prompt template"),
            )
            .highlight_style(
                Style::default()
                    .bg(Color::LightGreen)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol(">> ");

        frame.render_stateful_widget(list, frame.size(), &mut self.state);
    }

    fn handle_events(&mut self) -> io::Result<()> {
        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => {
                            self.should_quit = true;
                        }
                        KeyCode::Up | KeyCode::Char('k') => {
                            let i = match self.state.selected() {
                                Some(i) => {
                                    if i == 0 {
                                        self.items.len() - 1
                                    } else {
                                        i - 1
                                    }
                                }
                                None => 0,
                            };
                            self.state.select(Some(i));
                        }
                        KeyCode::Down | KeyCode::Char('j') => {
                            let i = match self.state.selected() {
                                Some(i) => {
                                    if i >= self.items.len() - 1 {
                                        0
                                    } else {
                                        i + 1
                                    }
                                }
                                None => 0,
                            };
                            self.state.select(Some(i));
                        }
                        KeyCode::Enter => {
                            if let Some(selected_index) = self.state.selected() {
                                let selected_template = self.items[selected_index];
                                self.should_quit = true;
                                restore_terminal()?; // Restore terminal before trying to print
                                match selected_template.content() {
                                    Ok(content) => {
                                        println!("{}", content); // Print content to stdout for debugging
                                        let mut clipboard = match Clipboard::new() {
                                            Ok(clipboard) => clipboard,
                                            Err(e) => {
                                                eprintln!("Error creating clipboard: {}", e);
                                                return Ok(());
                                            }
                                        };
                                        match clipboard.set_text(content) {
                                            Ok(_) => {
                                                eprintln!(
                                                    "Copied '{}' template to clipboard!",
                                                    selected_template
                                                );
                                            }
                                            Err(e) => {
                                                eprintln!("Error setting clipboard text: {}", e);
                                            }
                                        };
                                        // Add a short sleep to allow the clipboard to be set
                                        std::thread::sleep(std::time::Duration::from_millis(100));
                                    }
                                    Err(e) => {
                                        eprintln!("Error reading template '{}': {}", selected_template, e);
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        Ok(())
    }
}

fn init_terminal() -> io::Result<Terminal<impl Backend>> {
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout());
    let terminal = Terminal::new(backend)?;
    Ok(terminal)
}

fn restore_terminal() -> io::Result<()> {
    disable_raw_mode()?;
    stdout().execute(LeaveAlternateScreen)?;
    Ok(())
}