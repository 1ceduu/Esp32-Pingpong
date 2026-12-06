use embedded_graphics::{
    mono_font::{
        ascii::{FONT_5X8, FONT_6X10, FONT_9X15_BOLD},
        MonoTextStyle,
    },
    pixelcolor::BinaryColor,
    prelude::*,
    primitives::{Line, PrimitiveStyle, PrimitiveStyleBuilder, Rectangle},
    text::{Alignment, Baseline, Text, TextStyleBuilder},
};

use crate::game::{
    DisplayTarget, Game, GameState, PauseOption, ResumeState, Server, TitleOption, Winner,
    BALL_SIZE, LEFT_PADDLE_X, PADDLE_HEIGHT, PADDLE_WIDTH, PLAY_BOTTOM, PLAY_TOP, RIGHT_PADDLE_X,
    SCREEN_HEIGHT, SCREEN_WIDTH,
};

/// Renders the current [`Game`] frame onto any 128x64 monochrome [`DrawTarget`].
pub fn render<D>(game: &Game, display: &mut D) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    match game.state() {
        GameState::Title => render_title(game, display),
        GameState::Serving {
            frames_left,
            serve_right,
        } => render_arena(game, display, Some((frames_left, serve_right))),
        GameState::Playing => render_arena(game, display, None),
        GameState::Paused {
            selection,
            resume_state,
        } => render_paused(game, display, selection, resume_state),
        GameState::GameOver { winner, .. } => render_game_over(game, display, winner),
    }
}

fn render_title<D>(game: &Game, display: &mut D) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let stroke = PrimitiveStyle::with_stroke(BinaryColor::On, 1);
    let title_style = MonoTextStyle::new(&FONT_9X15_BOLD, BinaryColor::On);
    let menu_style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
    let hint_style = MonoTextStyle::new(&FONT_5X8, BinaryColor::On);
    let centered = TextStyleBuilder::new()
        .alignment(Alignment::Center)
        .baseline(Baseline::Top)
        .build();

    // Top & bottom decorative lines
    Line::new(Point::new(0, 0), Point::new(SCREEN_WIDTH - 1, 0))
        .into_styled(stroke)
        .draw(display)?;
    Line::new(
        Point::new(0, SCREEN_HEIGHT - 1),
        Point::new(SCREEN_WIDTH - 1, SCREEN_HEIGHT - 1),
    )
    .into_styled(stroke)
    .draw(display)?;

    Text::with_text_style(
        "ESP32 PONG",
        Point::new(SCREEN_WIDTH / 2, 3),
        title_style,
        centered,
    )
    .draw(display)?;

    let selected = game.title_option();
    let ai_label = if selected == TitleOption::OnePlayerAi {
        "> 1P vs AI"
    } else {
        "  1P vs AI"
    };
    let two_p_label = if selected == TitleOption::TwoPlayer {
        "> 2P LOCAL"
    } else {
        "  2P LOCAL"
    };
    let display_label = match (
        selected == TitleOption::SwitchDisplay,
        game.display_target(),
    ) {
        (true, DisplayTarget::Oled) => "> BROWSER",
        (false, DisplayTarget::Oled) => "  BROWSER",
        (true, DisplayTarget::Browser) => "> OLED",
        (false, DisplayTarget::Browser) => "  OLED",
    };

    Text::with_baseline(ai_label, Point::new(28, 20), menu_style, Baseline::Top).draw(display)?;
    Text::with_baseline(two_p_label, Point::new(28, 30), menu_style, Baseline::Top)
        .draw(display)?;
    Text::with_baseline(display_label, Point::new(28, 40), menu_style, Baseline::Top)
        .draw(display)?;

    Text::with_text_style(
        "PAUSE / P2: OK",
        Point::new(SCREEN_WIDTH / 2, 53),
        hint_style,
        centered,
    )
    .draw(display)?;

    Ok(())
}

