//! Lightweight `no_std` ASCII line protocol for streaming [`Game`] frames to a host browser
//! (over USB serial today, or WebSockets later) and receiving host display-switch commands.

use crate::game::{
    DisplayTarget, Game, GameMode, GameState, PauseOption, ResumeState, Server, TitleOption, Winner,
};

/// Maximum encoded frame line length in bytes (fits well inside ESP32's 128-byte UART TX FIFO).
pub const MAX_FRAME_LEN: usize = 96;

/// Commands sent from the browser/host back to the ESP32.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostCommand {
    /// Revert output back to the local SSD1306 OLED display.
    SwitchToOled,
    /// Switch output to the browser display and cut the OLED.
    SwitchToBrowser,
}

/// Parses a single incoming byte from the host into a [`HostCommand`], ignoring whitespace/unknown bytes.
pub const fn parse_host_command(byte: u8) -> Option<HostCommand> {
    match byte {
        b'O' | b'o' => Some(HostCommand::SwitchToOled),
        b'B' | b'b' => Some(HostCommand::SwitchToBrowser),
        _ => None,
    }
}

/// Encodes the full sub-pixel [`Game`] snapshot as a single newline-terminated ASCII line:
///
/// `P,<target>,<state>,<arg1>,<arg2>,<mode>,<title_opt>,<lscore>,<rscore>,<server>,<serves_rem>,<deuce>,<lpy_fp>,<rpy_fp>,<bx_fp>,<by_fp>,<bvx_fp>,<bvy_fp>,<frame>\n`
///
/// Returns the number of bytes written into `buf`.
pub fn encode_frame(game: &Game, buf: &mut [u8; MAX_FRAME_LEN]) -> usize {
    let mut w = Writer::new(buf);

    let target_code: u8 = match game.display_target() {
        DisplayTarget::Oled => 0,
        DisplayTarget::Browser => 1,
    };

    let (state_code, arg1, arg2): (u8, u8, u8) = match game.state() {
        GameState::Title => (0, 0, 0),
        GameState::Serving {
            frames_left,
            serve_right,
        } => (1, frames_left, u8::from(serve_right)),
        GameState::Playing => (2, 0, 0),
        GameState::Paused {
            selection,
            resume_state,
        } => {
            let sel = match selection {
                PauseOption::Resume => 0,
                PauseOption::EndGame => 1,
            };
            let res_serving = match resume_state {
                ResumeState::Playing => 0,
                ResumeState::Serving { .. } => 1,
            };
            (3, sel, res_serving)
        }
        GameState::GameOver { winner, .. } => {
            let win_code = match winner {
                Winner::Player1 => 0,
                Winner::Player2 => 1,
                Winner::Ai => 2,
            };
            (4, win_code, 0)
        }
    };

    let mode_code: u8 = match game.mode() {
        GameMode::OnePlayerAi => 0,
        GameMode::TwoPlayer => 1,
    };

    let title_opt_code: u8 = match game.title_option() {
        TitleOption::OnePlayerAi => 0,
        TitleOption::TwoPlayer => 1,
        TitleOption::SwitchDisplay => 2,
    };

    let server_code: u8 = match game.current_server() {
        Server::Left => 0,
        Server::Right => 1,
    };

    let (bx_fp, by_fp) = game.ball_pos_fp();
    let (bvx_fp, bvy_fp) = game.ball_vel_fp();

    w.push_byte(b'P');
    w.push_comma_u32(target_code as u32);
    w.push_comma_u32(state_code as u32);
    w.push_comma_u32(arg1 as u32);
    w.push_comma_u32(arg2 as u32);
    w.push_comma_u32(mode_code as u32);
    w.push_comma_u32(title_opt_code as u32);
    w.push_comma_u32(game.left_score() as u32);
    w.push_comma_u32(game.right_score() as u32);
    w.push_comma_u32(server_code as u32);
    w.push_comma_u32(game.serves_remaining() as u32);
    w.push_comma_u32(u32::from(game.is_deuce()));
    w.push_comma_i32(game.left_paddle_y_fp());
    w.push_comma_i32(game.right_paddle_y_fp());
    w.push_comma_i32(bx_fp);
    w.push_comma_i32(by_fp);
    w.push_comma_i32(bvx_fp);
    w.push_comma_i32(bvy_fp);
    w.push_comma_u32(game.frame_count());
    w.push_byte(b'\n');

    w.len
}

struct Writer<'a> {
    buf: &'a mut [u8],
    len: usize,
}

impl<'a> Writer<'a> {
    fn new(buf: &'a mut [u8]) -> Self {
        Self { buf, len: 0 }
    }

    fn push_byte(&mut self, b: u8) {
        if self.len < self.buf.len() {
            self.buf[self.len] = b;
            self.len += 1;
        }
    }

    fn push_comma_u32(&mut self, mut val: u32) {
        self.push_byte(b',');
        if val == 0 {
            self.push_byte(b'0');
            return;
        }
        let mut digits = [0u8; 10];
        let mut count = 0;
        while val > 0 {
            digits[count] = b'0' + (val % 10) as u8;
            val /= 10;
            count += 1;
        }
        while count > 0 {
            count -= 1;
            self.push_byte(digits[count]);
        }
    }

    fn push_comma_i32(&mut self, val: i32) {
        self.push_byte(b',');
        if val < 0 {
            self.push_byte(b'-');
        }
        let mag = val.unsigned_abs();
        if mag == 0 {
            self.push_byte(b'0');
            return;
        }
        let mut digits = [0u8; 10];
        let mut count = 0;
        let mut v = mag;
        while v > 0 {
            digits[count] = b'0' + (v % 10) as u8;
            v /= 10;
            count += 1;
        }
        while count > 0 {
            count -= 1;
            self.push_byte(digits[count]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::InputState;

    #[test]
    fn encodes_title_and_browser_frames_cleanly() {
        let mut game = Game::new();
        let mut buf = [0u8; MAX_FRAME_LEN];
        let len = encode_frame(&game, &mut buf);
        let line = core::str::from_utf8(&buf[..len]).unwrap();
        assert!(line.starts_with("P,0,0,0,0,0,0,0,0,"));
        assert!(line.ends_with('\n'));
        assert!(len <= MAX_FRAME_LEN);

        // Switch to browser display and start match
        game.set_display_target(DisplayTarget::Browser);
        game.update(InputState {
            pause: true,
            ..Default::default()
        });
        let len = encode_frame(&game, &mut buf);
        let line = core::str::from_utf8(&buf[..len]).unwrap();
        assert!(line.starts_with("P,1,1,"));
        assert!(line.ends_with('\n'));
        assert_eq!(line.trim_end().split(',').count(), 19);
    }

    #[test]
    fn parses_host_commands() {
        assert_eq!(parse_host_command(b'O'), Some(HostCommand::SwitchToOled));
        assert_eq!(parse_host_command(b'o'), Some(HostCommand::SwitchToOled));
        assert_eq!(parse_host_command(b'B'), Some(HostCommand::SwitchToBrowser));
        assert_eq!(parse_host_command(b'b'), Some(HostCommand::SwitchToBrowser));
        assert_eq!(parse_host_command(b'\n'), None);
        assert_eq!(parse_host_command(b'x'), None);
    }
}
