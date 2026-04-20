/* STM32N657x0 Memory Map
 *
 * NVM  : External XSPI NOR flash (XIP), mapped at 0x70000000
 * RAM  : AXISRAM (3.8 MiB), the largest contiguous internal SRAM bank
 *
 * Verify these addresses against the STM32N657 reference manual
 * (RM0486) before flashing to hardware.
 */
MEMORY
{
    FLASH : ORIGIN = 0x70000400, LENGTH = 64M
    RAM   : ORIGIN = 0x24000000, LENGTH = 3840K
}
