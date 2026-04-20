/* STM32N657x0 — probe-rs direct SRAM execution
 *
 * AXISRAM: 0x24000000..0x243BFFFF (3.8 MiB, Secure alias)
 *
 * FLASH (code/rodata): 0x24180400, 256K → ends at 0x241C03FF
 * RAM   (data/stack) : 0x241C0400, 512K → ends at 0x24240403
 *
 * Regions must not overlap. Previous layout had RAM start at 0x241C0000
 * which was 1KB before FLASH ended, corrupting stack/data placement.
 */
MEMORY
{
    FLASH : ORIGIN = 0x34180400, LENGTH = 256K
    RAM   : ORIGIN = 0x341C0400, LENGTH = 512K
}
