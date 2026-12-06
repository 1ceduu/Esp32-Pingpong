/// Display dimensions for a 0.96" 128x64 SSD1306 OLED.
pub const SCREEN_WIDTH: i32 = 128;
pub const SCREEN_HEIGHT: i32 = 64;

/// Playable vertical bounds (leaving 1px top and bottom borders at y=0 and y=63).
pub const PLAY_TOP: i32 = 1;
pub const PLAY_BOTTOM: i32 = SCREEN_HEIGHT - 1;

/// Paddle geometry (pixels).
pub const PADDLE_WIDTH: i32 = 3;
pub const PADDLE_HEIGHT: i32 = 14;
pub const LEFT_PADDLE_X: i32 = 4;
pub const RIGHT_PADDLE_X: i32 = SCREEN_WIDTH - 4 - PADDLE_WIDTH;

/// Ball geometry (pixels).
pub const BALL_SIZE: i32 = 3;

/// Standard table tennis target score to win a game.
pub const WINNING_SCORE: u8 = 11;

/// Score at which a tied game enters deuce (win by 2, 1 serve each).
pub const DEUCE_SCORE: u8 = 10;

/// Hard score cap during extended deuce (first to 21 wins regardless of margin).
pub const MAX_SCORE: u8 = 21;

/// Number of consecutive serves per player before deuce.
pub const SERVES_PER_TURN: u8 = 2;

/// Fixed-point sub-pixel scale (4 fractional bits: 1 px = 16 units).
pub const FP_SCALE: i32 = 16;

const PLAY_TOP_FP: i32 = PLAY_TOP * FP_SCALE;
const PLAY_BOTTOM_FP: i32 = PLAY_BOTTOM * FP_SCALE;
const PADDLE_HEIGHT_FP: i32 = PADDLE_HEIGHT * FP_SCALE;
const BALL_SIZE_FP: i32 = BALL_SIZE * FP_SCALE;

/// Movement tuning for a 30 FPS fixed-timestep loop.
const PADDLE_SPEED_FP: i32 = 36; // 2.25 px/frame
const AI_MAX_SPEED_FP: i32 = 26; // 1.625 px/frame (fair & beatable)
const AI_DEADZONE_FP: i32 = 24; // 1.5 px deadzone to avoid jitter

const BALL_BASE_VX_FP: i32 = 28; // 1.75 px/frame
const BALL_RALLY_ACCEL_FP: i32 = 3; // +0.1875 px/frame per paddle hit
const BALL_MAX_VX_FP: i32 = 64; // 4.0 px/frame cap
const BALL_MAX_VY_FP: i32 = 44; // 2.75 px/frame vertical cap

/// State pause durations in frames (at 30 FPS).
const SERVE_PAUSE_FRAMES: u8 = 24; // ~0.8 s
const GAME_OVER_LOCKOUT_FRAMES: u8 = 18; // ~0.6 s

/// Playable game mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameMode {
    OnePlayerAi,
    TwoPlayer,
}

/// Active display output target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayTarget {
    Oled,
    Browser,
}

impl DisplayTarget {
    pub const fn toggled(self) -> Self {
        match self {
            Self::Oled => Self::Browser,
            Self::Browser => Self::Oled,
        }
    }
}

/// Selectable rows on the Title screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitleOption {
    OnePlayerAi,
    TwoPlayer,
    SwitchDisplay,
}

/// Winner of a finished match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Winner {
    Player1,
    Player2,
    Ai,
}

/// Which side is currently serving.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Server {
    Left,
    Right,
}

impl Server {
    pub const fn other(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }

    pub const fn serves_right(self) -> bool {
        matches!(self, Self::Left)
    }
}

/// Menu options available while the match is paused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PauseOption {
    Resume,
    EndGame,
}

/// Active match state preserved across a pause so resuming picks up seamlessly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResumeState {
    Serving { frames_left: u8, serve_right: bool },
    Playing,
}

/// High-level game state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameState {
    Title,
    Serving {
        frames_left: u8,
        serve_right: bool,
    },
    Playing,
    Paused {
        selection: PauseOption,
        resume_state: ResumeState,
    },
    GameOver {
        winner: Winner,
        lockout_frames: u8,
    },
}

/// Snapshot of the 5 push buttons (true = pressed).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InputState {
    pub p1_up: bool,
    pub p1_down: bool,
    pub p2_up: bool,
    pub p2_down: bool,
    pub pause: bool,
}

impl InputState {
    pub const fn any_pressed(self) -> bool {
        self.p1_up || self.p1_down || self.p2_up || self.p2_down || self.pause
    }
}