fn render_arena<D>(
    game: &Game,
    display: &mut D,
    serve_info: Option<(u8, bool)>,
) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let stroke = PrimitiveStyle::with_stroke(BinaryColor::On, 1);
    let fill = PrimitiveStyle::with_fill(BinaryColor::On);
    let clear_fill = PrimitiveStyle::with_fill(BinaryColor::Off);
    let score_style = MonoTextStyle::new(&FONT_9X15_BOLD, BinaryColor::On);
    let badge_style = MonoTextStyle::new(&FONT_5X8, BinaryColor::On);
    let centered = TextStyleBuilder::new()
        .alignment(Alignment::Center)
        .baseline(Baseline::Top)
        .build();

    // Top & bottom playfield borders
    Line::new(Point::new(0, 0), Point::new(SCREEN_WIDTH - 1, 0))
        .into_styled(stroke)
        .draw(display)?;
    Line::new(
        Point::new(0, SCREEN_HEIGHT - 1),
        Point::new(SCREEN_WIDTH - 1, SCREEN_HEIGHT - 1),
    )
    .into_styled(stroke)
    .draw(display)?;

    // Dashed center net
    let net_x = SCREEN_WIDTH / 2;
    let mut y = PLAY_TOP + 1;
    while y < PLAY_BOTTOM - 2 {
        Line::new(Point::new(net_x, y), Point::new(net_x, y + 2))
            .into_styled(stroke)
            .draw(display)?;
        y += 6;
    }

    // Scores
    let mut left_buf = [0u8; 3];
    let left_str = format_u8(game.left_score(), &mut left_buf);
    Text::with_text_style(
        left_str,
        Point::new(SCREEN_WIDTH / 4, 4),
        score_style,
        centered,
    )
    .draw(display)?;

    let mut right_buf = [0u8; 3];
    let right_str = format_u8(game.right_score(), &mut right_buf);
    Text::with_text_style(
        right_str,
        Point::new((SCREEN_WIDTH * 3) / 4, 4),
        score_style,
        centered,
    )
    .draw(display)?;

    // Serve indicator dots under the active server's score (2 dots or 1 dot remaining)
    let server_x = match game.current_server() {
        Server::Left => SCREEN_WIDTH / 4,
        Server::Right => (SCREEN_WIDTH * 3) / 4,
    };
    if game.serves_remaining() >= 2 {
        Rectangle::new(Point::new(server_x - 3, 20), Size::new(2, 2))
            .into_styled(fill)
            .draw(display)?;
        Rectangle::new(Point::new(server_x + 1, 20), Size::new(2, 2))
            .into_styled(fill)
            .draw(display)?;
    } else {
        Rectangle::new(Point::new(server_x - 1, 20), Size::new(2, 2))
            .into_styled(fill)
            .draw(display)?;
    }

    // Deuce badge at bottom center (clears net behind text for crisp readability)
    if game.is_deuce() {
        Rectangle::new(Point::new(48, 52), Size::new(32, 10))
            .into_styled(clear_fill)
            .draw(display)?;
        Text::with_text_style(
            "DEUCE",
            Point::new(SCREEN_WIDTH / 2, 53),
            badge_style,
            centered,
        )
        .draw(display)?;
    }

    // Left & right paddles
    Rectangle::new(
        Point::new(LEFT_PADDLE_X, game.left_paddle_y()),
        Size::new(PADDLE_WIDTH as u32, PADDLE_HEIGHT as u32),
    )
    .into_styled(fill)
    .draw(display)?;

    Rectangle::new(
        Point::new(RIGHT_PADDLE_X, game.right_paddle_y()),
        Size::new(PADDLE_WIDTH as u32, PADDLE_HEIGHT as u32),
    )
    .into_styled(fill)
    .draw(display)?;

    // Ball (pulses subtly with directional chevron during serve countdown)
    let draw_ball = match serve_info {
        Some((frames, _)) => (frames % 6) >= 2,
        None => true,
    };
    if draw_ball {
        let (bx, by) = game.ball_pos();
        Rectangle::new(
            Point::new(bx, by),
            Size::new(BALL_SIZE as u32, BALL_SIZE as u32),
        )
        .into_styled(fill)
        .draw(display)?;

        if let Some((_, serve_right)) = serve_info {
            if serve_right {
                Line::new(
                    Point::new(bx + BALL_SIZE + 2, by - 1),
                    Point::new(bx + BALL_SIZE + 4, by + 1),
                )
                .into_styled(stroke)
                .draw(display)?;
                Line::new(
                    Point::new(bx + BALL_SIZE + 4, by + 1),
                    Point::new(bx + BALL_SIZE + 2, by + 3),
                )
                .into_styled(stroke)
                .draw(display)?;
            } else {
                Line::new(Point::new(bx - 3, by - 1), Point::new(bx - 5, by + 1))
                    .into_styled(stroke)
                    .draw(display)?;
                Line::new(Point::new(bx - 5, by + 1), Point::new(bx - 3, by + 3))
                    .into_styled(stroke)
                    .draw(display)?;
            }
        }
    }

    Ok(())
}

