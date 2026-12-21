# Terminal-Based Games: Rust and Ratatui Build Plan

## Product direction

Build a polished terminal arcade in Rust. On launch, show a welcoming dashboard inspired by btop's dense, paneled presentation. Pressing the primary start action opens a selectable grid of games. Choosing a game enters its own play screen; games may use distinct layouts while sharing the same application shell, input handling, theme, and navigation conventions.

Initial assumptions:

- This is a local, single-player application with no backend or network play.
- Ratatui renders the interface and Crossterm handles terminal setup, events, and raw input.
- The first release should prove the complete navigation and game lifecycle with a small set of games. The exact initial game roster and minimum supported terminal size remain product choices.
- Scores and settings can be added after the core experience; persistence should not block the first playable version.

## User flow

1. Launch into a welcome dashboard with title/branding, short instructions, available actions, and a visible start prompt. Use a btop-like visual language: framed panels, restrained color accents, aligned labels, and useful status information rather than copying btop's exact screen.
2. Start opens a game library laid out as a grid of game cards. Each card shows a name, short description, control hint, and availability/lock state if relevant.
3. Navigate cards with arrows or Vim keys; Enter opens the highlighted game. Escape returns to the prior screen.
4. In a game, render its own purpose-built play layout and map controls to game actions. A shared pause/help/quit overlay gives consistent navigation.
5. Game over shows outcome and score plus actions to replay, return to the library, or exit.

## Architecture

Keep the application as one Rust binary initially, split into modules by responsibility:

```text
src/
  main.rs              startup and top-level event loop
  app.rs               screen state and transitions
  input.rs             terminal event normalization and key mapping
  ui/
    mod.rs             shared frame rendering dispatch
    theme.rs           palette, borders, spacing, shared styles
    welcome.rs         welcome dashboard
    library.rs         selectable game grid
    overlay.rs         help, pause, and confirmation overlays
  games/
    mod.rs             Game trait and game registry
    <game>/            state, update rules, and game-specific rendering
  persistence.rs       later: config, scores, and save data
```

Use an application screen enum such as `Welcome`, `Library`, `Playing(GameId)`, and `Results(GameId)`. Keep transient modal state (help, pause, quit confirmation) explicit. Screen transitions should be handled by the app layer, not by rendering code.

Define a small game interface around the lifecycle, for example: initialize/reset, handle an input action, advance by a time delta where needed, report status/outcome, and render into a Ratatui frame area. A game owns its rules and state; the app owns navigation and terminal lifecycle. Prefer an enum-backed registry for a small fixed collection so dispatch stays simple and compiler-visible.

Normalize Crossterm events into app-level actions. Separate key presses from resize and tick events. Turn-based games update only on actions; real-time games advance on ticks using elapsed time rather than assuming a perfectly regular frame rate. Rendering should be a pure view of current state.

## UI and interaction rules

- Use a shared theme, typography choices supported by the terminal, borders, focus treatment, and status/footer conventions across screens.
- Welcome and library screens should adapt to available width and height. At small sizes, reduce decoration and show fewer cards; if the terminal is too small for safe play, show a clear resize prompt rather than clipping controls.
- The library grid should retain a clear selected state and support wrap or bounded movement consistently. Show the keyboard controls on screen.
- Game layouts are free to differ: a game can devote most of the screen to its board and place score, timer, or next-piece information in side panels. Preserve global conventions for Escape, help, pause, and return.
- Support terminal resize at any point by recalculating layout from the current frame area.
- Avoid blocking input reads and sleeps in game code. The central loop collects events, updates state, and draws.

## Build phases and acceptance checks

### Phase 1: Rust application skeleton

- Create the Cargo package, choose a supported Rust edition, and add Ratatui with Crossterm backend plus only necessary dependencies.
- Establish `main`, app state, terminal initialization, and a central draw/input loop.
- Guarantee terminal restoration on normal exit and errors (use a scoped terminal guard or equivalent cleanup pattern).

**Done when:** the app launches, handles resize and quit, and always restores the user's terminal after exit.

### Phase 2: Welcome and navigation shell

- Implement welcome dashboard and game library screens, with consistent theme and visible key hints.
- Add keyboard navigation, Enter selection, Escape/back behavior, and a small-terminal fallback.
- Add help and quit-confirmation overlays.

**Done when:** users can move from welcome to library, navigate/select a placeholder, return, open help, and quit without getting stuck.

### Phase 3: Game lifecycle and first complete game

- Add the game interface/registry and results/replay transitions.
- Implement one compact turn-based game (Tic-Tac-Toe is a practical candidate) including valid moves, win/draw detection, restart, and a clear board layout.
- Keep rules independently testable from terminal rendering.

**Done when:** a complete round can be played, its result is correct, replay resets state, and navigation returns to the library.

### Phase 4: Real-time loop and second game

- Add tick scheduling and non-blocking input while keeping turn-based games responsive.
- Implement a real-time game (Snake is a practical candidate) with movement, collision, score, pause, game over, and restart.
- Tune tick interval and movement behavior; ensure resize does not corrupt game state.

**Done when:** real-time movement continues without input, key handling remains responsive, pause stops updates, and game-over/replay work.

### Phase 5: Content and visual polish

- Expand the library with the agreed initial roster, each with a distinct layout suited to its mechanics.
- Refine screen hierarchy, colors, selection feedback, instructions, and consistent footer controls.
- Add high scores/settings only if in first-release scope; keep file format local and versionable if persistence is introduced.

**Done when:** each listed game can be launched and exited through the same lifecycle, and all screens remain readable at supported terminal sizes.

### Phase 6: Release readiness

- Document install/run commands, controls, supported terminals, and known limitations.
- Check formatting and linting; add automated unit tests for game rules and state transitions, plus a manual terminal checklist for resize, navigation, and restoration.
- Build and run on the target operating systems/terminal environments selected for release.

**Done when:** a fresh checkout can be built using documented commands and the release checklist passes.

## Technical decisions to settle before implementation

1. Which games are required in the first playable release? Suggested baseline: Tic-Tac-Toe and Snake, then add games in follow-up milestones.
2. Is the target Unix-like terminals only, or should Windows Terminal be supported from the start?
3. Should high scores/settings persist in the first release, or should that follow the core game loop?
4. What minimum terminal size should be supported for the welcome, library, and each game?

## Out of scope for the first milestone

- Online/local-network multiplayer.
- External game scripting or plugin loading.
- A general-purpose configurable UI framework.
- Persistent profiles or cloud synchronization.