/// Deterministic fixed-point Ping Pong game state.
#[derive(Debug, Clone)]
pub struct Game {
    state: GameState,
    mode: GameMode,
    display_target: DisplayTarget,
    title_option: TitleOption,
    left_score: u8,
    right_score: u8,
    initial_server: Server,
    left_paddle_y_fp: i32,
    right_paddle_y_fp: i32,
    ball_x_fp: i32,
    ball_y_fp: i32,
    ball_vx_fp: i32,
    ball_vy_fp: i32,
    prev_input: InputState,
    frame_count: u32,
    rng_state: u32,
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

impl Game {
    /// Creates a new game starting on the Title screen using the local OLED display.
    pub fn new() -> Self {
        let center_paddle_y_fp = Self::centered_paddle_y_fp();
        let (center_ball_x_fp, center_ball_y_fp) = Self::centered_ball_fp();

        Self {
            state: GameState::Title,
            mode: GameMode::OnePlayerAi,
            display_target: DisplayTarget::Oled,
            title_option: TitleOption::OnePlayerAi,
            left_score: 0,
            right_score: 0,
            initial_server: Server::Left,
            left_paddle_y_fp: center_paddle_y_fp,
            right_paddle_y_fp: center_paddle_y_fp,
            ball_x_fp: center_ball_x_fp,
            ball_y_fp: center_ball_y_fp,
            ball_vx_fp: 0,
            ball_vy_fp: 0,
            prev_input: InputState::default(),
            frame_count: 0,
            rng_state: 0xA3C5_9E1D,
        }
    }

    pub const fn state(&self) -> GameState {
        self.state
    }

    pub const fn mode(&self) -> GameMode {
        self.mode
    }

    pub const fn display_target(&self) -> DisplayTarget {
        self.display_target
    }

    pub fn set_display_target(&mut self, target: DisplayTarget) {
        self.display_target = target;
    }

    pub const fn title_option(&self) -> TitleOption {
        self.title_option
    }

    pub const fn left_score(&self) -> u8 {
        self.left_score
    }

    pub const fn right_score(&self) -> u8 {
        self.right_score
    }

    /// Returns `true` when both players have reached at least [`DEUCE_SCORE`] (10-10 or higher).
    pub const fn is_deuce(&self) -> bool {
        self.left_score >= DEUCE_SCORE && self.right_score >= DEUCE_SCORE
    }

    /// Returns which side holds the current serve under official table tennis rules:
    /// 2 serves each regardless of who scores, switching to 1 serve each during deuce.
    pub const fn current_server(&self) -> Server {
        let total_points = (self.left_score as u16) + (self.right_score as u16);
        let server_turn = if self.is_deuce() {
            total_points
        } else {
            total_points / (SERVES_PER_TURN as u16)
        };

        if server_turn % 2 == 0 {
            self.initial_server
        } else {
            self.initial_server.other()
        }
    }

    /// Returns how many serves remain for the current server (including the active point):
    /// `2` or `1` before deuce, and `1` during deuce.
    pub const fn serves_remaining(&self) -> u8 {
        if self.is_deuce() {
            1
        } else {
            let total_points = (self.left_score as u16) + (self.right_score as u16);
            let served_in_turn = (total_points % (SERVES_PER_TURN as u16)) as u8;
            SERVES_PER_TURN - served_in_turn
        }
    }

    pub const fn left_paddle_y(&self) -> i32 {
        self.left_paddle_y_fp / FP_SCALE
    }

    pub const fn right_paddle_y(&self) -> i32 {
        self.right_paddle_y_fp / FP_SCALE
    }

    pub const fn left_paddle_y_fp(&self) -> i32 {
        self.left_paddle_y_fp
    }

    pub const fn right_paddle_y_fp(&self) -> i32 {
        self.right_paddle_y_fp
    }

    pub const fn ball_pos(&self) -> (i32, i32) {
        (self.ball_x_fp / FP_SCALE, self.ball_y_fp / FP_SCALE)
    }

    pub const fn ball_pos_fp(&self) -> (i32, i32) {
        (self.ball_x_fp, self.ball_y_fp)
    }

    pub const fn ball_vel_fp(&self) -> (i32, i32) {
        (self.ball_vx_fp, self.ball_vy_fp)
    }

    pub const fn frame_count(&self) -> u32 {
        self.frame_count
    }

    #[cfg(test)]
    pub(crate) fn set_scores_for_test(&mut self, left: u8, right: u8) {
        self.left_score = left;
        self.right_score = right;
    }

    /// Advances the simulation by one frame (designed for 30 FPS).
    pub fn update(&mut self, input: InputState) {
        self.frame_count = self.frame_count.wrapping_add(1);

        // Mix user button timing into the PRNG so serves vary naturally across games.
        if input.any_pressed() && input != self.prev_input {
            self.rng_state ^= self.frame_count.wrapping_mul(0x9E37_79B9);
            if self.rng_state == 0 {
                self.rng_state = 0xA3C5_9E1D;
            }
        }

        match self.state {
            GameState::Title => self.update_title(input),
            GameState::Serving {
                frames_left,
                serve_right,
            } => self.update_serving(input, frames_left, serve_right),
            GameState::Playing => self.update_playing(input),
            GameState::Paused {
                selection,
                resume_state,
            } => self.update_paused(input, selection, resume_state),
            GameState::GameOver {
                winner,
                lockout_frames,
            } => self.update_game_over(input, winner, lockout_frames),
        }

        self.prev_input = input;
    }

