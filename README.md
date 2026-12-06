# ESP32 Ping Pong (Rust + 0.96" OLED)

A bare-metal (`no_std`) Ping Pong game written in Rust for the **Classic ESP32 (Xtensa)** driving a **0.96" 128×64 SSD1306 I2C OLED display** with **5 tactile push buttons** from a standard ESP32 starter kit.

Supports both **1-Player vs AI** and **2-Player Local** modes at a steady **30 FPS**.

---

## Project Structure

```text
.
├── pong-core/          # Pure no_std game engine, physics, AI, protocol & OLED renderer (host-testable)
├── firmware/           # Bare-metal ESP32 binary (esp-hal + ssd1306 + UART0) + Wokwi simulator config
├── web/                # Self-contained laptop Browser Display web app (Web Serial + smooth Canvas)
├── .vscode/            # Recommended extensions, rust-analyzer settings & build/flash/web tasks
└── .github/workflows/  # Automated CI for formatting, Clippy, and pong-core tests
```

Splitting the game logic into `pong-core` lets you iterate and run full unit & rendering tests on your PC with `cargo test` in milliseconds, without needing to flash hardware for every logic tweak.

---

## Hardware Wiring (ESP32 DevKit V1)

![Hardware Wiring Diagram](docs/wiring_Diagram.png)

### 0.96" SSD1306 I2C OLED Display (128×64)

| OLED Pin | ESP32 Pin | Notes                       |
| -------- | --------- | --------------------------- |
| `VCC`    | `3V3`     | 3.3V logic power rail       |
| `GND`    | `GND`     | Common ground               |
| `SDA`    | `GPIO21`  | Default ESP32 I2C data pin  |
| `SCL`    | `GPIO22`  | Default ESP32 I2C clock pin |

> The display runs at **400 kHz I2C** using address **`0x3C`** by default. If your OLED module uses `0x3D`, update `OLED_I2C_ADDR` in `firmware/src/config.rs`.

### 5× Tactile Push Buttons (Starter Kit)

Uses the ESP32's built-in internal pull-up resistors (`Pull::Up`), so **no external resistors are needed**. Wire one leg of each button to its GPIO pin and the opposite diagonal leg to `GND`.

| Control     | ESP32 Pin | In-Game / Menu Action                                          |
| ----------- | --------- | -------------------------------------------------------------- |
| **P1 Up**   | `GPIO32`  | Move Left paddle up / Menu cursor up                           |
| **P1 Down** | `GPIO33`  | Move Left paddle down / Menu cursor down                       |
| **P2 Up**   | `GPIO25`  | Move Right paddle up (2P) / Pause menu up / Start on Title     |
| **P2 Down** | `GPIO26`  | Move Right paddle down (2P) / Pause menu down / Start on Title |
| **Pause**   | `GPIO27`  | Pause match / Confirm Pause menu option / Start on Title       |

> **Why these pins?** `GPIO32`, `GPIO33`, `GPIO25`, `GPIO26`, and `GPIO27` sit right next to each other on the ESP32 DevKit V1, support internal pull-ups (unlike `GPIO34–39`), and avoid boot strapping pins (`GPIO0`, `GPIO2`, `GPIO5`, `GPIO12`, `GPIO15`).
>
> **2-Button Quick Start**: Pressing **P1 Up + P1 Down simultaneously** on the Title screen also starts the selected mode, so you can play **1P vs AI** even if you only wire two buttons first.

---

## Controls & Gameplay

- **Title Screen**:
  - Press **P1 Up** / **P1 Down** to select `1P vs AI`, `2P LOCAL`, or **`BROWSER`** (3rd option).
  - Press **Pause**, **P2 Up**, **P2 Down**, or **P1 Up + P1 Down together** to confirm.
  - Selecting **`BROWSER`** powers off the OLED display and streams the match over USB Serial to your laptop browser (turning the ESP32 into a hardware controller).
