use serde::{Deserialize, Serialize};
use std::fs;
use tui_input::Input;
use which::which;

#[derive(Debug, Clone, PartialEq)]
pub enum AppState {
    Menu,
    Installing,
    SelectFont,
    ToolInput,
    ToolOutput,
    ScriptSaved,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RunMode {
    Internal,
    External,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Package {
    pub name: String,
    pub description: String,
    pub install_cmd: String,
    pub tool_name: String,
    pub example: String,
    pub instructions: String,
    #[serde(skip)]
    pub installed: bool,
    pub has_fonts: bool,
    pub run_mode: RunMode,
}

pub struct App {
    pub state: AppState,
    pub packages: Vec<Package>,
    pub selected_index: usize,
    pub installation_progress: f64,
    pub status_message: String,
    pub input: Input,
    pub last_output: String,
    pub selected_font: Option<String>,
    pub fonts: Vec<String>,
    pub selected_font_index: usize,
    pub zellij_available: bool,
}

impl App {
    pub fn new() -> Self {
        let packages = Self::load_packages().unwrap_or_else(|_| Vec::new());
        let zellij_available = which("zellij").is_ok();

        let mut app = Self {
            state: AppState::Menu,
            packages,
            selected_index: 0,
            installation_progress: 0.0,
            status_message: "Welcome to Lil Fun!".to_string(),
            input: Input::default(),
            last_output: String::new(),
            selected_font: None,
            fonts: Vec::new(),
            selected_font_index: 0,
            zellij_available,
        };
        app.refresh_installation_status();
        app
    }

    fn load_packages() -> anyhow::Result<Vec<Package>> {
        let content = fs::read_to_string("tools.json")?;
        let packages: Vec<Package> = serde_json::from_str(&content)?;
        Ok(packages)
    }

    pub fn refresh_installation_status(&mut self) {
        for pkg in &mut self.packages {
            if pkg.tool_name == "yes" || pkg.tool_name == "while" {
                pkg.installed = true;
            } else {
                pkg.installed = which(&pkg.tool_name).is_ok();
            }
        }
    }

    pub fn discover_fonts(&mut self) {
        let mut fonts = Vec::new();
        let paths = ["/usr/share/figlet", "/usr/share/toilet"];
        for path in paths {
            if let Ok(entries) = fs::read_dir(path) {
                for entry in entries.flatten() {
                    let name = entry.file_name().into_string().unwrap_or_default();
                    if name.ends_with(".flf") || name.ends_with(".tlf") {
                        let font_name = name.trim_end_matches(".flf").trim_end_matches(".tlf");
                        if !fonts.contains(&font_name.to_string()) {
                            fonts.push(font_name.to_string());
                        }
                    }
                }
            }
        }
        
        if fonts.is_empty() {
            fonts.push("Standard".to_string());
        }
        fonts.sort();
        self.fonts = fonts;
        self.selected_font_index = 0;
    }

    pub fn next(&mut self) {
        match self.state {
            AppState::Menu => {
                if !self.packages.is_empty() {
                    self.selected_index = (self.selected_index + 1) % self.packages.len()
                }
            }
            AppState::SelectFont => {
                if !self.fonts.is_empty() {
                    self.selected_font_index = (self.selected_font_index + 1) % self.fonts.len()
                }
            }
            _ => {}
        }
    }

    pub fn previous(&mut self) {
        match self.state {
            AppState::Menu => {
                if self.packages.is_empty() { return; }
                if self.selected_index > 0 {
                    self.selected_index -= 1;
                } else {
                    self.selected_index = self.packages.len() - 1;
                }
            }
            AppState::SelectFont => {
                if self.fonts.is_empty() { return; }
                if self.selected_font_index > 0 {
                    self.selected_font_index -= 1;
                } else {
                    self.selected_font_index = self.fonts.len() - 1;
                }
            }
            _ => {}
        }
    }

    pub fn selected_package(&self) -> &Package {
        &self.packages[self.selected_index]
    }
}
