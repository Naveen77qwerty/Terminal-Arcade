# Terminal Arcade

A collection of simple games played entirely in your terminal. Built in Rust with [Ratatui](https://ratatui.rs/) and Crossterm.

## Run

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