    fn update_title(&mut self, input: InputState) {
        let p1_up_edge = input.p1_up && !self.prev_input.p1_up;
        let p1_down_edge = input.p1_down && !self.prev_input.p1_down;
        let p2_confirm_edge =
            (input.p2_up && !self.prev_input.p2_up) || (input.p2_down && !self.prev_input.p2_down);
        let p1_both_edge =
            (input.p1_up && input.p1_down) && !(self.prev_input.p1_up && self.prev_input.p1_down);
        let pause_edge = input.pause && !self.prev_input.pause;

        if p2_confirm_edge || p1_both_edge || pause_edge {
            match self.title_option {
                TitleOption::OnePlayerAi => {
                    self.mode = GameMode::OnePlayerAi;
                    self.start_match();
                }
                TitleOption::TwoPlayer => {
                    self.mode = GameMode::TwoPlayer;
                    self.start_match();
                }
                TitleOption::SwitchDisplay => {
                    self.display_target = self.display_target.toggled();
                    self.title_option = TitleOption::OnePlayerAi;
                    self.mode = GameMode::OnePlayerAi;
                }
            }
            return;
        }

        if p1_up_edge {
            self.title_option = match self.title_option {
                TitleOption::OnePlayerAi => TitleOption::OnePlayerAi,
                TitleOption::TwoPlayer => TitleOption::OnePlayerAi,
                TitleOption::SwitchDisplay => TitleOption::TwoPlayer,
            };
        } else if p1_down_edge {
            self.title_option = match self.title_option {
                TitleOption::OnePlayerAi => TitleOption::TwoPlayer,
                TitleOption::TwoPlayer => TitleOption::SwitchDisplay,
                TitleOption::SwitchDisplay => TitleOption::SwitchDisplay,
            };
        }

        match self.title_option {
            TitleOption::OnePlayerAi => self.mode = GameMode::OnePlayerAi,
            TitleOption::TwoPlayer => self.mode = GameMode::TwoPlayer,
            TitleOption::SwitchDisplay => {}
        }
    }

    fn start_match(&mut self) {
        self.reset_court();
        self.initial_server = if (self.next_rand() & 1) == 0 {
            Server::Left
        } else {
            Server::Right
        };
        self.reset_ball_for_serve(self.current_server().serves_right());
    }

    fn reset_court(&mut self) {
        self.left_score = 0;
        self.right_score = 0;
        let center_y = Self::centered_paddle_y_fp();
        self.left_paddle_y_fp = center_y;
        self.right_paddle_y_fp = center_y;
        let (bx, by) = Self::centered_ball_fp();
        self.ball_x_fp = bx;
        self.ball_y_fp = by;
        self.ball_vx_fp = 0;
        self.ball_vy_fp = 0;
    }

    fn reset_ball_for_serve(&mut self, serve_right: bool) {
        let (bx, by) = Self::centered_ball_fp();
        self.ball_x_fp = bx;
        self.ball_y_fp = by;
        self.ball_vx_fp = 0;
        self.ball_vy_fp = 0;
        self.state = GameState::Serving {
            frames_left: SERVE_PAUSE_FRAMES,
            serve_right,
        };
    }

    fn update_serving(&mut self, input: InputState, frames_left: u8, serve_right: bool) {
        if input.pause && !self.prev_input.pause {
            self.state = GameState::Paused {
                selection: PauseOption::Resume,
                resume_state: ResumeState::Serving {
                    frames_left,
                    serve_right,
                },
            };
            return;
        }

        self.update_paddles(input);

        if frames_left <= 1 {
            let dir = if serve_right { 1 } else { -1 };
            self.ball_vx_fp = dir * BALL_BASE_VX_FP;
            // Pick an initial vertical velocity in {-18, -12, -6, 6, 12, 18}.
            let r = self.next_rand();
            let mag = (((r >> 1) % 3) as i32 + 1) * 6;
            let sign = if (r & 1) == 0 { 1 } else { -1 };
            self.ball_vy_fp = sign * mag;
            self.state = GameState::Playing;
        } else {
            self.state = GameState::Serving {
                frames_left: frames_left - 1,
                serve_right,
            };
        }
    }

