//! Hardware configuration constants for ESP32 DevKit V1 + 0.96" SSD1306 OLED + 5 starter kit buttons.
//!
//! ## Wiring Summary
//! - **OLED Display (SSD1306 I2C 128x64)**:
//!   - `VCC` -> `3V3`
//!   - `GND` -> `GND`
//!   - `SDA` -> `GPIO21`
//!   - `SCL` -> `GPIO22`
//! - **Push Buttons (Internal `Pull::Up`, active-low to `GND`)**:
//!   - **P1 Up**   -> `GPIO32`
//!   - **P1 Down** -> `GPIO33`
//!   - **P2 Up**   -> `GPIO25`
//!   - **P2 Down** -> `GPIO26`
//!   - **Pause**   -> `GPIO27`

/// I2C bus clock frequency in kHz (400 kHz = Fast Mode, ~23 ms full OLED flush).
pub const I2C_FREQ_KHZ: u32 = 400;

/// 7-bit I2C address of the 0.96" SSD1306 module (usually `0x3C`, sometimes `0x3D`).
pub const OLED_I2C_ADDR: u8 = 0x3C;

/// Target frame duration in microseconds (33,333 us = 30 FPS).
pub const FRAME_TIME_MICROS: u64 = 33_333;

/// USB-to-UART0 baud rate for Web Serial browser display mode.
pub const UART_BAUD_RATE: u32 = 115_200;

/// While displaying on OLED, emit a lightweight status frame every N ticks (~3 Hz)
/// so a connected browser stays informed of the active display target.
pub const OLED_HEARTBEAT_INTERVAL_FRAMES: u32 = 10;
