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

Before the game, choose your opponent: the CPU, playing White or Black at Easy, Normal or Hard, or a friend at the same keyboard. Friends take turns with the same keys, White at the bottom of the board, and only the side to move can pick up a piece. Pawns always promote to a queen.

### Sand Tetris

- `Left` / `Right`: move the piece
- `Up` or `Space`: rotate
- `Down`: move down one block

Pieces crumble into sand when they land. Sand of one colour that reaches from the left wall to the right wall clears. Sand Tetris needs a terminal of at least 80×24.

### Arrows

- `Arrow keys`, `W/A/S/D` or `H/J/K/L`: move the cursor
- `Enter` or `Space`: fire the arrow under the cursor
- `R`: deal a new board

The board is covered in arrows of different lengths that bend and wind across the grid. Fire one by picking any of its cells: it slides off the board head first, its body following its own line, but only if nothing lies between its head and the edge. Firing a blocked arrow costs one of your 3 lives. Clear the board to win. Every board can be cleared, in any order. Before the game, choose a board size: Small (6×6), Classic (8×8), Large (16×12) or Full screen.

### Shikaku

- `Arrow keys`, `W/A/S/D` or `H/J/K/L`: move the cursor
- `Enter` or `Space`: start a rectangle at the cursor, then press again at the opposite corner to place it
- `Backspace`, `Delete` or `X`: cancel the rectangle you are drawing, or erase the one under the cursor
- `R`: deal a new puzzle

Divide the grid into rectangles so that each holds exactly one number, and that number is its area. A new rectangle replaces any it overlaps. A rectangle lights up in colour when it fits its number. Every puzzle has exactly one solution. Before the game, choose a board size: Small (5×5), Classic (7×7), Large (10×10) or Huge (15×15).

### Maze Chase

- `Arrow keys`, `W/A/S/D` or `H/J/K/L`: steer. A turn you ask for early waits for the next opening.
- `Space`: pause
- `R`: start a new game in a new maze

Eat every pellet in the maze while ghosts hunt you. Nothing moves until you first steer. The ghosts wait in a house in the middle and come out through its door one at a time, and a ghost that touches you costs one of your 3 lives. A power pellet sits in each corner: eat one and the ghosts turn grey, retrace their steps and then flee for 7 seconds (the meter in the top wall shows how long is left). Any you catch go home as a lone eye for 200 points, doubling for each more up to 1600. Clear the maze and the next round deals a new one, keeping your score and lives.

Every maze is generated fresh: corridors one tile wide between solid blocks, mirrored left to right, with no dead ends and side tunnels that wrap round to the other edge. Each colour of ghost hunts its own way, as the legend under the maze shows:

- Chaser: takes the shortest path to you
- Ambusher: heads for where you will be four tiles on
- Flanker: comes at you from the side away from the nearest other ghost
- Wanderer: mixes chasing, ambushing, spreading out and wandering at random
- Greedy: heads straight for you as the crow flies, walls or not
- Predictor: heads for where you will be two tiles on

Before the game, choose:

- Maze: how winding it is. Simple has big blocks and long halls, Classic is arcade style, Twisty has more turns, and Labyrinth has small blocks and turns everywhere.
- Difficulty: how fast the ghosts move. On Easy they are much slower than you, on Normal a little slower, and on Hard a little faster.
- Ghosts: 1 to 8
- Pellets: on a quarter, half, three quarters or all of the maze's paths

The maze is always 21×14 tiles and needs a terminal of at least 80×24 (65×24 at a pinch). On bigger terminals it is drawn larger, up to 7 pixels a tile, and the player and the ghosts grow with it, always as wide as the corridors.

## Development

Check that the project builds and the tests pass with:

```sh
cargo check
cargo test
```