    fn update_playing(&mut self, input: InputState) {
        if input.pause && !self.prev_input.pause {
            self.state = GameState::Paused {
                selection: PauseOption::Resume,
                resume_state: ResumeState::Playing,
            };
            return;
        }

        self.update_paddles(input);

        // Advance ball
        self.ball_x_fp += self.ball_vx_fp;
        self.ball_y_fp += self.ball_vy_fp;

        // Top / bottom wall reflection
        let max_ball_y_fp = PLAY_BOTTOM_FP - BALL_SIZE_FP;
        if self.ball_y_fp <= PLAY_TOP_FP {
            self.ball_y_fp = PLAY_TOP_FP;
            self.ball_vy_fp = self.ball_vy_fp.abs();
        } else if self.ball_y_fp >= max_ball_y_fp {
            self.ball_y_fp = max_ball_y_fp;
            self.ball_vy_fp = -self.ball_vy_fp.abs();
        }

        // Left paddle collision (only while traveling left)
        let left_paddle_right_fp = (LEFT_PADDLE_X + PADDLE_WIDTH) * FP_SCALE;
        let left_paddle_left_fp = LEFT_PADDLE_X * FP_SCALE;
        if self.ball_vx_fp < 0
            && self.ball_x_fp <= left_paddle_right_fp
            && self.ball_x_fp + BALL_SIZE_FP >= left_paddle_left_fp
            && self.ball_overlaps_paddle_y(self.left_paddle_y_fp)
        {
            self.ball_x_fp = left_paddle_right_fp;
            self.bounce_off_paddle(self.left_paddle_y_fp, true);
        }

        // Right paddle collision (only while traveling right)
        let right_paddle_left_fp = RIGHT_PADDLE_X * FP_SCALE;
        let right_paddle_right_fp = (RIGHT_PADDLE_X + PADDLE_WIDTH) * FP_SCALE;
        if self.ball_vx_fp > 0
            && self.ball_x_fp + BALL_SIZE_FP >= right_paddle_left_fp
            && self.ball_x_fp <= right_paddle_right_fp
            && self.ball_overlaps_paddle_y(self.right_paddle_y_fp)
        {
            self.ball_x_fp = right_paddle_left_fp - BALL_SIZE_FP;
            self.bounce_off_paddle(self.right_paddle_y_fp, false);
        }

        // Scoring check
        if self.ball_x_fp + BALL_SIZE_FP <= 0 {
            self.score_point(false);
        } else if self.ball_x_fp >= SCREEN_WIDTH * FP_SCALE {
            self.score_point(true);
        }
    }

    fn update_paused(
        &mut self,
        input: InputState,
        selection: PauseOption,
        resume_state: ResumeState,
    ) {
        let up_edge =
            (input.p1_up && !self.prev_input.p1_up) || (input.p2_up && !self.prev_input.p2_up);
        let down_edge = (input.p1_down && !self.prev_input.p1_down)
            || (input.p2_down && !self.prev_input.p2_down);
        let pause_edge = input.pause && !self.prev_input.pause;

        if pause_edge {
            match selection {
                PauseOption::Resume => {
                    self.state = match resume_state {
                        ResumeState::Serving {
                            frames_left,
                            serve_right,
                        } => GameState::Serving {
                            frames_left,
                            serve_right,
                        },
                        ResumeState::Playing => GameState::Playing,
                    };
                }
                PauseOption::EndGame => {
                    self.reset_court();
                    self.state = GameState::Title;
                }
            }
            return;
        }

        if up_edge {
            self.state = GameState::Paused {
                selection: PauseOption::Resume,
                resume_state,
            };
        } else if down_edge {
            self.state = GameState::Paused {
                selection: PauseOption::EndGame,
                resume_state,
            };
        }
    }

    fn update_game_over(&mut self, input: InputState, winner: Winner, lockout_frames: u8) {
        if lockout_frames > 0 {
            self.state = GameState::GameOver {
                winner,
                lockout_frames: lockout_frames - 1,
            };
            return;
        }

        let any_edge = (input.p1_up && !self.prev_input.p1_up)
            || (input.p1_down && !self.prev_input.p1_down)
            || (input.p2_up && !self.prev_input.p2_up)
            || (input.p2_down && !self.prev_input.p2_down)
            || (input.pause && !self.prev_input.pause);

        if any_edge {
            self.state = GameState::Title;
        }
    }

    fn update_paddles(&mut self, input: InputState) {
        // Left paddle (Player 1)
        let mut p1_delta = 0;
        if input.p1_up {
            p1_delta -= PADDLE_SPEED_FP;
        }
        if input.p1_down {
            p1_delta += PADDLE_SPEED_FP;
        }
        self.left_paddle_y_fp = Self::clamp_paddle_y_fp(self.left_paddle_y_fp + p1_delta);

        // Right paddle (Player 2 or AI)
        match self.mode {
            GameMode::TwoPlayer => {
                let mut p2_delta = 0;
                if input.p2_up {
                    p2_delta -= PADDLE_SPEED_FP;
                }
                if input.p2_down {
                    p2_delta += PADDLE_SPEED_FP;
                }
                self.right_paddle_y_fp = Self::clamp_paddle_y_fp(self.right_paddle_y_fp + p2_delta);
            }
            GameMode::OnePlayerAi => {
                self.update_ai_paddle();
            }
        }
    }

    fn update_ai_paddle(&mut self) {
        let paddle_center_fp = self.right_paddle_y_fp + PADDLE_HEIGHT_FP / 2;
        let target_center_fp = if self.ball_vx_fp > 0 {
            self.ball_y_fp + BALL_SIZE_FP / 2
        } else {
            // Drift gently toward vertical center when the ball is heading away.
            (PLAY_TOP_FP + PLAY_BOTTOM_FP) / 2
        };

        let diff = target_center_fp - paddle_center_fp;
        if diff.abs() <= AI_DEADZONE_FP {
            return;
        }

        let step = if self.ball_vx_fp > 0 {
            diff.clamp(-AI_MAX_SPEED_FP, AI_MAX_SPEED_FP)
        } else {
            let return_speed = AI_MAX_SPEED_FP / 2;
            diff.clamp(-return_speed, return_speed)
        };

        self.right_paddle_y_fp = Self::clamp_paddle_y_fp(self.right_paddle_y_fp + step);
    }

