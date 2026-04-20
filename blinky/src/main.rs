#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;

// Non-Secure aliases (0x46xxxxxx) — code runs in NS mode via probe-rs
// RCC (NS base 0x46028000)
const RCC_AHB4ENSR: *mut u32 = 0x4602_8A5C as *mut u32;

// PWR (NS base 0x46024800) — Errata ES0620 compensation cell setup
const PWR_SVMCR1: *mut u32 = 0x4602_4834 as *mut u32; // VDDIO4SV = bit 4
const PWR_SVMCR2: *mut u32 = 0x4602_4838 as *mut u32; // VDDIO5SV = bit 4
const PWR_SVMCR3: *mut u32 = 0x4602_483C as *mut u32; // VDDIO2SV=bit8, VDDIO3SV=bit9, ASV=bit12, AVMEN=bit4

// GPIOO (NS base 0x46023800) — LD1 on PO1
const GPIOO_MODER: *mut u32 = 0x4602_3800 as *mut u32;
const GPIOO_BSRR:  *mut u32 = 0x4602_3818 as *mut u32;

#[entry]
fn main() -> ! {
    unsafe {
        // Errata ES0620: enable supply voltage supervision before peripheral access
        PWR_SVMCR1.write_volatile(PWR_SVMCR1.read_volatile() | (1 << 4));
        PWR_SVMCR2.write_volatile(PWR_SVMCR2.read_volatile() | (1 << 4));
        PWR_SVMCR3.write_volatile(
            PWR_SVMCR3.read_volatile() | (1 << 8) | (1 << 9), // VDDIO2SV | VDDIO3SV
        );
        PWR_SVMCR3.write_volatile(PWR_SVMCR3.read_volatile() | (1 << 12)); // ASV
        PWR_SVMCR3.write_volatile(PWR_SVMCR3.read_volatile() | (1 << 4));  // AVMEN
        cortex_m::asm::dsb();

        // Enable GPIOO clock (bit 14, write-to-set)
        RCC_AHB4ENSR.write_volatile(1 << 14);
        cortex_m::asm::dsb();

        // PO1 as push-pull output: MODER bits [3:2] = 0b01
        let moder = GPIOO_MODER.read_volatile();
        GPIOO_MODER.write_volatile((moder & !(0b11 << 2)) | (0b01 << 2));

        loop {
            GPIOO_BSRR.write_volatile(1 << 1);        // PO1 high → LED on
            cortex_m::asm::delay(8_000_000);
            GPIOO_BSRR.write_volatile(1 << (1 + 16)); // PO1 low  → LED off
            cortex_m::asm::delay(8_000_000);
        }
    }
}
