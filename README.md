# 🌟 Lil Fun

[![Rust](https://img.shields.io/badge/rust-%23E32C2D.svg?style=flat&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Ratatui](https://img.shields.io/badge/ratatui-%23111111.svg?style=flat)](https://ratatui.rs)
[![Platform](https://img.shields.io/badge/platform-linux-lightgrey.svg?style=flat)](https://www.linux.org/)

> **Have a lil' fun with Lilith Linux**

Lil Fun is a professional, interactive Terminal User Interface (TUI) application written in Rust. It serves as a central hub for managing and enjoying classic CLI "fun" tools like `cowsay`, `fortune`, `cmatrix`, and more.

## ✨ Features

- **Interactive TUI**: Built with the powerful `ratatui` framework.
- **Advanced Previews**: Intelligent execution modes. Long-running or graphical tools (like `xeyes` or `cmatrix`) automatically open in a **new Zellij pane/window** for live previews.
- **Automatic Script Generator**: Press `Ctrl+S` in the input screen to generate a standalone, executable bash script of your current configuration for system-wide use.
- **Smart Package Management**: Detects if tools are installed and offers one-click installation with real-time progress bars.
- **Dynamic Font Discovery**: Automatically scans your system for `figlet` and `toilet` fonts.
- **Extensible Configuration**: All tools and metadata are managed via a simple `tools.json` file.

## 🚀 Getting Started

### Prerequisites

- **Rust**: [Install Rust](https://www.rust-lang.org/tools/install).
- **Zellij** (Optional): Highly recommended for advanced multi-pane previews.
- **Ubuntu/Debian**: Optimized for Ubuntu 26.04+ but compatible with most Linux distros using `apt`.

### Installation

1. **Clone the repository**:
   ```bash
   git clone https://github.com/yourusername/lil-fun.git
   cd lil-fun
   ```

2. **Run the application**:
   ```bash
   cargo run
   ```

3. **Build for production**:
   ```bash
   cargo build --release
   ```
   The binary will be available at `./target/release/lil_fun`.

## 🛠️ Included Tools

Lil Fun manages a wide variety of CLI tools:
- **ASCII Art**: `cowsay`, `xcowsay`, `toilet`, `figlet`.
- **Animations**: `cmatrix`, `asciiaquarium`, `bb`, `oneko`.
- **Utilities**: `fortune`, `rig`, `yes`.
- **System**: `while loop clock` (stylized), `xeyes` (graphical).

## 🎮 Usage

- **Navigation**: Use `↑`/`↓` arrow keys or press numbers `1-9`.
- **Select/Install**: Press `Enter` to select a tool or start installation.
- **Font Selection**: For supported tools, choose from system-discovered fonts.
- **Run Tool**: Press `Enter` in the input screen.
- **Generate Script**: Press `Ctrl+S` in the input screen to save a custom bash script.
- **Exit/Back**: Press `Esc` to go back or `q` to quit from the main menu.

## 📂 Project Structure

- `src/main.rs`: Application entry point and event loop.
- `src/app.rs`: State management and logic.
- `src/ui.rs`: TUI rendering components.
- `tools.json`: Configuration file for tool definitions.

## 🤝 Contributing

Contributions are welcome! Feel free to open an issue or submit a pull request if you have ideas for new tools or features.

## 📜 License

This project is open-source. Feel free to use, modify, and share it!

---
*Created for the Lilith Linux community.*