    fn ball_overlaps_paddle_y(&self, paddle_y_fp: i32) -> bool {
        self.ball_y_fp + BALL_SIZE_FP >= paddle_y_fp
            && self.ball_y_fp <= paddle_y_fp + PADDLE_HEIGHT_FP
    }

    fn bounce_off_paddle(&mut self, paddle_y_fp: i32, send_right: bool) {
        let next_speed = (self.ball_vx_fp.abs() + BALL_RALLY_ACCEL_FP).min(BALL_MAX_VX_FP);
        self.ball_vx_fp = if send_right { next_speed } else { -next_speed };

        let paddle_center_fp = paddle_y_fp + PADDLE_HEIGHT_FP / 2;
        let ball_center_fp = self.ball_y_fp + BALL_SIZE_FP / 2;
        let offset_fp = ball_center_fp - paddle_center_fp;

        // Scale hit offset into vertical velocity so edge hits deflect steeply.
        let half_span_fp = (PADDLE_HEIGHT_FP + BALL_SIZE_FP) / 2;
        let deflected_vy = (offset_fp * BALL_MAX_VY_FP) / half_span_fp;
        self.ball_vy_fp = deflected_vy.clamp(-BALL_MAX_VY_FP, BALL_MAX_VY_FP);
    }

    fn score_point(&mut self, left_scored: bool) {
        if left_scored {
            self.left_score = self.left_score.saturating_add(1);
        } else {
            self.right_score = self.right_score.saturating_add(1);
        }

        if let Some(winner) = self.check_winner() {
            self.state = GameState::GameOver {
                winner,
                lockout_frames: GAME_OVER_LOCKOUT_FRAMES,
            };
            return;
        }

        let serve_right = self.current_server().serves_right();
        self.reset_ball_for_serve(serve_right);
    }

    const fn check_winner(&self) -> Option<Winner> {
        let left_won = self.left_score >= MAX_SCORE
            || (self.left_score >= WINNING_SCORE
                && self.left_score.saturating_sub(self.right_score) >= 2);
        if left_won {
            return Some(Winner::Player1);
        }

        let right_won = self.right_score >= MAX_SCORE
            || (self.right_score >= WINNING_SCORE
                && self.right_score.saturating_sub(self.left_score) >= 2);
        if right_won {
            return Some(match self.mode {
                GameMode::OnePlayerAi => Winner::Ai,
                GameMode::TwoPlayer => Winner::Player2,
            });
        }

        None
    }

    const fn clamp_paddle_y_fp(y_fp: i32) -> i32 {
        let max_y = PLAY_BOTTOM_FP - PADDLE_HEIGHT_FP;
        if y_fp < PLAY_TOP_FP {
            PLAY_TOP_FP
        } else if y_fp > max_y {
            max_y
        } else {
            y_fp
        }
    }

    const fn centered_paddle_y_fp() -> i32 {
        (PLAY_TOP_FP + PLAY_BOTTOM_FP - PADDLE_HEIGHT_FP) / 2
    }

    const fn centered_ball_fp() -> (i32, i32) {
        (
            (SCREEN_WIDTH * FP_SCALE - BALL_SIZE_FP) / 2,
            (PLAY_TOP_FP + PLAY_BOTTOM_FP - BALL_SIZE_FP) / 2,
        )
    }

    fn next_rand(&mut self) -> u32 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn advance_until_playing(game: &mut Game) {
        for _ in 0..40 {
            if game.state() == GameState::Playing {
                return;
            }
            game.update(InputState::default());
        }
        panic!("game never transitioned to Playing: {:?}", game.state());
    }

    #[test]
    fn title_mode_selection_and_start_via_p2() {
        let mut game = Game::new();
        assert_eq!(game.state(), GameState::Title);
        assert_eq!(game.mode(), GameMode::OnePlayerAi);

        // Select 2P with P1 Down
        game.update(InputState {
            p1_down: true,
            ..Default::default()
        });
        assert_eq!(game.mode(), GameMode::TwoPlayer);

        // Select 1P with P1 Up
        game.update(InputState {
            p1_up: true,
            ..Default::default()
        });
        assert_eq!(game.mode(), GameMode::OnePlayerAi);

        // Release and press P2 Up to start
        game.update(InputState::default());
        game.update(InputState {
            p2_up: true,
            ..Default::default()
        });
        assert!(matches!(game.state(), GameState::Serving { .. }));
    }

    #[test]
    fn title_can_start_with_dual_p1_buttons() {
        let mut game = Game::new();
        game.update(InputState {
            p1_up: true,
            p1_down: true,
            ..Default::default()
        });
        assert!(matches!(game.state(), GameState::Serving { .. }));
    }

    #[test]
    fn ball_bounces_off_top_and_bottom_walls() {
        let mut game = Game::new();
        game.state = GameState::Playing;
        game.ball_x_fp = 64 * FP_SCALE;
        game.ball_y_fp = (PLAY_TOP + 1) * FP_SCALE;
        game.ball_vx_fp = BALL_BASE_VX_FP;
        game.ball_vy_fp = -32;

        game.update(InputState::default());
        assert!(
            game.ball_vy_fp > 0,
            "ball should bounce downward off top wall"
        );
        assert_eq!(game.ball_pos().1, PLAY_TOP);

        game.ball_y_fp = (PLAY_BOTTOM - BALL_SIZE - 1) * FP_SCALE;
        game.ball_vy_fp = 32;
        game.update(InputState::default());
        assert!(
            game.ball_vy_fp < 0,
            "ball should bounce upward off bottom wall"
        );
        assert_eq!(game.ball_pos().1, PLAY_BOTTOM - BALL_SIZE);
    }

