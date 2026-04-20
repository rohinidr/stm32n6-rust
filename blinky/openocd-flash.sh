#!/bin/bash
# Flash FSBL binary to STM32N6570-DK via STM32CubeProgrammer CLI.
# Uses hv2.3 -nk (no-key, development mode) with -align for SRAM execution.
# ROM copies payload from XSPI (0x70000400) to SRAM (0x34180400) and jumps.
set -e

ELF="$1"
BASE=/home/vscode/STMicroelectronics/STM32Cube/STM32CubeProgrammer/bin
CLI="${STM32_PROGRAMMER_CLI:-$BASE/STM32_Programmer_CLI}"
SIGN="${STM32_SIGNING_CLI:-/home/vscode/stm32-signing/bin/STM32_SigningTool_CLI}"
LOADER="$BASE/ExternalLoader/MX66UW1G45G_STM32N6570-DK.stldr"
PORT="${STM32_PORT:-SWD}"

for tool in "$CLI" "$SIGN"; do
    if [ ! -x "$tool" ]; then
        echo "Error: $tool not found or not executable."
        exit 1
    fi
done

# Get ELF entry point
EP=$(python3 -c "
import struct
data = open('$ELF','rb').read()
ep = struct.unpack_from('<I', data, 0x18)[0]
print(f'0x{ep:08x}')
")

BIN_TMP=$(mktemp /tmp/blinky_XXXXXX.bin)
SIGNED_TMP=$(mktemp /tmp/blinky_signed_XXXXXX.bin)
trap 'rm -f "$BIN_TMP" "$SIGNED_TMP"' EXIT

arm-none-eabi-objcopy -O binary "$ELF" "$BIN_TMP"
rm -f "$SIGNED_TMP"

echo "Signing FSBL (hv2.3 -nk, SRAM load=0x34180400, entry=$EP)..."
"$SIGN" -bin "$BIN_TMP" -nk -t fsbl \
        -hv 2.3 -iv 1 \
        -la 0x34180400 -ep "$EP" \
        -of 0x80000000 \
        -align \
        -o "$SIGNED_TMP" -s

echo "Flashing to STM32N6570-DK via $PORT..."
if [ "$PORT" = "USB1" ]; then
    "$CLI" -c port=USB1 -el "$LOADER" -d "$SIGNED_TMP" 0x70000000 -v -rst
else
    "$CLI" -c port=SWD mode=UR -el "$LOADER" -d "$SIGNED_TMP" 0x70000000 -v -rst
fi
