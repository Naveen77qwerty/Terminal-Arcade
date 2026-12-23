use crossterm::event::KeyCode;

use super::Level;

const WIDTH: f32 = 80.0;
const HEIGHT: f32 = 24.0;
const PADDLE_HEIGHT: f32 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Result {
    Playing,
    LeftWon,
    RightWon,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

pub struct Pong {
    pub ball_x: f32,
    pub ball_y: f32,
    vx: f32,
    vy: f32,
    pub left_y: f32,
    pub right_y: f32,
    pub left_score: u8,
    pub right_score: u8,
    pub result: Result,
    pub paused: bool,
    /// The side the CPU plays and how well, or `None` for two players.
    pub cpu: Option<(Side, Level)>,
}

impl Default for Pong {
    fn default() -> Self {
        Self {
            ball_x: WIDTH / 2.0,
            ball_y: HEIGHT / 2.0,
            vx: 30.0,
            vy: 11.0,
            left_y: HEIGHT / 2.0,
            right_y: HEIGHT / 2.0,
            left_score: 0,
            right_score: 0,
            result: Result::Playing,
            paused: false,
            cpu: None,
        }
    }
}

impl Pong {
    /// Start a new match; the opponent setting is kept.
    pub fn reset(&mut self) {
        *self = Self { cpu: self.cpu, ..Self::default() };
    }
    pub fn handle_key(&mut self, key: KeyCode) {
        let (up, down) = (-2.0, 2.0);
        match (key, self.cpu) {
            // Against the CPU either set of keys moves the player's paddle.
            (KeyCode::Char('w') | KeyCode::Up, Some((side, _))) => self.nudge(other(side), up),
            (KeyCode::Char('s') | KeyCode::Down, Some((side, _))) => self.nudge(other(side), down),
            (KeyCode::Char('w'), None) => self.nudge(Side::Left, up),
            (KeyCode::Char('s'), None) => self.nudge(Side::Left, down),
            (KeyCode::Up, None) => self.nudge(Side::Right, up),
            (KeyCode::Down, None) => self.nudge(Side::Right, down),
            (KeyCode::Char(' '), _) => self.paused = !self.paused,
            (KeyCode::Char('r'), _) => self.reset(),
            _ => {}
        }
    }
    fn paddle(&mut self, side: Side) -> &mut f32 {
        match side {
            Side::Left => &mut self.left_y,
            Side::Right => &mut self.right_y,
        }
    }
    fn nudge(&mut self, side: Side, dy: f32) {
        let y = self.paddle(side);
        *y = (*y + dy).clamp(PADDLE_HEIGHT / 2.0, HEIGHT - PADDLE_HEIGHT / 2.0);
    }
    /// Move the CPU paddle toward where the ball will arrive, bounces
    /// included, no faster than its level allows. Easy and Normal react once
    /// the ball crosses the net, Hard as soon as it heads their way. Between
    /// shots the paddle drifts back to the middle.
    fn steer_cpu(&mut self, dt: f32) {
        let Some((side, level)) = self.cpu else {
            return;
        };
        let (plane, incoming) = match side {
            Side::Left => (4.0, self.vx < 0.0),
            Side::Right => (WIDTH - 4.0, self.vx > 0.0),
        };
        let past_net = (self.ball_x < WIDTH / 2.0) == (side == Side::Left);
        // Speeds in court units a second (the court is 80×24), tuned with
        // `harder_cpus_lose_fewer_rallies`.
        let (speed, reacting) = match level {
            Level::Easy => (7.0, incoming && past_net),
            Level::Normal => (10.0, incoming && past_net),
            Level::Hard => (16.0, incoming),
        };
        let target = if reacting { self.landing_y(plane) } else { HEIGHT / 2.0 };
        let y = *self.paddle(side);
        let step = (target - y).clamp(-speed * dt, speed * dt);
        self.nudge(side, step);
    }
    /// Where the ball will be when it reaches `plane`, bouncing off the walls.
    fn landing_y(&self, plane: f32) -> f32 {
        let t = (plane - self.ball_x) / self.vx;
        let span = HEIGHT - 2.0;
        let y = (self.ball_y + self.vy * t - 1.0).rem_euclid(2.0 * span);
        1.0 + if y > span { 2.0 * span - y } else { y }
    }
    pub fn update(&mut self, dt: f32) {
        if self.paused || self.result != Result::Playing {
            return;
        }
        self.steer_cpu(dt);
        self.ball_x += self.vx * dt;
        self.ball_y += self.vy * dt;
        if self.ball_y <= 1.0 {
            self.ball_y = 1.0;
            self.vy = self.vy.abs();
        }
        if self.ball_y >= HEIGHT - 1.0 {
            self.ball_y = HEIGHT - 1.0;
            self.vy = -self.vy.abs();
        }
        if self.vx < 0.0
            && self.ball_x <= 4.0
            && (self.ball_y - self.left_y).abs() <= PADDLE_HEIGHT / 2.0 + 1.0
        {
            self.ball_x = 4.0;
            self.vx = self.vx.abs() * 1.04;
            self.vy += (self.ball_y - self.left_y) * 3.0;
        } else if self.vx > 0.0
            && self.ball_x >= WIDTH - 4.0
            && (self.ball_y - self.right_y).abs() <= PADDLE_HEIGHT / 2.0 + 1.0
        {
            self.ball_x = WIDTH - 4.0;
            self.vx = -self.vx.abs() * 1.04;
            self.vy += (self.ball_y - self.right_y) * 3.0;
        }
        if self.ball_x <= 0.0 {
            self.right_score += 1;
            self.serve(-1.0);
        }
        if self.ball_x >= WIDTH {
            self.left_score += 1;
            self.serve(1.0);
        }
        if self.left_score >= 5 {
            self.result = Result::LeftWon;
        }
        if self.right_score >= 5 {
            self.result = Result::RightWon;
        }
    }
    fn serve(&mut self, direction: f32) {
        self.ball_x = WIDTH / 2.0;
        self.ball_y = HEIGHT / 2.0;
        self.vx = 30.0 * direction;
        self.vy = 11.0;
    }
}

fn other(side: Side) -> Side {
    match side {
        Side::Left => Side::Right,
        Side::Right => Side::Left,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How many of 200 rallies the CPU (on the right) loses against a player
    /// who never misses and returns at random angles, edge hits included. A
    /// rally ends at the CPU's tenth return, before the ball gets
    /// unrealistically fast.
    fn rallies_lost(level: Level) -> u32 {
        const DT: f32 = 1.0 / 30.0;
        let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
        let mut angle = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % 1000) as f32 / 1000.0 * 5.6 - 2.8
        };
        let mut lost = 0;
        for _ in 0..200 {
            let mut p = Pong { cpu: Some((Side::Right, level)), ..Pong::default() };
            let (mut aim, mut returns) = (angle(), 0);
            while p.left_score == 0 && returns < 10 {
                let incoming = p.vx > 0.0;
                if !incoming {
                    // Meet the ball where it will be when the paddle checks it.
                    let plane = (p.ball_x + p.vx * DT).min(4.0);
                    let y = p.landing_y(plane) + aim;
                    p.left_y = y.clamp(PADDLE_HEIGHT / 2.0, HEIGHT - PADDLE_HEIGHT / 2.0);
                }
                p.update(DT);
                if !incoming && p.vx > 0.0 {
                    aim = angle();
                }
                returns += u32::from(incoming && p.vx < 0.0);
                assert_eq!(p.right_score, 0, "the player never misses");
            }
            lost += u32::from(p.left_score);
        }
        lost
    }

    #[test]
    fn harder_cpus_lose_fewer_rallies() {
        let [easy, normal, hard] = [Level::Easy, Level::Normal, Level::Hard].map(rallies_lost);
        eprintln!("rallies lost of 200: easy {easy}, normal {normal}, hard {hard}");
        assert!(easy > normal && normal > hard, "easy {easy}, normal {normal}, hard {hard}");
    }

    #[test]
    fn against_the_cpu_both_key_sets_move_the_player() {
        let mut p = Pong { cpu: Some((Side::Left, Level::Normal)), ..Pong::default() };
        p.handle_key(KeyCode::Char('w'));
        p.handle_key(KeyCode::Up);
        assert_eq!((p.left_y, p.right_y), (HEIGHT / 2.0, HEIGHT / 2.0 - 4.0));
        p.handle_key(KeyCode::Char('r'));
        assert_eq!(p.cpu, Some((Side::Left, Level::Normal)), "restart keeps the opponent");
    }

    #[test]
    fn landing_accounts_for_bounces() {
        let p = Pong { ball_x: 40.0, ball_y: 12.0, vx: 10.0, vy: 10.0, ..Pong::default() };
        // 3.2 s to reach x=72; the ball travels 32 down: 11 to the floor at
        // y=23, then 21 back up to y=2.
        assert!((p.landing_y(72.0) - 2.0).abs() < 1e-4, "{}", p.landing_y(72.0));
    }

    #[test]
    fn ball_bounces_from_top_and_bottom() {
        let mut p = Pong::default();
        p.ball_y = 1.1;
        p.vy = -10.0;
        p.update(0.1);
        assert!(p.vy > 0.0);
        p.ball_y = HEIGHT - 1.1;
        p.vy = 10.0;
        p.update(0.1);
        assert!(p.vy < 0.0);
    }
    #[test]
    fn score_to_five_ends_match() {
        let mut p = Pong::default();
        for _ in 0..5 {
            p.ball_x = WIDTH - 0.1;
            p.vx = 30.0;
            p.ball_y = 1.0;
            p.update(0.01);
        }
        assert_eq!(p.left_score, 5);
        assert_eq!(p.result, Result::LeftWon);
    }
    #[test]
    fn pause_freezes_ball() {
        let mut p = Pong::default();
        p.paused = true;
        let x = p.ball_x;
        p.update(1.0);
        assert_eq!(p.ball_x, x);
    }
}