    #[test]
    fn paddle_collision_reverses_ball_accelerates_and_deflects() {
        let mut game = Game::new();
        game.mode = GameMode::TwoPlayer;
        game.state = GameState::Playing;
        game.left_paddle_y_fp = 24 * FP_SCALE;
        // Approach left paddle near its bottom edge
        game.ball_x_fp = (LEFT_PADDLE_X + PADDLE_WIDTH + 1) * FP_SCALE;
        game.ball_y_fp = 34 * FP_SCALE;
        game.ball_vx_fp = -BALL_BASE_VX_FP;
        game.ball_vy_fp = 0;

        game.update(InputState::default());
        assert_eq!(game.ball_vx_fp, BALL_BASE_VX_FP + BALL_RALLY_ACCEL_FP);
        assert!(
            game.ball_vy_fp > 0,
            "hitting lower half of paddle should deflect ball downward"
        );
    }

    #[test]
    fn speed_is_capped_after_long_rally() {
        let mut game = Game::new();
        game.ball_vx_fp = -BALL_MAX_VX_FP;
        game.bounce_off_paddle(20 * FP_SCALE, true);
        assert_eq!(game.ball_vx_fp, BALL_MAX_VX_FP);
    }

    #[test]
    fn scoring_reaches_game_over_and_returns_to_title() {
        let mut game = Game::new();
        game.mode = GameMode::OnePlayerAi;
        game.state = GameState::Playing;
        game.left_score = WINNING_SCORE - 1;
        game.ball_x_fp = (SCREEN_WIDTH - 1) * FP_SCALE;
        game.ball_vx_fp = BALL_BASE_VX_FP;

        game.update(InputState::default());
        assert_eq!(game.left_score(), WINNING_SCORE);
        assert_eq!(
            game.state(),
            GameState::GameOver {
                winner: Winner::Player1,
                lockout_frames: GAME_OVER_LOCKOUT_FRAMES
            }
        );

        // Pressing a button during lockout should not exit GameOver
        game.update(InputState {
            p1_up: true,
            ..Default::default()
        });
        assert!(matches!(game.state(), GameState::GameOver { .. }));

        // Wait out lockout frames
        for _ in 0..GAME_OVER_LOCKOUT_FRAMES {
            game.update(InputState::default());
        }
        // Clean button press returns to Title
        game.update(InputState {
            p1_up: true,
            ..Default::default()
        });
        assert_eq!(game.state(), GameState::Title);
    }

    #[test]
    fn ai_tracks_incoming_ball_within_bounds() {
        let mut game = Game::new();
        game.update(InputState {
            p2_up: true,
            ..Default::default()
        });
        advance_until_playing(&mut game);

        game.ball_x_fp = 64 * FP_SCALE;
        game.ball_y_fp = (PLAY_TOP + 2) * FP_SCALE;
        game.ball_vx_fp = BALL_BASE_VX_FP;
        game.ball_vy_fp = 0;

        let initial_ai_y = game.right_paddle_y();
        for _ in 0..10 {
            game.update(InputState::default());
            assert!(game.right_paddle_y() >= PLAY_TOP);
            assert!(game.right_paddle_y() <= PLAY_BOTTOM - PADDLE_HEIGHT);
        }
        assert!(
            game.right_paddle_y() < initial_ai_y,
            "AI paddle should move up toward incoming high ball"
        );
    }

    #[test]
    fn table_tennis_first_to_11_wins_by_at_least_two() {
        let mut game = Game::new();
        game.mode = GameMode::TwoPlayer;
        game.state = GameState::Playing;
        game.left_score = 10;
        game.right_score = 9;
        assert!(!game.is_deuce());

        game.score_point(true);
        assert_eq!(game.left_score(), 11);
        assert_eq!(game.right_score(), 9);
        assert_eq!(
            game.state(),
            GameState::GameOver {
                winner: Winner::Player1,
                lockout_frames: GAME_OVER_LOCKOUT_FRAMES,
            }
        );
    }

