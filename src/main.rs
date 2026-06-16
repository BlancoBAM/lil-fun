mod app;
mod ui;

use anyhow::Result;
use app::{App, AppState, RunMode};
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    Terminal,
};
use std::{fs, io, process::{Command, Stdio}, time::{Duration, Instant}};
use tui_input::backend::crossterm::EventHandler;

#[tokio::main]
async fn main() -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();
    let res = run_app(&mut terminal, &mut app).await;

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("{:?}", err)
    }

    Ok(())
}

async fn run_app<B: Backend>(terminal: &mut Terminal<B>, app: &mut App) -> Result<()> {
    let tick_rate = Duration::from_millis(100);
    let mut last_tick = Instant::now();
    
    terminal.clear()?;

    loop {
        terminal.draw(|f| ui::render(f, app))?;

        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or_else(|| Duration::from_secs(0));
        
        if crossterm::event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                match app.state {
                    AppState::Menu => match key.code {
                        KeyCode::Char('q') => return Ok(()),
                        KeyCode::Char(c) if c.is_digit(10) => {
                            let digit = c.to_digit(10).unwrap() as usize;
                            if digit > 0 && digit <= app.packages.len() {
                                app.selected_index = digit - 1;
                                handle_selection(app, terminal).await?;
                            }
                        }
                        KeyCode::Down => app.next(),
                        KeyCode::Up => app.previous(),
                        KeyCode::Enter => {
                            handle_selection(app, terminal).await?;
                        }
                        _ => {}
                    },
                    AppState::Installing => {}
                    AppState::SelectFont => match key.code {
                        KeyCode::Enter => {
                            app.selected_font = Some(app.fonts[app.selected_font_index].to_lowercase());
                            app.state = AppState::ToolInput;
                            terminal.clear()?;
                        }
                        KeyCode::Esc => {
                            app.state = AppState::Menu;
                            terminal.clear()?;
                        }
                        KeyCode::Down => app.next(),
                        KeyCode::Up => app.previous(),
                        _ => {}
                    },
                    AppState::ToolInput => {
                        if key.code == KeyCode::Char('s') && key.modifiers.contains(KeyModifiers::CONTROL) {
                            generate_script(app).await?;
                            app.state = AppState::ScriptSaved;
                            terminal.clear()?;
                        } else {
                            match key.code {
                                KeyCode::Enter => {
                                    run_tool(app).await?;
                                    if app.selected_package().run_mode == RunMode::Internal {
                                        app.state = AppState::ToolOutput;
                                    } else {
                                        app.state = AppState::Menu;
                                        app.status_message = format!("Started {} in separate process", app.selected_package().name);
                                    }
                                    terminal.clear()?;
                                }
                                KeyCode::Esc => {
                                    app.state = AppState::Menu;
                                    terminal.clear()?;
                                }
                                _ => {
                                    app.input.handle_event(&Event::Key(key));
                                }
                            }
                        }
                    },
                    AppState::ToolOutput | AppState::ScriptSaved => {
                        if matches!(key.code, KeyCode::Enter | KeyCode::Esc) {
                            app.state = AppState::Menu;
                            terminal.clear()?;
                        }
                    }
                }
            }
        }

        if last_tick.elapsed() >= tick_rate {
            if app.state == AppState::Installing {
                app.installation_progress += 5.0;
                if app.installation_progress >= 100.0 {
                    let pkg = app.selected_package().clone();
                    if !pkg.install_cmd.is_empty() {
                        let _ = Command::new("sh")
                            .arg("-c")
                            .arg(&pkg.install_cmd)
                            .stdout(Stdio::piped())
                            .stderr(Stdio::piped())
                            .output();
                    }
                    app.refresh_installation_status();
                    app.status_message = format!("{} installed successfully!", pkg.name);
                    app.state = AppState::Menu;
                    terminal.clear()?;
                }
            }
            last_tick = Instant::now();
        }
    }
}

async fn handle_selection<B: Backend>(app: &mut App, terminal: &mut Terminal<B>) -> Result<()> {
    let pkg = app.selected_package().clone();
    if pkg.installed {
        app.status_message = format!("{} found!", pkg.name);
        if pkg.has_fonts {
            app.discover_fonts();
            app.state = AppState::SelectFont;
        } else {
            app.state = AppState::ToolInput;
        }
    } else {
        app.status_message = format!("{} not found. Installing {}...", pkg.name, pkg.name);
        app.state = AppState::Installing;
        app.installation_progress = 0.0;
    }
    terminal.clear()?;
    Ok(())
}

async fn run_tool(app: &mut App) -> Result<()> {
    let pkg = app.selected_package().clone();
    let input_value = app.input.value().to_string();
    
    let cmd_str = get_command_string(&pkg, &input_value, app.selected_font.as_deref());

    if pkg.run_mode == RunMode::External {
        let final_cmd = if app.zellij_available {
            format!("zellij run --name \"Lil Fun - {}\" -- sh -c \"{}; echo ''; echo 'Press Enter to close...'; read\"", pkg.name, cmd_str)
        } else {
            format!("x-terminal-emulator -e sh -c \"{}; echo ''; echo 'Press Enter to close...'; read\"", cmd_str)
        };

        Command::new("sh")
            .arg("-c")
            .arg(&final_cmd)
            .spawn()?;
    } else {
        let output = Command::new("sh")
            .arg("-c")
            .arg(&cmd_str)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output();

        match output {
            Ok(o) => {
                app.last_output = String::from_utf8_lossy(&o.stdout).to_string();
                if !o.stderr.is_empty() {
                    app.last_output.push_str("\nErrors/Messages:\n");
                    app.last_output.push_str(&String::from_utf8_lossy(&o.stderr));
                }
                if app.last_output.trim().is_empty() && o.status.success() {
                    app.last_output = "Command executed successfully.".to_string();
                }
            }
            Err(e) => app.last_output = format!("Failed to run tool: {}", e),
        }
    }
    Ok(())
}

async fn generate_script(app: &mut App) -> Result<()> {
    let pkg = app.selected_package().clone();
    let input_value = app.input.value().to_string();
    let cmd_str = get_command_string(&pkg, &input_value, app.selected_font.as_deref());
    
    let script_content = format!("#!/bin/bash\n# Generated by Lil Fun TUI\n{}\n", cmd_str);
    let filename = format!("{}_script.sh", pkg.name.replace(" ", "_"));
    
    fs::write(&filename, script_content)?;
    
    // Make executable
    Command::new("chmod")
        .arg("+x")
        .arg(&filename)
        .output()?;
        
    app.last_output = format!("Saved as: {} in current directory.", filename);
    Ok(())
}

fn get_command_string(pkg: &app::Package, input: &str, font: Option<&str>) -> String {
    match pkg.tool_name.as_str() {
        "fortune" => "fortune".to_string(),
        "rig" => "rig".to_string(),
        "cmatrix" => "cmatrix -s".to_string(),
        "oneko" => "oneko".to_string(),
        "bb" => "bb".to_string(),
        "asciiaquarium" => "asciiaquarium".to_string(),
        "xeyes" => "xeyes".to_string(),
        "while" => "while true; do clear; date '+%D %T' | toilet -f term -F border --gay; sleep 1; done".to_string(),
        "yes" => format!("yes \"{}\"", if input.is_empty() { "y" } else { input }),
        _ => {
            let font_arg = if let Some(f) = font {
                format!(" -f {}", f)
            } else {
                "".to_string()
            };
            format!("echo \"{}\" | {}{}", if input.is_empty() { "Hello" } else { input }, pkg.tool_name, font_arg)
        }
    }
}
