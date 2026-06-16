use crate::app::{App, AppState, RunMode};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, List, ListItem, Paragraph, Wrap},
    Frame,
};

pub fn render(f: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Simplified banner height
            Constraint::Min(0),    // Content
            Constraint::Length(3), // Footer
        ])
        .split(f.size());

    render_banner(f, chunks[0]);
    
    match app.state {
        AppState::Menu => render_menu(f, app, chunks[1]),
        AppState::Installing => render_installing(f, app, chunks[1]),
        AppState::SelectFont => render_select_font(f, app, chunks[1]),
        AppState::ToolInput => render_tool_input(f, app, chunks[1]),
        AppState::ToolOutput => render_tool_output(f, app, chunks[1]),
        AppState::ScriptSaved => render_script_saved(f, app, chunks[1]),
    }

    render_footer(f, app, chunks[2]);
}

fn render_banner(f: &mut Frame, area: Rect) {
    let title = " LIL FUN ";
    let tagline = "Have a lil' fun with Lilith Linux";
    
    let text = vec![
        Line::from(vec![
            Span::styled(" ★ ", Style::default().fg(Color::Yellow)),
            Span::styled(title, Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD).bg(Color::Blue)),
            Span::styled(" ★ ", Style::default().fg(Color::Yellow)),
        ]),
        Line::from(Span::styled(tagline, Style::default().fg(Color::Yellow).add_modifier(Modifier::ITALIC))),
    ];
    
    let paragraph = Paragraph::new(text)
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::BOTTOM).border_style(Style::default().fg(Color::DarkGray)));
    f.render_widget(paragraph, area);
}

fn render_menu(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(area);

    let items: Vec<ListItem> = app.packages.iter().enumerate().map(|(i, pkg)| {
        let status = if pkg.installed {
            Span::styled(" [Installed]", Style::default().fg(Color::Green))
        } else {
            Span::styled(" [Not Installed]", Style::default().fg(Color::Red))
        };
        
        let style = if i == app.selected_index {
            Style::default().fg(Color::Black).bg(Color::White)
        } else {
            Style::default()
        };

        ListItem::new(Line::from(vec![
            Span::raw(format!("{}. {} ", i + 1, pkg.name)),
            status,
            Span::raw(format!(": {}", pkg.description)),
        ])).style(style)
    }).collect();

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title("Available Tools"))
        .highlight_symbol(">> ");
    
    f.render_widget(list, chunks[0]);

    let status_block = Block::default().borders(Borders::ALL).title("Status");
    let status_p = Paragraph::new(app.status_message.as_str())
        .style(Style::default().fg(Color::Yellow))
        .block(status_block);
    f.render_widget(status_p, chunks[1]);
}

fn render_installing(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
        ])
        .margin(2)
        .split(area);

    let pkg = app.selected_package();
    let text = format!("Installing {}...", pkg.name);
    f.render_widget(Paragraph::new(text).alignment(Alignment::Center), chunks[0]);

    let gauge = Gauge::default()
        .block(Block::default().borders(Borders::ALL).title("Progress"))
        .gauge_style(Style::default().fg(Color::Magenta).bg(Color::Black).add_modifier(Modifier::ITALIC))
        .percent(app.installation_progress as u16);
    f.render_widget(gauge, chunks[1]);
}

fn render_select_font(f: &mut Frame, app: &App, area: Rect) {
    let items: Vec<ListItem> = app.fonts.iter().enumerate().map(|(i, font)| {
        let style = if i == app.selected_font_index {
            Style::default().fg(Color::Black).bg(Color::White)
        } else {
            Style::default()
        };
        ListItem::new(font.as_str()).style(style)
    }).collect();

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title(format!("Select Font for {}", app.selected_package().name)))
        .highlight_symbol(">> ");
    
    f.render_widget(list, area);
}

fn render_tool_input(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Input
            Constraint::Min(0),    // Instructions
        ])
        .margin(2)
        .split(area);

    let pkg = app.selected_package();
    let input_title = if pkg.tool_name == "fortune" || pkg.tool_name == "rig" {
        format!("{} - No input needed", pkg.name)
    } else {
        format!("Enter text/config for {}", pkg.name)
    };
    
    let input = Paragraph::new(app.input.value())
        .style(Style::default().fg(Color::Yellow))
        .block(Block::default().borders(Borders::ALL).title(input_title));
    
    f.render_widget(input, chunks[0]);

    let font_info = if let Some(ref font) = app.selected_font {
        format!("\nSelected Font: {}", font)
    } else {
        "".to_string()
    };

    let run_info = match pkg.run_mode {
        RunMode::Internal => "Runs within this TUI window.",
        RunMode::External => if app.zellij_available {
            "Will open in a NEW Zellij pane/window."
        } else {
            "Will run in a separate terminal process."
        },
    };

    let instructions = format!(
        "Tool: {}\nDescription: {}\nExample Usage: {}{}\n\nExecution: {}\n\nInstructions: {}\n",
        pkg.name,
        pkg.description,
        pkg.example,
        font_info,
        run_info,
        pkg.instructions
    );

    let instr_p = Paragraph::new(instructions)
        .block(Block::default().borders(Borders::ALL).title("Instructions & Details"))
        .wrap(Wrap { trim: true });
    
    f.render_widget(instr_p, chunks[1]);
    
    if pkg.tool_name != "fortune" && pkg.tool_name != "rig" && pkg.tool_name != "cmatrix" && pkg.tool_name != "oneko" && pkg.tool_name != "bb" && pkg.tool_name != "asciiaquarium" && pkg.tool_name != "xeyes" && pkg.tool_name != "while" {
        f.set_cursor(
            chunks[0].x + app.input.visual_cursor() as u16 + 1,
            chunks[0].y + 1,
        );
    }
}

fn render_tool_output(f: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(format!("Output of {}", app.selected_package().name));
    
    let paragraph = Paragraph::new(app.last_output.as_str())
        .block(block)
        .wrap(Wrap { trim: false });
    
    f.render_widget(paragraph, area);
}

fn render_script_saved(f: &mut Frame, app: &App, area: Rect) {
    let text = format!(
        "✅ Script generated and saved!\n\nTool: {}\n\nYou can now run this script system-wide.\n\nOutput Message: {}",
        app.selected_package().name,
        app.last_output
    );
    let p = Paragraph::new(text)
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL).title("Script Generator"))
        .wrap(Wrap { trim: true });
    f.render_widget(p, area);
}

fn render_footer(f: &mut Frame, app: &App, area: Rect) {
    let text = match app.state {
        AppState::Menu => "↑/↓: Navigate | 1-9: Select | Enter: Install/Run | q: Exit",
        AppState::Installing => "Installing... Please wait.",
        AppState::SelectFont => "↑/↓: Navigate | Enter: Select Font | Esc: Back",
        AppState::ToolInput => "Enter: Run | Ctrl+S: Generate Script | Esc: Back",
        AppState::ToolOutput => "Enter/Esc: Back to Menu",
        AppState::ScriptSaved => "Enter/Esc: Back to Menu",
    };
    
    let footer = Paragraph::new(text)
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::TOP));
    f.render_widget(footer, area);
}
