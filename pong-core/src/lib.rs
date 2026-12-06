#![cfg_attr(not(test), no_std)]

pub mod game;
pub mod render;

pub use game::{
    Game, GameMode, GameState, InputState, Winner, BALL_SIZE, LEFT_PADDLE_X, PADDLE_HEIGHT,
    PADDLE_WIDTH, PLAY_BOTTOM, PLAY_TOP, RIGHT_PADDLE_X, SCREEN_HEIGHT, SCREEN_WIDTH,
    WINNING_SCORE,
};
pub use render::render;
