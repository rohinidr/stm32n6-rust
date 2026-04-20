# STM32N6570-DK Rust Development

This repository contains the development environment setup and example projects for building embedded Rust applications on the [STM32N6570-DK](https://www.st.com/en/evaluation-tools/stm32n6570-dk.html) discovery kit.

---

## Table of Contents

- [Hardware Overview](#hardware-overview)
- [TrustZone Execution Model](#trustzone-execution-model)
- [Development Container](#development-container)
  - [What is Installed](#what-is-installed)
  - [VS Code Extensions](#vs-code-extensions)
  - [Host Tool Mounts](#host-tool-mounts)
  - [How to Open in Devcontainer](#how-to-open-in-devcontainer)
- [Toolchain Setup](#toolchain-setup)
  - [Rust Target](#rust-target)
  - [probe-rs](#probe-rs)
- [Project Structure](#project-structure)
- [Blinky Example](#blinky-example)
  - [Dependencies](#dependencies)
  - [Memory Map](#memory-map)
  - [Peripheral Register Addresses](#peripheral-register-addresses)
  - [Build and Flash](#build-and-flash)
  - [Fallback: STM32CubeProgrammer](#fallback-stm32cubeprogrammer)
- [Chip Reference](#chip-reference)

---

## Hardware Overview

| Property        | Detail                              |
|-----------------|-------------------------------------|
| Board           | STM32N6570-DK Discovery Kit         |
| MCU             | STM32N657X0H (Cortex-M55, ARMv8.1-M) |
| Core            | Arm Cortex-M55 with Helium (MVE)    |
| Internal SRAM   | ~4 MiB AXISRAM + AHBSRAM            |
| Code Storage    | External XSPI NOR flash (64 MiB, XIP) |
| Debug interface | ST-LINK v3 (on-board)               |

> The STM32N6 series has **no internal flash** for user code. For probe-rs SRAM execution (development), code is loaded directly into AXISRAM and executed from there.

---

## TrustZone Execution Model

The STM32N657 implements ARMv8-M TrustZone. This critically affects how probe-rs works:

- probe-rs connects via the **Non-Secure (NS) debug access port**
- It can only reliably write to **NS SRAM** (`0x34xxxxxx` alias of AXISRAM)
- Code loaded by probe-rs therefore runs in **Non-Secure mode**
- All peripheral and memory accesses must use **NS aliases**:

| Alias     | Address range     | Use                              |
|-----------|-------------------|----------------------------------|
| Secure    | `0x24xxxxxx`      | AXISRAM (inaccessible via NS DAP)|
| Non-Secure| `0x34xxxxxx`      | AXISRAM — probe-rs loads here    |
| Secure    | `0x56xxxxxx`      | Peripherals (fault from NS mode) |
| Non-Secure| `0x46xxxxxx`      | Peripherals — use these          |

> Using Secure addresses (`0x24xxxxxx`, `0x56xxxxxx`) from NS mode causes a **HardFault**. Always use the `0x34xxxxxx` / `0x46xxxxxx` aliases when running via probe-rs.

The Rust target must be **soft-float** (`thumbv8m.main-none-eabi`, not `eabihf`) because the hard-float startup in `cortex-m-rt` writes to the Secure CPACR register, which faults in NS mode.

---

## Development Container

The devcontainer is defined in [.devcontainer/devcontainer.json](.devcontainer/devcontainer.json). It provides a fully configured, reproducible development environment using VS Code Dev Containers or GitHub Codespaces.

### What is Installed

The `postCreateCommand` automatically installs the following when the container is first created:

| Tool                  | Purpose                                              |
|-----------------------|------------------------------------------------------|
| `gcc-arm-none-eabi`   | ARM cross-compiler and binutils (objcopy, size, etc) |
| `gdb-multiarch`       | GDB debugger with multi-architecture support         |
| `openocd`             | On-Chip Debugger for flashing and debugging          |
| `libusb-1.0-0`        | USB library required by probe-rs and OpenOCD         |
| Rust target `thumbv8m.main-none-eabi` | Soft-float Rust cross-compilation target for Cortex-M55 |
| `@anthropic-ai/claude-code` | Claude Code CLI (AI coding assistant)          |

DevContainer features included:

| Feature              | Purpose                       |
|----------------------|-------------------------------|
| `github-cli:1`       | `gh` CLI for GitHub workflows |
| `git:1`              | Latest Git                    |
| `node:1`             | Node.js (required by Claude Code) |

### VS Code Extensions

These extensions are automatically installed inside the container:

| Extension                  | Purpose                                  |
|----------------------------|------------------------------------------|
| `rust-lang.rust-analyzer`  | Rust language server (autocomplete, errors, etc.) |
| `serayuzgur.crates`        | Inline crate version hints in Cargo.toml |
| `marus25.cortex-debug`     | ARM Cortex-M debugging with GDB/OpenOCD  |
| `ms-vscode.cmake-tools`    | CMake support (useful for C reference code) |
| `xaver.clang-format`       | Auto-formatting for C/C++ files          |

`rust-analyzer` is configured to run `clippy` instead of `check` on save:

```json
"rust-analyzer.check.command": "clippy"
```

### Host Tool Mounts

The devcontainer bind-mounts two host paths that must exist on the developer machine:

| Host path | Container path | Purpose |
|-----------|----------------|---------|
| `/home/rohini/STMicroelectronics/STM32Cube/STM32CubeProgrammer` | `/home/vscode/STMicroelectronics/STM32Cube/STM32CubeProgrammer` | STM32CubeProgrammer CLI and external loaders |
| `/home/rohini/st/stm32cubeide_2.1.0/.../tools/bin` | `/home/vscode/stm32-signing/bin` | STM32 signing tool (from STM32CubeIDE) |

These are only needed for the [fallback flash path](#fallback-stm32cubeprogrammer). Normal development uses probe-rs exclusively.

### How to Open in Devcontainer

1. Install the [Dev Containers](https://marketplace.visualstudio.com/items?itemName=ms-vscode-remote.remote-containers) extension in VS Code.
2. Clone this repository.
3. Open the folder in VS Code.
4. When prompted, click **Reopen in Container** (or run `Dev Containers: Reopen in Container` from the command palette).
5. Wait for the container to build and `postCreateCommand` to complete (~2–5 minutes on first run).

---

## Toolchain Setup

### Rust Target

The correct Rust target for NS-mode SRAM execution on Cortex-M55 is the **soft-float** variant:

```
thumbv8m.main-none-eabi
```

> Do **not** use `thumbv8m.main-none-eabihf`. The hard-float startup writes to the Secure CPACR register, which causes a HardFault when running in Non-Secure mode via probe-rs.

This is added automatically by the devcontainer. To add it manually:

```bash
rustup target add thumbv8m.main-none-eabi
```

### probe-rs

[probe-rs](https://probe.rs) is used for flashing and debugging via the on-board ST-LINK v3. It is **not** installed automatically by the devcontainer and must be installed manually:

```bash
cargo install probe-rs-tools --locked
```

To verify the chip is recognised:

```bash
probe-rs chip info STM32N657
```

---

## Project Structure

```
.
├── .devcontainer/
│   └── devcontainer.json       # Dev container definition
├── .github/
│   └── dependabot.yml          # Automated dependency updates
├── blinky/                     # Bare-metal blinky — LD1 (green LED on PO1)
│   ├── .cargo/
│   │   └── config.toml         # Build target (thumbv8m.main-none-eabi) and probe-rs runner
│   ├── src/
│   │   └── main.rs             # Register-level LED blink, NS peripheral addresses
│   ├── build.rs                # Copies memory.x into linker search path
│   ├── Cargo.toml              # cortex-m, cortex-m-rt, panic-halt
│   ├── memory.x                # NS SRAM linker regions (0x341xxxxx)
│   └── openocd-flash.sh        # Fallback: sign + flash via STM32CubeProgrammer
└── README.md
```

---

## Blinky Example

Located in [blinky/](blinky/). Blinks LD1 (green LED, PO1) at ~1 Hz using direct register writes. No RTOS or HAL — bare-metal only.

### Dependencies

| Crate        | Version | Purpose                                      |
|--------------|---------|----------------------------------------------|
| `cortex-m`   | 0.7     | `asm::delay`, `asm::dsb`, core Cortex-M access |
| `cortex-m-rt`| 0.7     | Reset handler, vector table, `#[entry]`      |
| `panic-halt` | 0.2     | Halts CPU on panic                           |

### Memory Map

Defined in [blinky/memory.x](blinky/memory.x). Code runs from **NS SRAM** (probe-rs loads directly here):

| Region | Origin       | Length | Description                                   |
|--------|--------------|--------|-----------------------------------------------|
| FLASH  | `0x34180400` | 256 KiB | Code + rodata — NS alias of AXISRAM          |
| RAM    | `0x341C0400` | 512 KiB | Data + BSS + stack — immediately after FLASH |

Both regions fall within the NS AXISRAM alias (`0x34000000`–`0x343BFFFF`, 3.8 MiB).

[blinky/.cargo/config.toml](blinky/.cargo/config.toml):

```toml
[build]
target = "thumbv8m.main-none-eabi"

[target.thumbv8m.main-none-eabi]
rustflags = ["-C", "link-arg=-Tlink.x"]
runner = "probe-rs run --chip STM32N657"
```

### Peripheral Register Addresses

All addresses use the **Non-Secure aliases** (`0x46xxxxxx`) as required for NS-mode execution. Sources: RM0486, Errata ES0620.

| Register       | NS Address   | Usage                                    |
|----------------|--------------|------------------------------------------|
| `RCC_AHB4ENSR` | `0x4602_8A5C`| Write-to-set: enable GPIOO clock (bit 14)|
| `PWR_SVMCR1`   | `0x4602_4834`| Errata ES0620: VDDIO4SV (bit 4)          |
| `PWR_SVMCR2`   | `0x4602_4838`| Errata ES0620: VDDIO5SV (bit 4)          |
| `PWR_SVMCR3`   | `0x4602_483C`| Errata ES0620: VDDIO2SV/3SV/ASV/AVMEN   |
| `GPIOO_MODER`  | `0x4602_3800`| PO1 as output: bits [3:2] = `0b01`       |
| `GPIOO_BSRR`   | `0x4602_3818`| Set (bit 1) / Reset (bit 17) PO1         |

> **LD1** (green) is on **PO1** (Port O, Pin 1) per UM3232.

### Build and Flash

```bash
cd blinky

# Check for compile errors
cargo check

# Build release binary
cargo build --release

# Flash and run via probe-rs (ST-LINK must be connected via USB)
cargo run --release
```

To flash without attaching:

```bash
probe-rs download --chip STM32N657 \
  target/thumbv8m.main-none-eabi/release/blinky
```

### Fallback: STM32CubeProgrammer

If probe-rs is unavailable, [blinky/openocd-flash.sh](blinky/openocd-flash.sh) signs the binary as an FSBL image and flashes it via STM32CubeProgrammer. This requires the [host tool mounts](#host-tool-mounts) to be present.

```bash
cd blinky
cargo build --release
bash openocd-flash.sh target/thumbv8m.main-none-eabi/release/blinky
```

The script:
1. Reads the ELF entry point
2. Converts to flat binary (`arm-none-eabi-objcopy`)
3. Signs as FSBL (hv2.3, no-key dev mode, load address `0x34180400`)
4. Flashes signed image to XSPI at `0x70000000` and resets the board

---

## Chip Reference

| Document | Title                                   |
|----------|-----------------------------------------|
| RM0486   | STM32N657 Reference Manual              |
| UM3232   | STM32N6570-DK Discovery Kit User Manual |
| DS14511  | STM32N657x0 Datasheet                   |
| ES0620   | STM32N657x0 Errata Sheet                |

All documents are available on the [ST product page](https://www.st.com/en/microcontrollers-microprocessors/stm32n657x0.html).
