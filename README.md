# 🌟 Lil Fun

[![Rust](https://img.shields.io/badge/rust-%23E32C2D.svg?style=flat&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Ratatui](https://img.shields.io/badge/ratatui-%23111111.svg?style=flat)](https://ratatui.rs)
[![Platform](https://img.shields.io/badge/platform-linux-lightgrey.svg?style=flat)](https://www.linux.org/)

> **Have a lil' fun with Lilith Linux**

Lil Fun is a professional, interactive Terminal User Interface (TUI) application written in Rust. It serves as a central hub for managing and enjoying classic CLI "fun" tools like `cowsay`, `fortune`, `cmatrix`, and more.

## ✨ Features

- **Interactive TUI**: Built with the powerful `ratatui` framework.
- **Smart Package Management**: Detects if tools are installed and offers one-click (or one-press) installation with real-time progress bars.
- **Dynamic Font Discovery**: Automatically scans your system for `figlet` and `toilet` fonts, allowing you to select different styles dynamically.
- **Interactive Previews**: Test tools like `cowsay` and `figlet` by entering your own text directly within the TUI.
- **Extensible Configuration**: All tools, descriptions, and commands are managed via a simple `tools.json` file.
- **Clean UI**: Features a dedicated banner, status updates, and clear instructions for every tool.

## 🚀 Getting Started

### Prerequisites

- **Rust**: [Install Rust](https://www.rust-lang.org/tools/install) (latest stable version recommended).
- **Ubuntu/Debian**: The application is optimized for Ubuntu 26.04+ but works on most Linux distributions using `apt`.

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

Lil Fun manages several classic and modern CLI tools, including:
- **cowsay**: ASCII art cow message generator.
- **fortune**: Random quote and message displayer.
- **xcowsay**: Graphical desktop cow.
- **toilet & figlet**: Large ASCII text banners with font selection.
- **cmatrix**: The classic Matrix digital rain.
- **oneko**: An animated cat that follows your cursor.
- **bb**: An amazing ASCII art bouncing ball demo.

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
# lil-fun
