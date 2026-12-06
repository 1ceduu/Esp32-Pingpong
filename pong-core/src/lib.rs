#![cfg_attr(not(test), no_std)]

pub mod game;
pub mod protocol;
pub mod render;

pub use game::{
    DisplayTarget, Game, GameMode, GameState, InputState, PauseOption, ResumeState, Server,
    TitleOption, Winner, BALL_SIZE, DEUCE_SCORE, FP_SCALE, LEFT_PADDLE_X, MAX_SCORE, PADDLE_HEIGHT,
    PADDLE_WIDTH, PLAY_BOTTOM, PLAY_TOP, RIGHT_PADDLE_X, SCREEN_HEIGHT, SCREEN_WIDTH,
    SERVES_PER_TURN, WINNING_SCORE,
};
pub use protocol::{encode_frame, parse_host_command, HostCommand, MAX_FRAME_LEN};
pub use render::render;