fn render_paused<D>(
    game: &Game,
    display: &mut D,
    selection: PauseOption,
    resume_state: ResumeState,
) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let serve_info = match resume_state {
        ResumeState::Serving {
            frames_left,
            serve_right,
        } => Some((frames_left, serve_right)),
        ResumeState::Playing => None,
    };
    render_arena(game, display, serve_info)?;

    let dialog_style = PrimitiveStyleBuilder::new()
        .fill_color(BinaryColor::Off)
        .stroke_color(BinaryColor::On)
        .stroke_width(1)
        .build();
    let title_style = MonoTextStyle::new(&FONT_9X15_BOLD, BinaryColor::On);
    let menu_style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
    let hint_style = MonoTextStyle::new(&FONT_5X8, BinaryColor::On);
    let centered = TextStyleBuilder::new()
        .alignment(Alignment::Center)
        .baseline(Baseline::Top)
        .build();

    // Centered modal dialog box over the frozen arena
    Rectangle::new(Point::new(12, 5), Size::new(104, 54))
        .into_styled(dialog_style)
        .draw(display)?;

    Text::with_text_style(
        "PAUSED",
        Point::new(SCREEN_WIDTH / 2, 8),
        title_style,
        centered,
    )
    .draw(display)?;

    let resume_label = if selection == PauseOption::Resume {
        "> RESUME"
    } else {
        "  RESUME"
    };
    let end_label = if selection == PauseOption::EndGame {
        "> END GAME"
    } else {
        "  END GAME"
    };

    Text::with_baseline(resume_label, Point::new(34, 25), menu_style, Baseline::Top)
        .draw(display)?;
    Text::with_baseline(end_label, Point::new(34, 36), menu_style, Baseline::Top).draw(display)?;

    Text::with_text_style(
        "PAUSE BTN: OK",
        Point::new(SCREEN_WIDTH / 2, 48),
        hint_style,
        centered,
    )
    .draw(display)?;

    Ok(())
}

fn render_game_over<D>(game: &Game, display: &mut D, winner: Winner) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let stroke = PrimitiveStyle::with_stroke(BinaryColor::On, 1);
    let banner_style = MonoTextStyle::new(&FONT_9X15_BOLD, BinaryColor::On);
    let body_style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
    let centered = TextStyleBuilder::new()
        .alignment(Alignment::Center)
        .baseline(Baseline::Top)
        .build();

    Line::new(Point::new(0, 0), Point::new(SCREEN_WIDTH - 1, 0))
        .into_styled(stroke)
        .draw(display)?;
    Line::new(
        Point::new(0, SCREEN_HEIGHT - 1),
        Point::new(SCREEN_WIDTH - 1, SCREEN_HEIGHT - 1),
    )
    .into_styled(stroke)
    .draw(display)?;

    let banner = match winner {
        Winner::Player1 => "P1 WINS!",
        Winner::Player2 => "P2 WINS!",
        Winner::Ai => "AI WINS!",
    };
    Text::with_text_style(
        banner,
        Point::new(SCREEN_WIDTH / 2, 8),
        banner_style,
        centered,
    )
    .draw(display)?;

    let mut score_buf = [0u8; 9];
    let score_text = format_score_line(game.left_score(), game.right_score(), &mut score_buf);
    Text::with_text_style(
        score_text,
        Point::new(SCREEN_WIDTH / 2, 29),
        body_style,
        centered,
    )
    .draw(display)?;

    Text::with_text_style(
        "PRESS ANY BTN",
        Point::new(SCREEN_WIDTH / 2, 47),
        body_style,
        centered,
    )
    .draw(display)?;

    Ok(())
}

fn format_u8(val: u8, buf: &mut [u8; 3]) -> &str {
    if val >= 100 {
        buf[0] = b'0' + (val / 100);
        buf[1] = b'0' + ((val / 10) % 10);
        buf[2] = b'0' + (val % 10);
        core::str::from_utf8(&buf[0..3]).unwrap_or("99")
    } else if val >= 10 {
        buf[0] = b'0' + (val / 10);
        buf[1] = b'0' + (val % 10);
        core::str::from_utf8(&buf[0..2]).unwrap_or("0")
    } else {
        buf[0] = b'0' + val;
        core::str::from_utf8(&buf[0..1]).unwrap_or("0")
    }
}

