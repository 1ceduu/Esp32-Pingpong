#![cfg_attr(not(test), no_std)]

pub mod game;
pub mod render;

pub use game::{
    Game, GameMode, GameState, InputState, PauseOption, ResumeState, Server, Winner, BALL_SIZE,
    DEUCE_SCORE, LEFT_PADDLE_X, MAX_SCORE, PADDLE_HEIGHT, PADDLE_WIDTH, PLAY_BOTTOM, PLAY_TOP,
    RIGHT_PADDLE_X, SCREEN_HEIGHT, SCREEN_WIDTH, SERVES_PER_TURN, WINNING_SCORE,
};
pub use render::render;
