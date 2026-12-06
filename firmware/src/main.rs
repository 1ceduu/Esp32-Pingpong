#![no_std]
#![no_main]

mod config;

use esp_backtrace as _;
use esp_hal::{
    clock::CpuClock,
    gpio::{Input, InputConfig, Pull},
    i2c::master::{Config as I2cConfig, I2c},
    time::{Duration, Instant, Rate},
    uart::{Config as UartConfig, Uart},
};
use esp_println::println;
use pong_core::{DisplayTarget, Game, HostCommand, InputState, MAX_FRAME_LEN};
use ssd1306::{prelude::*, I2CDisplayInterface, Ssd1306};

esp_bootloader_esp_idf::esp_app_desc!();

#[esp_hal::main]
fn main() -> ! {
    let hal_config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(hal_config);

    // Bidirectional USB serial over UART0 (TX = GPIO1, RX = GPIO3) for Browser Display mode
    let mut uart = Uart::new(
        peripherals.UART0,
        UartConfig::default().with_baudrate(config::UART_BAUD_RATE),
    )
    .expect("failed to initialize UART0")
    .with_tx(peripherals.GPIO1)
    .with_rx(peripherals.GPIO3);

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
    let mut oled_candidate = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode();

    let mut display = match oled_candidate.init() {
        Ok(()) => {
            oled_candidate.clear_buffer();
            let _ = oled_candidate.flush();
            println!(
                "OLED ready (0x{:02X} @ {} kHz). Buttons: P1=GPIO32/33, P2=GPIO25/26, Pause=GPIO27.",
                config::OLED_I2C_ADDR,
                config::I2C_FREQ_KHZ
            );
            Some(oled_candidate)
        }
        Err(_) => {
            println!("No OLED detected; starting directly in Browser Controller mode.");
            None
        }
    };

    // 5x tactile push buttons (internal pull-up, wired between GPIO and GND)
    let btn_cfg = InputConfig::default().with_pull(Pull::Up);
    let p1_up = Input::new(peripherals.GPIO32, btn_cfg);
    let p1_down = Input::new(peripherals.GPIO33, btn_cfg);
    let p2_up = Input::new(peripherals.GPIO25, btn_cfg);
    let p2_down = Input::new(peripherals.GPIO26, btn_cfg);
    let pause = Input::new(peripherals.GPIO27, btn_cfg);

    let mut game = Game::new();
    if display.is_none() {
        game.set_display_target(DisplayTarget::Browser);
    }
    let mut prev_target = game.display_target();

    let frame_duration = Duration::from_micros(config::FRAME_TIME_MICROS);
    let mut rx_buf = [0u8; 32];
    let mut tx_buf = [0u8; MAX_FRAME_LEN];

    loop {
        let frame_start = Instant::now();

        // Poll incoming host commands from the browser (non-blocking)
        while uart.read_ready() {
            match uart.read_buffered(&mut rx_buf) {
                Ok(n) if n > 0 => {
                    for &byte in &rx_buf[..n] {
                        if let Some(cmd) = pong_core::parse_host_command(byte) {
                            match cmd {
                                HostCommand::SwitchToOled => {
                                    if display.is_some() {
                                        game.set_display_target(DisplayTarget::Oled);
                                    }
                                }
                                HostCommand::SwitchToBrowser => {
                                    game.set_display_target(DisplayTarget::Browser);
                                }
                            }
                        }
                    }
                }
                _ => break,
            }
        }

        let input = InputState {
            p1_up: p1_up.is_low(),
            p1_down: p1_down.is_low(),
            p2_up: p2_up.is_low(),
            p2_down: p2_down.is_low(),
            pause: pause.is_low(),
        };

        game.update(input);

        // If no OLED is attached, remain in Browser mode even if the 3rd title option is pressed.
        if display.is_none() && game.display_target() == DisplayTarget::Oled {
            game.set_display_target(DisplayTarget::Browser);
        }

        let target = game.display_target();
        let target_changed = target != prev_target;
        if target_changed {
            if let Some(oled) = display.as_mut() {
                match target {
                    DisplayTarget::Browser => {
                        // Cut the OLED display completely when Browser Display is active
                        oled.clear_buffer();
                        let _ = oled.flush();
                        let _ = oled.set_display_on(false);
                    }
                    DisplayTarget::Oled => {
                        let _ = oled.set_display_on(true);
                    }
                }
            }
            prev_target = target;
        }

        match target {
            DisplayTarget::Oled => {
                if let Some(oled) = display.as_mut() {
                    oled.clear_buffer();
                    let _ = pong_core::render(&game, oled);
                    let _ = oled.flush();
                }
                if target_changed
                    || game.frame_count() % config::OLED_HEARTBEAT_INTERVAL_FRAMES == 0
                {
                    let len = pong_core::encode_frame(&game, &mut tx_buf);
                    let _ = uart.write(&tx_buf[..len]);
                }
            }
            DisplayTarget::Browser => {
                // Stream full sub-pixel state every tick with zero I2C latency
                let len = pong_core::encode_frame(&game, &mut tx_buf);
                let _ = uart.write(&tx_buf[..len]);
            }
        }

        while frame_start.elapsed() < frame_duration {
            core::hint::spin_loop();
        }
    }
}