fn format_score_line(left: u8, right: u8, buf: &mut [u8; 9]) -> &str {
    let mut left_tmp = [0u8; 3];
    let mut right_tmp = [0u8; 3];
    let left_bytes = format_u8(left, &mut left_tmp).as_bytes();
    let right_bytes = format_u8(right, &mut right_tmp).as_bytes();

    let mut idx = 0;
    for &b in left_bytes {
        buf[idx] = b;
        idx += 1;
    }
    for &b in b" - " {
        buf[idx] = b;
        idx += 1;
    }
    for &b in right_bytes {
        buf[idx] = b;
        idx += 1;
    }
    core::str::from_utf8(&buf[..idx]).unwrap_or("0 - 0")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::InputState;
    use core::convert::Infallible;

    /// Exact 128x64 monochrome framebuffer for host rendering tests.
    /// Panics if any pixel is drawn outside the SSD1306 screen bounds.
    struct TestDisplay128x64 {
        pixels: [[bool; SCREEN_WIDTH as usize]; SCREEN_HEIGHT as usize],
    }

    impl TestDisplay128x64 {
        fn new() -> Self {
            Self {
                pixels: [[false; SCREEN_WIDTH as usize]; SCREEN_HEIGHT as usize],
            }
        }

        fn lit_pixels(&self) -> usize {
            self.pixels
                .iter()
                .flat_map(|row| row.iter())
                .filter(|&&on| on)
                .count()
        }
    }

    impl OriginDimensions for TestDisplay128x64 {
        fn size(&self) -> Size {
            Size::new(SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32)
        }
    }

    impl DrawTarget for TestDisplay128x64 {
        type Color = BinaryColor;
        type Error = Infallible;

        fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
        where
            I: IntoIterator<Item = Pixel<Self::Color>>,
        {
            for Pixel(Point { x, y }, color) in pixels {
                assert!(
                    (0..SCREEN_WIDTH).contains(&x) && (0..SCREEN_HEIGHT).contains(&y),
                    "pixel ({x}, {y}) is outside 128x64 OLED bounds"
                );
                self.pixels[y as usize][x as usize] = color.is_on();
            }
            Ok(())
        }
    }

    #[test]
    fn renders_title_serving_playing_and_game_over_within_128x64_bounds() {
        let mut game = Game::new();

        // 1. Title screen
        let mut display = TestDisplay128x64::new();
        render(&game, &mut display).unwrap();
        assert!(display.lit_pixels() > 100);

        // 2. Serving screen
        game.update(InputState {
            p2_up: true,
            ..Default::default()
        });
        assert!(matches!(game.state(), GameState::Serving { .. }));
        let mut display = TestDisplay128x64::new();
        render(&game, &mut display).unwrap();
        assert!(display.lit_pixels() > 100);

        // 3. Playing screen
        for _ in 0..30 {
            game.update(InputState::default());
        }
        assert_eq!(game.state(), GameState::Playing);
        let mut display = TestDisplay128x64::new();
        render(&game, &mut display).unwrap();
        assert!(display.lit_pixels() > 100);

        // 4. Serving chevrons in both directions
        for serve_right in [true, false] {
            let mut display = TestDisplay128x64::new();
            render_arena(&game, &mut display, Some((12, serve_right))).unwrap();
            assert!(display.lit_pixels() > 100);
        }

        // 5. Paused screen (Resume and EndGame selections)
        game.update(InputState {
            pause: true,
            ..Default::default()
        });
        assert!(matches!(
            game.state(),
            GameState::Paused {
                selection: PauseOption::Resume,
                ..
            }
        ));
        let mut display = TestDisplay128x64::new();
        render(&game, &mut display).unwrap();
        assert!(display.lit_pixels() > 100);

        game.update(InputState::default());
        game.update(InputState {
            p1_down: true,
            ..Default::default()
        });
        assert!(matches!(
            game.state(),
            GameState::Paused {
                selection: PauseOption::EndGame,
                ..
            }
        ));
        let mut display = TestDisplay128x64::new();
        render(&game, &mut display).unwrap();
        assert!(display.lit_pixels() > 100);

        // 6. Deuce HUD rendering (10-10 and 20-20 double-digit scores)
        game.set_scores_for_test(10, 10);
        assert!(game.is_deuce());
        let mut display = TestDisplay128x64::new();
        render_arena(&game, &mut display, None).unwrap();
        assert!(display.lit_pixels() > 100);

        game.set_scores_for_test(20, 20);
        let mut display = TestDisplay128x64::new();
        render_arena(&game, &mut display, Some((12, true))).unwrap();
        assert!(display.lit_pixels() > 100);

        // 7. Game Over screens for all possible winners
        for winner in [Winner::Player1, Winner::Player2, Winner::Ai] {
            let mut display = TestDisplay128x64::new();
            render_game_over(&game, &mut display, winner).unwrap();
            assert!(display.lit_pixels() > 100);
        }
    }

    #[test]
    fn score_formatting_handles_single_and_double_digits() {
        let mut buf = [0u8; 9];
        assert_eq!(format_score_line(0, 11, &mut buf), "0 - 11");
        assert_eq!(format_score_line(21, 20, &mut buf), "21 - 20");
    }
}
