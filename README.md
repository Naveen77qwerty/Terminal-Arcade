# Terminal Arcade

![Terminal Arcade: play terminal-style mini games](assets/terminal_arcade.png)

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
- `/`: search the games by name. Type to narrow the list, use the arrow keys to select, and press `Enter` to open. `Esc` stops searching.
- `Esc` or `Backspace`: return to the welcome screen
- `Q`: quit

### In any game

- `R`: restart
- `Esc`: return to the library
- `Q`: quit

### Snake

- `Arrow keys` or `W/A/S/D`: steer
- `Space`: pause or resume

### Tic-Tac-Toe

- `1`–`9`: place your mark (players take turns as `X` and `O`)

### Pong

- `W` / `S`: move the left paddle
- `Up` / `Down`: move the right paddle
- `Space`: pause or resume

The first player to 5 points wins.

### Tetris

- `Left` / `Right`: move the piece
- `Up` or `Space`: rotate
- `Down`: move down one row

### 2048

- `Arrow keys`: slide the tiles; matching tiles merge

### Minesweeper

- `Arrow keys`, `W/A/S/D` or `H/J/K/L`: move the cursor
- `Enter` or `Space`: reveal a square
- `F`: place or remove a flag

The board is 9×9 with 10 mines. Your first reveal is always safe.

### Chess

- `Arrow keys`, `W/A/S/D` or `H/J/K/L`: move the cursor
- `Enter` or `Space`: pick up a piece, then press again on a highlighted square to move it

You play the CPU. Before the game, choose White or Black and the CPU level (Easy, Normal or Hard). Pawns always promote to a queen.

### Sand Tetris

- `Left` / `Right`: move the piece
- `Up` or `Space`: rotate
- `Down`: move down one block

Pieces crumble into sand when they land. Sand of one colour that reaches from the left wall to the right wall clears. Sand Tetris needs a terminal of at least 80×24.

## Development

Check that the project builds and the tests pass with:

```sh
cargo check
cargo test
```
