use crossterm::event::KeyCode;

const WIDTH: f32 = 80.0;
const HEIGHT: f32 = 24.0;
const PADDLE_HEIGHT: f32 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Result {
    Playing,
    LeftWon,
    RightWon,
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
        }
    }
}

impl Pong {
    pub fn reset(&mut self) {
        *self = Self::default();
    }
    pub fn handle_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('w') => self.left_y = (self.left_y - 2.0).max(PADDLE_HEIGHT / 2.0),
            KeyCode::Char('s') => {
                self.left_y = (self.left_y + 2.0).min(HEIGHT - PADDLE_HEIGHT / 2.0)
            }
            KeyCode::Up => self.right_y = (self.right_y - 2.0).max(PADDLE_HEIGHT / 2.0),
            KeyCode::Down => self.right_y = (self.right_y + 2.0).min(HEIGHT - PADDLE_HEIGHT / 2.0),
            KeyCode::Char(' ') => self.paused = !self.paused,
            KeyCode::Char('r') => self.reset(),
            _ => {}
        }
    }
    pub fn update(&mut self, dt: f32) {
        if self.paused || self.result != Result::Playing {
            return;
        }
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

#[cfg(test)]
mod tests {
    use super::*;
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
