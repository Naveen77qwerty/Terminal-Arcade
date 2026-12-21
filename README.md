# Terminal Arcade

A collection of simple games played entirely in your terminal. Built in Rust with [Ratatui](https://ratatui.rs/) and Crossterm.

## Install

On Linux or macOS, with Git and Rust/Cargo installed, run:

```sh
curl -fsSL https://raw.githubusercontent.com/Naveen77qwerty/Terminal-Arcade/main/scripts/install.sh | sh
terminal-arcade
```

The installer builds the app and puts the executable in `~/.local/bin`. Make sure that directory is on your `PATH`.

## Run from source

You need a Rust toolchain installed. From the repository directory, start the app with:

```sh
cargo run
```

## Controls

### Welcome screen

- `Enter` or `Space`: open the game library
- `Q` or `Esc`: quit

### Game library

- `Arrow keys` or `H/J/K/L`: select a game
- `Enter`: open the selected game
- `Esc` or `Backspace`: return to the welcome screen
- `Q`: quit

### Pong

- `W` / `S`: move the left paddle
- `Up` / `Down`: move the right paddle
- `Space`: pause or resume
- `R`: restart
- `Esc`: return to the library

## Games

- Snake
- Tic-Tac-Toe
- Pong
- Tetris
- 2048
- Minesweeper

## Development

Check that the project builds with:

```sh
cargo check
```
