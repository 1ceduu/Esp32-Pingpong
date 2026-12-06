#![no_std]
#![no_main]

mod config;

use esp_backtrace as _;
use esp_hal::{
    clock::CpuClock,
    gpio::{Input, InputConfig, Pull},
    i2c::master::{Config as I2cConfig, I2c},
    time::{Duration, Instant, Rate},
};
use esp_println::println;
use pong_core::{Game, InputState};
use ssd1306::{prelude::*, I2CDisplayInterface, Ssd1306};

esp_bootloader_esp_idf::esp_app_desc!();

#[esp_hal::main]
fn main() -> ! {
    let hal_config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(hal_config);

    println!("ESP32 Ping Pong booting...");

    // 0.96" SSD1306 OLED over I2C0: SDA = GPIO21, SCL = GPIO22
    let i2c = I2c::new(
        peripherals.I2C0,
        I2cConfig::default().with_frequency(Rate::from_khz(config::I2C_FREQ_KHZ)),
    )
    .expect("failed to initialize I2C0")
    .with_sda(peripherals.GPIO21)
    .with_scl(peripherals.GPIO22);

    let interface = I2CDisplayInterface::new_custom_address(i2c, config::OLED_I2C_ADDR);
    let mut display = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode();

    display
        .init()
        .expect("failed to initialize SSD1306 OLED (verify wiring & 0x3C/0x3D address)");
    display.clear_buffer();
    let _ = display.flush();

    // 5x tactile push buttons (internal pull-up, wired between GPIO and GND)
    let btn_cfg = InputConfig::default().with_pull(Pull::Up);
    let p1_up = Input::new(peripherals.GPIO32, btn_cfg);
    let p1_down = Input::new(peripherals.GPIO33, btn_cfg);
    let p2_up = Input::new(peripherals.GPIO25, btn_cfg);
    let p2_down = Input::new(peripherals.GPIO26, btn_cfg);
    let pause = Input::new(peripherals.GPIO27, btn_cfg);

    println!(
        "OLED ready (0x{:02X} @ {} kHz). Buttons: P1=GPIO32/33, P2=GPIO25/26, Pause=GPIO27.",
        config::OLED_I2C_ADDR,
        config::I2C_FREQ_KHZ
    );

    let mut game = Game::new();
    let frame_duration = Duration::from_micros(config::FRAME_TIME_MICROS);

    loop {
        let frame_start = Instant::now();

        let input = InputState {
            p1_up: p1_up.is_low(),
            p1_down: p1_down.is_low(),
            p2_up: p2_up.is_low(),
            p2_down: p2_down.is_low(),
            pause: pause.is_low(),
        };

        game.update(input);

        display.clear_buffer();
        let _ = pong_core::render(&game, &mut display);
        if let Err(err) = display.flush() {
            println!("OLED flush error: {:?}", err);
        }

        while frame_start.elapsed() < frame_duration {
            core::hint::spin_loop();
        }
    }
}