    #[test]
    fn deuce_at_10_10_requires_two_point_lead_and_caps_at_21() {
        let mut game = Game::new();
        game.mode = GameMode::TwoPlayer;
        game.state = GameState::Playing;
        game.left_score = 10;
        game.right_score = 9;

        // Right scores -> 10-10 deuce
        game.score_point(false);
        assert_eq!((game.left_score(), game.right_score()), (10, 10));
        assert!(game.is_deuce());
        assert!(matches!(game.state(), GameState::Serving { .. }));

        // 11-10 does not win
        game.score_point(true);
        assert_eq!((game.left_score(), game.right_score()), (11, 10));
        assert!(game.is_deuce());
        assert!(matches!(game.state(), GameState::Serving { .. }));

        // 11-11 tied again
        game.score_point(false);
        assert_eq!((game.left_score(), game.right_score()), (11, 11));
        assert!(matches!(game.state(), GameState::Serving { .. }));

        // Climb to 20-20 alternating points (never reaches a 2-point lead)
        for _ in 0..9 {
            game.score_point(true);
            assert!(matches!(game.state(), GameState::Serving { .. }));
            game.score_point(false);
            assert!(matches!(game.state(), GameState::Serving { .. }));
        }
        assert_eq!((game.left_score(), game.right_score()), (20, 20));
        assert!(game.is_deuce());

        // Next point hits MAX_SCORE (21) and immediately wins even by 1 point
        game.score_point(false);
        assert_eq!((game.left_score(), game.right_score()), (20, 21));
        assert_eq!(
            game.state(),
            GameState::GameOver {
                winner: Winner::Player2,
                lockout_frames: GAME_OVER_LOCKOUT_FRAMES,
            }
        );

        // Also verify winning by 2 in mid-deuce (e.g., 13-11)
        let mut mid_deuce = Game::new();
        mid_deuce.mode = GameMode::OnePlayerAi;
        mid_deuce.left_score = 11;
        mid_deuce.right_score = 11;
        mid_deuce.score_point(true);
        assert!(matches!(mid_deuce.state(), GameState::Serving { .. }));
        mid_deuce.score_point(true);
        assert_eq!(
            mid_deuce.state(),
            GameState::GameOver {
                winner: Winner::Player1,
                lockout_frames: GAME_OVER_LOCKOUT_FRAMES,
            }
        );
    }

    #[test]
    fn serve_rotates_every_two_points_regardless_of_scorer_and_every_one_in_deuce() {
        let mut game = Game::new();
        game.initial_server = Server::Left;
        game.left_score = 0;
        game.right_score = 0;

        // 0-0: Left serves (2 remaining)
        assert_eq!(game.current_server(), Server::Left);
        assert_eq!(game.serves_remaining(), 2);

        // Right scores -> 0-1: still Left's serve (1 remaining)
        game.score_point(false);
        assert_eq!(game.current_server(), Server::Left);
        assert_eq!(game.serves_remaining(), 1);
        assert_eq!(
            game.state(),
            GameState::Serving {
                frames_left: SERVE_PAUSE_FRAMES,
                serve_right: true,
            }
        );

        // Left scores -> 1-1 (total 2): switches to Right (2 remaining)
        game.score_point(true);
        assert_eq!(game.current_server(), Server::Right);
        assert_eq!(game.serves_remaining(), 2);
        assert_eq!(
            game.state(),
            GameState::Serving {
                frames_left: SERVE_PAUSE_FRAMES,
                serve_right: false,
            }
        );

        // Left scores -> 2-1 (total 3): still Right's serve (1 remaining)
        game.score_point(true);
        assert_eq!(game.current_server(), Server::Right);
        assert_eq!(game.serves_remaining(), 1);
        assert_eq!(
            game.state(),
            GameState::Serving {
                frames_left: SERVE_PAUSE_FRAMES,
                serve_right: false,
            }
        );

        // Right scores -> 2-2 (total 4): back to Left (2 remaining)
        game.score_point(false);
        assert_eq!(game.current_server(), Server::Left);
        assert_eq!(game.serves_remaining(), 2);
        assert_eq!(
            game.state(),
            GameState::Serving {
                frames_left: SERVE_PAUSE_FRAMES,
                serve_right: true,
            }
        );

        // Jump to 9-9 (total 18: 18/2 = 9 odd -> Right's 1st serve)
        game.left_score = 9;
        game.right_score = 9;
        assert_eq!(game.current_server(), Server::Right);
        assert_eq!(game.serves_remaining(), 2);

        // 10-9 (total 19 -> Right's 2nd serve)
        game.score_point(true);
        assert_eq!(game.current_server(), Server::Right);
        assert_eq!(game.serves_remaining(), 1);

        // 10-10 (deuce! total 20 -> Left's 1 serve)
        game.score_point(false);
        assert!(game.is_deuce());
        assert_eq!(game.current_server(), Server::Left);
        assert_eq!(game.serves_remaining(), 1);
        assert_eq!(
            game.state(),
            GameState::Serving {
                frames_left: SERVE_PAUSE_FRAMES,
                serve_right: true,
            }
        );

        // 11-10 (deuce, total 21 -> Right's 1 serve)
        game.score_point(true);
        assert_eq!(game.current_server(), Server::Right);
        assert_eq!(game.serves_remaining(), 1);
        assert_eq!(
            game.state(),
            GameState::Serving {
                frames_left: SERVE_PAUSE_FRAMES,
                serve_right: false,
            }
        );

        // 11-11 (deuce, total 22 -> Left's 1 serve)
        game.score_point(false);
        assert_eq!(game.current_server(), Server::Left);
        assert_eq!(game.serves_remaining(), 1);
    }