- **Browser Display Mode (`web/index.html`)**:
  ![Browser Displays](docs/Browser_landing.png)
  ![Browser Displays](docs/OnBrowserDisplay.jpg)
  - Serve the `web/` folder locally (`python -m http.server 8080 --directory web`, or run the VS Code task `web: Serve Browser Display (localhost:8080)`) and open `http://localhost:8080` in Chrome or Edge.
  - Click **Connect ESP32**, pick the ESP32 COM port, and select **`BROWSER`** on the ESP32 Title screen.
  - Renders smoothly at your monitor's native refresh rate (60–144+ Hz) using sub-pixel interpolation, with Table Tennis / Classic OLED themes and optional Web Audio sound effects.
  - Click **Revert to OLED Display** in the browser (or select `REVERT TO OLED` on the Title screen using the ESP32 buttons) at any time to switch back to the OLED.
  - _(Note: close `espflash` serial monitor before connecting in Chrome/Edge, since only one app can hold a COM port at a time.)_
- **In-Game (Table Tennis Rules)**:
  - First player to **11 points** wins (with at least a 2-point lead).
  - **Deuce (10–10)**: When tied at `10 - 10`, the game enters deuce (`DEUCE` shown on screen) and continues until one player leads by **2 points**, capped at **21 points** (first to 21 wins immediately even at `21 - 20`).
  - **Serves**: Each player serves **2 times in a row** regardless of who scores, switching to **1 serve each** during deuce. Dots under the active server's score show remaining serves, and a directional arrow beside the ball indicates serve direction.
  - Hitting the ball near the edges of a paddle deflects it at a steeper angle; rally speed ramps up gradually with each hit.
- **Pause Menu**:
  - Press **Pause (`GPIO27`)** during a match (serving or rally) to freeze the game and open the Pause menu.
  - Use **Up / Down** (P1 or P2) to highlight `RESUME` or `END GAME`, and press **Pause** to confirm (`END GAME` returns to the Title screen).
- **Game Over**:
  - Press any button (after a brief lockout) to return to the Title screen.

---

## Development Setup (Windows / PowerShell)

### Prerequisites

1. **Rust (`stable`)** and **Microsoft C++ Build Tools** (_Desktop development with C++_ workload).
2. **ESP32 Rust Toolchain & Flasher**:
   ```powershell
   cargo install espup --locked
   cargo install espflash --locked
   espup install --targets esp32
   ```
3. Close and reopen your terminal (or dot-source `. "$env:USERPROFILE\export-esp.ps1"`).
4. **USB-to-UART Driver**: Ensure your ESP32 DevKit appears as a `COM` port in Windows Device Manager (typically Silicon Labs **CP210x** or WCH **CH340**).

---

## Common Commands

### Run Host Unit & Rendering Tests (`pong-core`)

```powershell
cd pong-core
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

### Build ESP32 Firmware (`firmware`)

```powershell
cd firmware
cargo build --release
```

### Flash & Monitor on ESP32

Connect your ESP32 via USB and run:

```powershell
cd firmware
cargo run --release
```

`espflash` will prompt for the serial port (if multiple exist), flash the binary, and attach the serial monitor.

---

## VS Code Integration

Open this folder in VS Code to automatically pick up:

- **Recommended Extensions** (`.vscode/extensions.json`): `rust-analyzer`, `Even Better TOML`, `Dependi`, and `Wokwi Simulator`.
- **Workspace Tasks** (`.vscode/tasks.json`): Run `Terminal → Run Task...` (or `Ctrl+Shift+B`) to test `pong-core`, build the ESP32 firmware, or flash & monitor directly.
- **Wokwi Simulation** (`firmware/wokwi.toml` & `firmware/diagram.json`): Build the firmware first (`firmware: Build ESP32 (Release)`), then run **Wokwi: Start Simulator** from the VS Code Command Palette to test the OLED and all 5 buttons virtually.
