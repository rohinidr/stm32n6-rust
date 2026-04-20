/* STM32N657x0 Memory Map — XIP boot model
 *
 * FLASH: hv1 ECDSA-signed header at 0x70000000 (256 bytes).
 *        Payload (this binary) at 0x70000100. Signed with -la 0x70000100.
 *        ROM bootloader jumps directly to XIP entry point in flash.
 *
 * RAM:   AXISRAM at 0x24000000 (accessible without extra clock setup).
 */
MEMORY
{
    FLASH : ORIGIN = 0x34180400, LENGTH = 256K
    RAM   : ORIGIN = 0x341C0000, LENGTH = 256K
}