    #[test]
    fn pause_freezes_playing_game_and_can_resume_or_end() {
        let mut game = Game::new();
        game.mode = GameMode::TwoPlayer;
        game.state = GameState::Playing;
        game.left_score = 4;
        game.right_score = 3;
        game.ball_x_fp = 50 * FP_SCALE;
        game.ball_y_fp = 25 * FP_SCALE;
        game.ball_vx_fp = BALL_BASE_VX_FP;
        game.ball_vy_fp = 12;
        let saved_ball = game.ball_pos();
        let saved_p1 = game.left_paddle_y();

        // Press Pause
        game.update(InputState {
            pause: true,
            p1_up: true,
            ..Default::default()
        });
        assert_eq!(
            game.state(),
            GameState::Paused {
                selection: PauseOption::Resume,
                resume_state: ResumeState::Playing,
            }
        );
        // Simulation must be frozen
        assert_eq!(game.ball_pos(), saved_ball);
        assert_eq!(game.left_paddle_y(), saved_p1);

        // Holding Pause should not immediately resume
        game.update(InputState {
            pause: true,
            ..Default::default()
        });
        assert!(matches!(game.state(), GameState::Paused { .. }));

        // Release Pause, then press Pause again to Resume
        game.update(InputState::default());
        game.update(InputState {
            pause: true,
            ..Default::default()
        });
        assert_eq!(game.state(), GameState::Playing);
        assert_eq!(game.ball_pos(), saved_ball);

        // Release Pause, advance 1 frame to verify motion resumes
        game.update(InputState::default());
        assert_ne!(game.ball_pos(), saved_ball);

        // Pause again, navigate down to EndGame, confirm with Pause
        game.update(InputState {
            pause: true,
            ..Default::default()
        });
        game.update(InputState::default());
        game.update(InputState {
            p1_down: true,
            ..Default::default()
        });
        assert_eq!(
            game.state(),
            GameState::Paused {
                selection: PauseOption::EndGame,
                resume_state: ResumeState::Playing,
            }
        );

        // Navigate back up with P2 Up, then back down with P2 Down
        game.update(InputState::default());
        game.update(InputState {
            p2_up: true,
            ..Default::default()
        });
        assert_eq!(
            game.state(),
            GameState::Paused {
                selection: PauseOption::Resume,
                resume_state: ResumeState::Playing,
            }
        );
        game.update(InputState::default());
        game.update(InputState {
            p2_down: true,
            ..Default::default()
        });
        assert_eq!(
            game.state(),
            GameState::Paused {
                selection: PauseOption::EndGame,
                resume_state: ResumeState::Playing,
            }
        );

        // Confirm EndGame -> returns to Title and resets scores
        game.update(InputState::default());
        game.update(InputState {
            pause: true,
            ..Default::default()
        });
        assert_eq!(game.state(), GameState::Title);
        assert_eq!((game.left_score(), game.right_score()), (0, 0));
    }

    #[test]
    fn pause_during_serving_preserves_serve_countdown() {
        let mut game = Game::new();
        game.update(InputState {
            pause: true,
            ..Default::default()
        });
        let GameState::Serving {
            frames_left,
            serve_right,
        } = game.state()
        else {
            panic!("expected Serving after pressing pause/start on Title");
        };

        // Release and advance 3 frames
        game.update(InputState::default());
        game.update(InputState::default());
        game.update(InputState::default());
        let expected_frames = frames_left - 3;
        assert_eq!(
            game.state(),
            GameState::Serving {
                frames_left: expected_frames,
                serve_right,
            }
        );

        // Pause during serve
        game.update(InputState {
            pause: true,
            ..Default::default()
        });
        assert_eq!(
            game.state(),
            GameState::Paused {
                selection: PauseOption::Resume,
                resume_state: ResumeState::Serving {
                    frames_left: expected_frames,
                    serve_right,
                },
            }
        );

        // Release and resume
        game.update(InputState::default());
        game.update(InputState {
            pause: true,
            ..Default::default()
        });
        assert_eq!(
            game.state(),
            GameState::Serving {
                frames_left: expected_frames,
                serve_right,
            }
        );
    }

    #[test]
    fn title_third_option_switches_between_oled_and_browser() {
        let mut game = Game::new();
        assert_eq!(game.display_target(), DisplayTarget::Oled);
        assert_eq!(game.title_option(), TitleOption::OnePlayerAi);

        // Move down twice to highlight the 3rd option (Browser)
        game.update(InputState {
            p1_down: true,
            ..Default::default()
        });
        assert_eq!(game.title_option(), TitleOption::TwoPlayer);

        game.update(InputState::default());
        game.update(InputState {
            p1_down: true,
            ..Default::default()
        });
        assert_eq!(game.title_option(), TitleOption::SwitchDisplay);

        // Confirm with Pause -> switches to Browser and resets cursor to 1P vs AI on Title
        game.update(InputState::default());
        game.update(InputState {
            pause: true,
            ..Default::default()
        });
        assert_eq!(game.display_target(), DisplayTarget::Browser);
        assert_eq!(game.state(), GameState::Title);
        assert_eq!(game.title_option(), TitleOption::OnePlayerAi);

        // External host command reverts cleanly back to OLED
        game.set_display_target(DisplayTarget::Oled);
        assert_eq!(game.display_target(), DisplayTarget::Oled);
    }
}
