embassy_hal_internal::peripherals_definition!(
    PA0,
    PA1,
    PA2,
    PA3,
    PA4,
    PA5,
    PA6,
    PA7,
    PA8,
    PA9,
    PA10,
    PA11,
    PA12,
    PA13,
    PA14,
    PA15,
    PB0,
    PB1,
    PB2,
    PB3,
    PB4,
    PB5,
    PB6,
    PB7,
    PB8,
    PB9,
    PB10,
    PB11,
    PB12,
    PB13,
    PB14,
    PB15,
    PC0,
    PC1,
    PC2,
    PC3,
    PC4,
    PC5,
    PC6,
    PC7,
    PC8,
    PC9,
    PC10,
    PC11,
    PC12,
    PC13,
    PC14,
    PC15,
    PD0,
    PD1,
    PD2,
    PD3,
    PD4,
    PD5,
    PD6,
    PD7,
    PD8,
    PD9,
    PD10,
    PD11,
    PD12,
    PD13,
    PD14,
    PD15,
    PE0,
    PE1,
    PE2,
    PE3,
    PE4,
    PE5,
    PE6,
    PE7,
    PE8,
    PE9,
    PE10,
    PE11,
    PE12,
    PE13,
    PE14,
    PE15,
    PF0,
    PF1,
    PF2,
    PF3,
    PF4,
    PF5,
    PF6,
    PF7,
    PF8,
    PF9,
    PF10,
    PF11,
    PF12,
    PF13,
    PF14,
    PF15,
    PG0,
    PG1,
    PG2,
    PG3,
    PG4,
    PG5,
    PG6,
    PG7,
    PG8,
    PG9,
    PG10,
    PG11,
    PG12,
    PG13,
    PG14,
    PG15,
    PH0,
    PH1,
    PH2,
    PH3,
    PH4,
    PH5,
    PH6,
    PH7,
    PH8,
    PH9,
    PN0,
    PN1,
    PN2,
    PN3,
    PN4,
    PN5,
    PN6,
    PN7,
    PN8,
    PN9,
    PN10,
    PN11,
    PN12,
    PO0,
    PO1,
    PO2,
    PO3,
    PO4,
    PO5,
    PP0,
    PP1,
    PP2,
    PP3,
    PP4,
    PP5,
    PP6,
    PP7,
    PP8,
    PP9,
    PP10,
    PP11,
    PP12,
    PP13,
    PP14,
    PP15,
    PQ0,
    PQ1,
    PQ2,
    PQ3,
    PQ4,
    PQ5,
    PQ6,
    PQ7,
    CRC,
    CRYP,
    DBGMCU,
    DCMI,
    DMA2D,
    DTS,
    FDCANRAM1,
    FDCANRAM2,
    FDCANRAM3,
    GPDMA1,
    HASH,
    HPDMA1,
    I2C1,
    I2C2,
    I2C3,
    I2C4,
    IWDG,
    JPEG,
    MDIOS,
    PSSI,
    PWR,
    MCO1,
    MCO2,
    RCC,
    SPI1,
    SPI2,
    SPI3,
    SPI4,
    SPI5,
    SPI6,
    SYSCFG,
    TIM9,
    UCPD1,
    UID,
    USB1_OTG_HS,
    USB2_OTG_HS,
    WWDG,
    EXTI0,
    EXTI1,
    EXTI2,
    EXTI3,
    EXTI4,
    EXTI5,
    EXTI6,
    EXTI7,
    EXTI8,
    EXTI9,
    EXTI10,
    EXTI11,
    EXTI12,
    EXTI13,
    EXTI14,
    EXTI15,
    GPDMA1_CH0,
    GPDMA1_CH1,
    GPDMA1_CH2,
    GPDMA1_CH3,
    GPDMA1_CH4,
    GPDMA1_CH5,
    GPDMA1_CH6,
    GPDMA1_CH7,
    GPDMA1_CH8,
    GPDMA1_CH9,
    GPDMA1_CH10,
    GPDMA1_CH11,
    GPDMA1_CH12,
    GPDMA1_CH13,
    GPDMA1_CH14,
    GPDMA1_CH15,
    HPDMA1_CH0,
    HPDMA1_CH1,
    HPDMA1_CH2,
    HPDMA1_CH3,
    HPDMA1_CH4,
    HPDMA1_CH5,
    HPDMA1_CH6,
    HPDMA1_CH7,
    HPDMA1_CH8,
    HPDMA1_CH9,
    HPDMA1_CH10,
    HPDMA1_CH11,
    HPDMA1_CH12,
    HPDMA1_CH13,
    HPDMA1_CH14,
    HPDMA1_CH15
);
embassy_hal_internal::peripherals_struct!(
    PA0,
    PA1,
    PA2,
    PA3,
    PA4,
    PA5,
    PA6,
    PA7,
    PA8,
    PA9,
    PA10,
    PA11,
    PA12,
    PA13,
    PA14,
    PA15,
    PB0,
    PB1,
    PB2,
    PB3,
    PB4,
    PB5,
    PB6,
    PB7,
    PB8,
    PB9,
    PB10,
    PB11,
    PB12,
    PB13,
    PB14,
    PB15,
    PC0,
    PC1,
    PC2,
    PC3,
    PC4,
    PC5,
    PC6,
    PC7,
    PC8,
    PC9,
    PC10,
    PC11,
    PC12,
    PC13,
    PC14,
    PC15,
    PD0,
    PD1,
    PD2,
    PD3,
    PD4,
    PD5,
    PD6,
    PD7,
    PD8,
    PD9,
    PD10,
    PD11,
    PD12,
    PD13,
    PD14,
    PD15,
    PE0,
    PE1,
    PE2,
    PE3,
    PE4,
    PE5,
    PE6,
    PE7,
    PE8,
    PE9,
    PE10,
    PE11,
    PE12,
    PE13,
    PE14,
    PE15,
    PF0,
    PF1,
    PF2,
    PF3,
    PF4,
    PF5,
    PF6,
    PF7,
    PF8,
    PF9,
    PF10,
    PF11,
    PF12,
    PF13,
    PF14,
    PF15,
    PG0,
    PG1,
    PG2,
    PG3,
    PG4,
    PG5,
    PG6,
    PG7,
    PG8,
    PG9,
    PG10,
    PG11,
    PG12,
    PG13,
    PG14,
    PG15,
    PH0,
    PH1,
    PH2,
    PH3,
    PH4,
    PH5,
    PH6,
    PH7,
    PH8,
    PH9,
    PN0,
    PN1,
    PN2,
    PN3,
    PN4,
    PN5,
    PN6,
    PN7,
    PN8,
    PN9,
    PN10,
    PN11,
    PN12,
    PO0,
    PO1,
    PO2,
    PO3,
    PO4,
    PO5,
    PP0,
    PP1,
    PP2,
    PP3,
    PP4,
    PP5,
    PP6,
    PP7,
    PP8,
    PP9,
    PP10,
    PP11,
    PP12,
    PP13,
    PP14,
    PP15,
    PQ0,
    PQ1,
    PQ2,
    PQ3,
    PQ4,
    PQ5,
    PQ6,
    PQ7,
    CRC,
    CRYP,
    DBGMCU,
    DCMI,
    DMA2D,
    DTS,
    FDCANRAM1,
    FDCANRAM2,
    FDCANRAM3,
    GPDMA1,
    HASH,
    HPDMA1,
    I2C1,
    I2C2,
    I2C3,
    I2C4,
    IWDG,
    JPEG,
    MDIOS,
    PSSI,
    PWR,
    MCO1,
    MCO2,
    RCC,
    SPI1,
    SPI2,
    SPI3,
    SPI4,
    SPI5,
    SPI6,
    SYSCFG,
    UCPD1,
    UID,
    USB1_OTG_HS,
    USB2_OTG_HS,
    WWDG,
    EXTI0,
    EXTI1,
    EXTI2,
    EXTI3,
    EXTI4,
    EXTI5,
    EXTI6,
    EXTI7,
    EXTI8,
    EXTI9,
    EXTI10,
    EXTI11,
    EXTI12,
    EXTI13,
    EXTI14,
    EXTI15,
    GPDMA1_CH0,
    GPDMA1_CH1,
    GPDMA1_CH2,
    GPDMA1_CH3,
    GPDMA1_CH4,
    GPDMA1_CH5,
    GPDMA1_CH6,
    GPDMA1_CH7,
    GPDMA1_CH8,
    GPDMA1_CH9,
    GPDMA1_CH10,
    GPDMA1_CH11,
    GPDMA1_CH12,
    GPDMA1_CH13,
    GPDMA1_CH14,
    GPDMA1_CH15,
    HPDMA1_CH0,
    HPDMA1_CH1,
    HPDMA1_CH2,
    HPDMA1_CH3,
    HPDMA1_CH4,
    HPDMA1_CH5,
    HPDMA1_CH6,
    HPDMA1_CH7,
    HPDMA1_CH8,
    HPDMA1_CH9,
    HPDMA1_CH10,
    HPDMA1_CH11,
    HPDMA1_CH12,
    HPDMA1_CH13,
    HPDMA1_CH14,
    HPDMA1_CH15
);
embassy_hal_internal::interrupt_mod!(
    PVD_PVM,
    DTS,
    RCC,
    LOCKUP,
    CACHE_ECC,
    TCM_ECC,
    BKP_ECC,
    FPU,
    RTC_S,
    TAMP,
    RIFSC_TAMPER,
    IAC,
    RCC_S,
    RTC,
    IWDG,
    WWDG,
    EXTI0,
    EXTI1,
    EXTI2,
    EXTI3,
    EXTI4,
    EXTI5,
    EXTI6,
    EXTI7,
    EXTI8,
    EXTI9,
    EXTI10,
    EXTI11,
    EXTI12,
    EXTI13,
    EXTI14,
    EXTI15,
    SAES,
    CRYP,
    PKA,
    HASH,
    RNG,
    MCE1,
    MCE2,
    MCE3,
    MCE4,
    ADC1_2,
    CSI,
    DCMIPP,
    PAHB_ERR,
    NPU0,
    NPU1,
    NPU2,
    NPU3,
    CACHEAXI,
    LTDC_LO,
    LTDC_LO_ERR,
    DMA2D,
    JPEG,
    VENC,
    GFXMMU,
    GFXTIM,
    GPU2D,
    GPU2D_ER,
    ICACHE,
    HPDMA1_CHANNEL0,
    HPDMA1_CHANNEL1,
    HPDMA1_CHANNEL2,
    HPDMA1_CHANNEL3,
    HPDMA1_CHANNEL4,
    HPDMA1_CHANNEL5,
    HPDMA1_CHANNEL6,
    HPDMA1_CHANNEL7,
    HPDMA1_CHANNEL8,
    HPDMA1_CHANNEL9,
    HPDMA1_CHANNEL10,
    HPDMA1_CHANNEL11,
    HPDMA1_CHANNEL12,
    HPDMA1_CHANNEL13,
    HPDMA1_CHANNEL14,
    HPDMA1_CHANNEL15,
    GPDMA1_CHANNEL0,
    GPDMA1_CHANNEL1,
    GPDMA1_CHANNEL2,
    GPDMA1_CHANNEL3,
    GPDMA1_CHANNEL4,
    GPDMA1_CHANNEL5,
    GPDMA1_CHANNEL6,
    GPDMA1_CHANNEL7,
    GPDMA1_CHANNEL8,
    GPDMA1_CHANNEL9,
    GPDMA1_CHANNEL10,
    GPDMA1_CHANNEL11,
    GPDMA1_CHANNEL12,
    GPDMA1_CHANNEL13,
    GPDMA1_CHANNEL14,
    GPDMA1_CHANNEL15,
    I2C1_EV,
    I2C1_ER,
    I2C2_EV,
    I2C2_ER,
    I2C3_EV,
    I2C3_ER,
    I2C4_EV,
    I2C4_ER,
    I3C1_EV,
    I3C1_ER,
    I3C2_EV,
    I3C2_ER,
    TIM1_BRK,
    TIM1_UP,
    TIM1_TRG_COM,
    TIM1_CC,
    TIM2,
    TIM3,
    TIM4,
    TIM5,
    TIM6,
    TIM7,
    TIM8_BRK,
    TIM8_UP,
    TIM8_TRG_COM,
    TIM8_CC,
    TIM9,
    TIM10,
    TIM11,
    TIM12,
    TIM13,
    TIM14,
    TIM15,
    TIM16,
    TIM17,
    TIM18,
    LPTIM1,
    LPTIM2,
    LPTIM3,
    LPTIM4,
    LPTIM5,
    ADF1_FLT0,
    MDF1_FLT0,
    MDF1_FLT1,
    MDF1_FLT2,
    MDF1_FLT3,
    MDF1_FLT4,
    MDF1_FLT5,
    SAI1_A,
    SAI1_B,
    SAI2_A,
    SAI2_B,
    SPDIFRX1,
    SPI1,
    SPI2,
    SPI3,
    SPI4,
    SPI5,
    SPI6,
    USART1,
    USART2,
    USART3,
    UART4,
    UART5,
    USART6,
    UART7,
    UART8,
    UART9,
    USART10,
    LPUART1,
    XSPI1,
    XSPI2,
    XSPI3,
    FMC,
    SDMMC1,
    SDMMC2,
    UCPD1,
    USB1_OTG_HS,
    USB2_OTG_HS,
    ETH1,
    FDCAN1_IT0,
    FDCAN1_IT1,
    FDCAN2_IT0,
    FDCAN2_IT1,
    FDCAN3_IT0,
    FDCAN3_IT1,
    FDCAN_CU,
    MDIOS,
    DCMI_PSSI,
    WAKEUP_PIN,
    CTI_INT0,
    CTI_INT1,
    LTDC_UP,
    LTDC_UP_ERR,
);
#[cfg(feature = "rt")]
#[interrupt]
fn TIM9() {
    crate::time_driver::get_driver().on_interrupt();
}
impl crate::rcc::SealedRccPeripheral for peripherals::CRC {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk4 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "CRC" , "hclk4")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk4 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "CRC" , "hclk4")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((135u8, 19u8)),
            (151u8, 19u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::CRC {}
impl crate::rcc::SealedRccPeripheral for peripherals::CRYP {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk3 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "CRYP" , "hclk3")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk3 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "CRYP" , "hclk3")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((134u8, 2u8)),
            (150u8, 2u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::CRYP {}
impl crate::rcc::SealedRccPeripheral for peripherals::DCMI {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr1().read().dcmisel() {
            crate::pac::rcc::vals::Dcmisel::PCLK5 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pclk5 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DCMI" , "pclk5")
            },
            crate::pac::rcc::vals::Dcmisel::PER => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . per . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DCMI" , "per")
            },
            crate::pac::rcc::vals::Dcmisel::IC17 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . ic17 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DCMI" , "ic17")
            },
            crate::pac::rcc::vals::Dcmisel::HSI_DIV => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hsi_div . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DCMI" , "hsi_div")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "DCMI"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk5 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DCMI" , "pclk5")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((143u8, 2u8)),
            (159u8, 2u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::DCMI {}
impl crate::rcc::SealedRccPeripheral for peripherals::DMA2D {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk5 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DMA2D" , "hclk5")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk5 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DMA2D" , "hclk5")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((136u8, 1u8)),
            (152u8, 1u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::DMA2D {}
impl crate::rcc::SealedRccPeripheral for peripherals::DTS {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk4 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DTS" , "pclk4")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk4 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "DTS" , "pclk4")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((142u8, 2u8)),
            (158u8, 2u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::DTS {}
impl crate::rcc::SealedRccPeripheral for peripherals::GPDMA1 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "GPDMA1" , "hclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "GPDMA1" , "hclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((132u8, 4u8)),
            (148u8, 4u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::GPDMA1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::HASH {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk3 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "HASH" , "hclk3")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk3 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "HASH" , "hclk3")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((134u8, 1u8)),
            (150u8, 1u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::HASH {}
impl crate::rcc::SealedRccPeripheral for peripherals::HPDMA1 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk5 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "HPDMA1" , "hclk5")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk5 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "HPDMA1" , "hclk5")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((136u8, 0u8)),
            (152u8, 0u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::HPDMA1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::I2C1 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr4().read().i2c1sel() {
            crate::pac::rcc::vals::I2c1sel::PCLK1 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C1" , "pclk1")
            },
            crate::pac::rcc::vals::I2c1sel::PER => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . per . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C1" , "per")
            },
            crate::pac::rcc::vals::I2c1sel::IC10 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . ic10 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C1" , "ic10")
            },
            crate::pac::rcc::vals::I2c1sel::IC15 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . ic15 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C1" , "ic15")
            },
            crate::pac::rcc::vals::I2c1sel::MSI => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . msi . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C1" , "msi")
            },
            crate::pac::rcc::vals::I2c1sel::HSI_DIV => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hsi_div . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C1" , "hsi_div")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "I2C1"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C1" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((137u8, 21u8)),
            (153u8, 21u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::I2C1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::I2C2 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr4().read().i2c2sel() {
            crate::pac::rcc::vals::I2c2sel::PCLK1 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C2" , "pclk1")
            },
            crate::pac::rcc::vals::I2c2sel::PER => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . per . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C2" , "per")
            },
            crate::pac::rcc::vals::I2c2sel::IC10 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . ic10 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C2" , "ic10")
            },
            crate::pac::rcc::vals::I2c2sel::IC15 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . ic15 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C2" , "ic15")
            },
            crate::pac::rcc::vals::I2c2sel::MSI => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . msi . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C2" , "msi")
            },
            crate::pac::rcc::vals::I2c2sel::HSI_DIV => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hsi_div . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C2" , "hsi_div")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "I2C2"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C2" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((137u8, 22u8)),
            (153u8, 22u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::I2C2 {}
impl crate::rcc::SealedRccPeripheral for peripherals::I2C3 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr4().read().i2c3sel() {
            crate::pac::rcc::vals::I2c3sel::PCLK1 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C3" , "pclk1")
            },
            crate::pac::rcc::vals::I2c3sel::PER => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . per . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C3" , "per")
            },
            crate::pac::rcc::vals::I2c3sel::IC10 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . ic10 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C3" , "ic10")
            },
            crate::pac::rcc::vals::I2c3sel::IC15 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . ic15 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C3" , "ic15")
            },
            crate::pac::rcc::vals::I2c3sel::MSI => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . msi . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C3" , "msi")
            },
            crate::pac::rcc::vals::I2c3sel::HSI_DIV => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hsi_div . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C3" , "hsi_div")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "I2C3"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C3" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((137u8, 23u8)),
            (153u8, 23u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::I2C3 {}
impl crate::rcc::SealedRccPeripheral for peripherals::I2C4 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr4().read().i2c4sel() {
            crate::pac::rcc::vals::I2c4sel::PCLK1 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C4" , "pclk1")
            },
            crate::pac::rcc::vals::I2c4sel::PER => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . per . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C4" , "per")
            },
            crate::pac::rcc::vals::I2c4sel::IC10 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . ic10 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C4" , "ic10")
            },
            crate::pac::rcc::vals::I2c4sel::IC15 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . ic15 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C4" , "ic15")
            },
            crate::pac::rcc::vals::I2c4sel::MSI => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . msi . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C4" , "msi")
            },
            crate::pac::rcc::vals::I2c4sel::HSI_DIV => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hsi_div . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C4" , "hsi_div")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "I2C4"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk4 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "I2C4" , "pclk4")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((141u8, 7u8)),
            (157u8, 7u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::I2C4 {}
impl crate::rcc::SealedRccPeripheral for peripherals::JPEG {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk5 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "JPEG" , "hclk5")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk5 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "JPEG" , "hclk5")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((136u8, 3u8)),
            (152u8, 3u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::JPEG {}
impl crate::rcc::SealedRccPeripheral for peripherals::MDIOS {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "MDIOS" , "pclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "MDIOS" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((138u8, 5u8)),
            (154u8, 5u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::MDIOS {}
impl crate::rcc::SealedRccPeripheral for peripherals::PSSI {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr7().read().pssisel() {
            crate::pac::rcc::vals::Pssisel::HCLK5 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hclk5 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "PSSI" , "hclk5")
            },
            crate::pac::rcc::vals::Pssisel::PER => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . per . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "PSSI" , "per")
            },
            crate::pac::rcc::vals::Pssisel::IC20 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . ic20 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "PSSI" , "ic20")
            },
            crate::pac::rcc::vals::Pssisel::HSI_DIV => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hsi_div . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "PSSI" , "hsi_div")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "PSSI"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk5 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "PSSI" , "hclk5")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((136u8, 6u8)),
            (152u8, 6u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::PSSI {}
impl crate::rcc::SealedRccPeripheral for peripherals::PWR {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk4 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "PWR" , "hclk4")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . hclk4 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "PWR" , "hclk4")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((135u8, 18u8)),
            (151u8, 18u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::PWR {}
impl crate::rcc::SealedRccPeripheral for peripherals::SPI1 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr9().read().spi1sel() {
            crate::pac::rcc::vals::Spisel1::PCLK2 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI1" , "pclk2")
            },
            crate::pac::rcc::vals::Spisel1::PER => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . per . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI1" , "per")
            },
            crate::pac::rcc::vals::Spisel1::IC8 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . ic8 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI1" , "ic8")
            },
            crate::pac::rcc::vals::Spisel1::IC9 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . ic9 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI1" , "ic9")
            },
            crate::pac::rcc::vals::Spisel1::MSI => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . msi . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI1" , "msi")
            },
            crate::pac::rcc::vals::Spisel1::HSI_DIV => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hsi_div . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI1" , "hsi_div")
            },
            crate::pac::rcc::vals::Spisel1::I2S_CKIN => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . i2s_ckin . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI1" , "i2s_ckin")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "SPI1"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI1" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((139u8, 12u8)),
            (155u8, 12u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::SPI1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::SPI2 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr9().read().spi2sel() {
            crate::pac::rcc::vals::Spisel23::PCLK1 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI2" , "pclk1")
            },
            crate::pac::rcc::vals::Spisel23::PER => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . per . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI2" , "per")
            },
            crate::pac::rcc::vals::Spisel23::IC8 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . ic8 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI2" , "ic8")
            },
            crate::pac::rcc::vals::Spisel23::IC9 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . ic9 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI2" , "ic9")
            },
            crate::pac::rcc::vals::Spisel23::MSI => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . msi . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI2" , "msi")
            },
            crate::pac::rcc::vals::Spisel23::HSI_DIV => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hsi_div . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI2" , "hsi_div")
            },
            crate::pac::rcc::vals::Spisel23::I2S_CKIN => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . i2s_ckin . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI2" , "i2s_ckin")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "SPI2"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI2" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((137u8, 14u8)),
            (153u8, 14u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::SPI2 {}
impl crate::rcc::SealedRccPeripheral for peripherals::SPI3 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr9().read().spi3sel() {
            crate::pac::rcc::vals::Spisel23::PCLK1 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI3" , "pclk1")
            },
            crate::pac::rcc::vals::Spisel23::PER => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . per . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI3" , "per")
            },
            crate::pac::rcc::vals::Spisel23::IC8 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . ic8 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI3" , "ic8")
            },
            crate::pac::rcc::vals::Spisel23::IC9 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . ic9 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI3" , "ic9")
            },
            crate::pac::rcc::vals::Spisel23::MSI => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . msi . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI3" , "msi")
            },
            crate::pac::rcc::vals::Spisel23::HSI_DIV => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hsi_div . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI3" , "hsi_div")
            },
            crate::pac::rcc::vals::Spisel23::I2S_CKIN => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . i2s_ckin . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI3" , "i2s_ckin")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "SPI3"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI3" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((137u8, 15u8)),
            (153u8, 15u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::SPI3 {}
impl crate::rcc::SealedRccPeripheral for peripherals::SPI4 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr9().read().spi4sel() {
            crate::pac::rcc::vals::Spisel45::PCLK2 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI4" , "pclk2")
            },
            crate::pac::rcc::vals::Spisel45::PER => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . per . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI4" , "per")
            },
            crate::pac::rcc::vals::Spisel45::IC9 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . ic9 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI4" , "ic9")
            },
            crate::pac::rcc::vals::Spisel45::IC14 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . ic14 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI4" , "ic14")
            },
            crate::pac::rcc::vals::Spisel45::MSI => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . msi . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI4" , "msi")
            },
            crate::pac::rcc::vals::Spisel45::HSI_DIV => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hsi_div . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI4" , "hsi_div")
            },
            crate::pac::rcc::vals::Spisel45::I2S_CKIN => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . i2s_ckin . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI4" , "i2s_ckin")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "SPI4"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI4" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((139u8, 13u8)),
            (155u8, 13u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::SPI4 {}
impl crate::rcc::SealedRccPeripheral for peripherals::SPI5 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr9().read().spi5sel() {
            crate::pac::rcc::vals::Spisel45::PCLK2 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI5" , "pclk2")
            },
            crate::pac::rcc::vals::Spisel45::PER => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . per . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI5" , "per")
            },
            crate::pac::rcc::vals::Spisel45::IC9 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . ic9 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI5" , "ic9")
            },
            crate::pac::rcc::vals::Spisel45::IC14 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . ic14 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI5" , "ic14")
            },
            crate::pac::rcc::vals::Spisel45::MSI => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . msi . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI5" , "msi")
            },
            crate::pac::rcc::vals::Spisel45::HSI_DIV => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hsi_div . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI5" , "hsi_div")
            },
            crate::pac::rcc::vals::Spisel45::I2S_CKIN => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . i2s_ckin . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI5" , "i2s_ckin")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "SPI5"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI5" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((139u8, 20u8)),
            (155u8, 20u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::SPI5 {}
impl crate::rcc::SealedRccPeripheral for peripherals::SPI6 {
    fn frequency() -> crate::time::Hertz {
        match crate::pac::RCC.ccipr9().read().spi6sel() {
            crate::pac::rcc::vals::Spisel6::PCLK4 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . pclk4 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI6" , "pclk4")
            },
            crate::pac::rcc::vals::Spisel6::PER => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . per . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI6" , "per")
            },
            crate::pac::rcc::vals::Spisel6::IC8 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . ic8 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI6" , "ic8")
            },
            crate::pac::rcc::vals::Spisel6::IC9 => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . ic9 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI6" , "ic9")
            },
            crate::pac::rcc::vals::Spisel6::MSI => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . msi . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI6" , "msi")
            },
            crate::pac::rcc::vals::Spisel6::HSI_DIV => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . hsi_div . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI6" , "hsi_div")
            },
            crate::pac::rcc::vals::Spisel6::I2S_CKIN => unsafe {
                unwrap ! (crate :: rcc :: get_freqs () . i2s_ckin . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI6" , "i2s_ckin")
            },
            #[allow(unreachable_patterns)]
            _ => panic!(
                "attempted to use peripheral '{}' but its clock mux is not set to a valid \
                         clock. Change 'config.rcc.mux' to another clock.",
                "SPI6"
            ),
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk4 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SPI6" , "pclk4")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((141u8, 5u8)),
            (157u8, 5u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::SPI6 {}
impl crate::rcc::SealedRccPeripheral for peripherals::SYSCFG {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk4 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SYSCFG" , "pclk4")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk4 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "SYSCFG" , "pclk4")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((142u8, 0u8)),
            (158u8, 0u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::SYSCFG {}
impl crate::rcc::SealedRccPeripheral for peripherals::TIM9 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2_tim . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM9" , "pclk2_tim")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk2 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "TIM9" , "pclk2")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((139u8, 19u8)),
            (155u8, 19u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::TIM9 {}
impl crate::rcc::SealedRccPeripheral for peripherals::UCPD1 {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "UCPD1" , "pclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "UCPD1" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((138u8, 18u8)),
            (154u8, 18u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::UCPD1 {}
impl crate::rcc::SealedRccPeripheral for peripherals::WWDG {
    fn frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "WWDG" , "pclk1")
        }
    }
    fn bus_frequency() -> crate::time::Hertz {
        unsafe {
            unwrap ! (crate :: rcc :: get_freqs () . pclk1 . to_hertz () , "peripheral '{}' is configured to use the '{}' clock, which is not running. \
                    Either enable it in 'config.rcc' or change 'config.rcc.mux' to use another clock" , "WWDG" , "pclk1")
        }
    }
    const RCC_INFO: crate::rcc::RccInfo = unsafe {
        crate::rcc::RccInfo::new(
            Some((137u8, 11u8)),
            (153u8, 11u8),
            None,
            #[cfg(feature = "low-power")]
            crate::rcc::StopMode::Stop1,
        )
    };
}
impl crate::rcc::RccPeripheral for peripherals::WWDG {}
pub(crate) static mut REFCOUNTS: [u8; 0usize] = [];
pub mod mux {
    pub use crate::pac::rcc::vals::Dcmisel;
    pub use crate::pac::rcc::vals::I2c1sel;
    pub use crate::pac::rcc::vals::I2c2sel;
    pub use crate::pac::rcc::vals::I2c3sel;
    pub use crate::pac::rcc::vals::I2c4sel;
    pub use crate::pac::rcc::vals::Pssisel;
    pub use crate::pac::rcc::vals::Spisel1;
    pub use crate::pac::rcc::vals::Spisel23;
    pub use crate::pac::rcc::vals::Spisel45;
    pub use crate::pac::rcc::vals::Spisel6;
    #[derive(Clone, Copy)]
    #[non_exhaustive]
    pub struct ClockMux {
        pub dcmisel: Dcmisel,
        pub i2c1sel: I2c1sel,
        pub i2c2sel: I2c2sel,
        pub i2c3sel: I2c3sel,
        pub i2c4sel: I2c4sel,
        pub pssisel: Pssisel,
        pub spi1sel: Spisel1,
        pub spi2sel: Spisel23,
        pub spi3sel: Spisel23,
        pub spi4sel: Spisel45,
        pub spi5sel: Spisel45,
        pub spi6sel: Spisel6,
    }
    impl ClockMux {
        pub(crate) const fn default() -> Self {
            unsafe { ::core::mem::zeroed() }
        }
    }
    impl Default for ClockMux {
        fn default() -> Self {
            Self::default()
        }
    }
    impl ClockMux {
        pub(crate) fn init(&self) {
            crate::pac::RCC.ccipr1().modify(|w| {
                w.set_dcmisel(self.dcmisel);
            });
            crate::pac::RCC.ccipr4().modify(|w| {
                w.set_i2c1sel(self.i2c1sel);
                w.set_i2c2sel(self.i2c2sel);
                w.set_i2c3sel(self.i2c3sel);
                w.set_i2c4sel(self.i2c4sel);
            });
            crate::pac::RCC.ccipr7().modify(|w| {
                w.set_pssisel(self.pssisel);
            });
            crate::pac::RCC.ccipr9().modify(|w| {
                w.set_spi1sel(self.spi1sel);
                w.set_spi2sel(self.spi2sel);
                w.set_spi3sel(self.spi3sel);
                w.set_spi4sel(self.spi4sel);
                w.set_spi5sel(self.spi5sel);
                w.set_spi6sel(self.spi6sel);
            });
        }
    }
}
#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(C)]
pub struct Clocks {
    pub hclk1: crate::time::MaybeHertz,
    pub hclk3: crate::time::MaybeHertz,
    pub hclk4: crate::time::MaybeHertz,
    pub hclk5: crate::time::MaybeHertz,
    pub hsi_div: crate::time::MaybeHertz,
    pub i2s_ckin: crate::time::MaybeHertz,
    pub ic10: crate::time::MaybeHertz,
    pub ic14: crate::time::MaybeHertz,
    pub ic15: crate::time::MaybeHertz,
    pub ic17: crate::time::MaybeHertz,
    pub ic20: crate::time::MaybeHertz,
    pub ic8: crate::time::MaybeHertz,
    pub ic9: crate::time::MaybeHertz,
    pub msi: crate::time::MaybeHertz,
    pub pclk1: crate::time::MaybeHertz,
    pub pclk2: crate::time::MaybeHertz,
    pub pclk2_tim: crate::time::MaybeHertz,
    pub pclk4: crate::time::MaybeHertz,
    pub pclk5: crate::time::MaybeHertz,
    pub per: crate::time::MaybeHertz,
    pub rtc: crate::time::MaybeHertz,
    pub sys: crate::time::MaybeHertz,
}
pub unsafe fn init_dma() {}
pub unsafe fn init_bdma() {}
pub unsafe fn init_dmamux() {}
pub unsafe fn init_gpdma() {
    crate::pac::RCC.ahb1enr().modify(|w| w.set_gpdma1en(true));
    crate::pac::RCC.ahb5enr().modify(|w| w.set_hpdma1en(true));
}
pub unsafe fn init_gpio() {
    crate::pac::RCC.ahb4enr().modify(|w| w.set_gpioaen(true));
    crate::pac::RCC.ahb4enr().modify(|w| w.set_gpioben(true));
    crate::pac::RCC.ahb4enr().modify(|w| w.set_gpiocen(true));
    crate::pac::RCC.ahb4enr().modify(|w| w.set_gpioden(true));
    crate::pac::RCC.ahb4enr().modify(|w| w.set_gpioeen(true));
    crate::pac::RCC.ahb4enr().modify(|w| w.set_gpiofen(true));
    crate::pac::RCC.ahb4enr().modify(|w| w.set_gpiogen(true));
    crate::pac::RCC.ahb4enr().modify(|w| w.set_gpiohen(true));
    crate::pac::RCC.ahb4enr().modify(|w| w.set_gpionen(true));
    crate::pac::RCC.ahb4enr().modify(|w| w.set_gpiooen(true));
    crate::pac::RCC.ahb4enr().modify(|w| w.set_gpiopen(true));
    crate::pac::RCC.ahb4enr().modify(|w| w.set_gpioqen(true));
    crate::pac::GPIOA.moder().modify(|w| {
        w.set_moder(0, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(1, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(2, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(3, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(4, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(5, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(6, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(7, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(8, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(9, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(10, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(11, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(12, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(15, crate::pac::gpio::vals::Moder::ANALOG);
    });
    crate::pac::GPIOB.moder().modify(|w| {
        w.set_moder(0, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(1, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(2, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(3, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(4, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(5, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(6, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(7, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(8, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(9, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(10, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(11, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(12, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(13, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(14, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(15, crate::pac::gpio::vals::Moder::ANALOG);
    });
    crate::pac::GPIOC.moder().modify(|w| {
        w.set_moder(0, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(1, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(2, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(3, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(4, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(5, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(6, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(7, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(8, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(9, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(10, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(11, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(12, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(13, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(14, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(15, crate::pac::gpio::vals::Moder::ANALOG);
    });
    crate::pac::GPIOD.moder().modify(|w| {
        w.set_moder(0, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(1, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(2, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(3, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(4, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(5, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(6, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(7, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(8, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(9, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(10, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(11, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(12, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(13, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(14, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(15, crate::pac::gpio::vals::Moder::ANALOG);
    });
    crate::pac::GPIOE.moder().modify(|w| {
        w.set_moder(0, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(1, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(2, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(3, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(4, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(5, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(6, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(7, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(8, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(9, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(10, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(11, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(12, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(13, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(14, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(15, crate::pac::gpio::vals::Moder::ANALOG);
    });
    crate::pac::GPIOF.moder().modify(|w| {
        w.set_moder(0, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(1, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(2, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(3, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(4, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(5, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(6, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(7, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(8, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(9, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(10, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(11, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(12, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(13, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(14, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(15, crate::pac::gpio::vals::Moder::ANALOG);
    });
    crate::pac::GPIOG.moder().modify(|w| {
        w.set_moder(0, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(1, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(2, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(3, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(4, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(5, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(6, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(7, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(8, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(9, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(10, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(11, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(12, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(13, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(14, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(15, crate::pac::gpio::vals::Moder::ANALOG);
    });
    crate::pac::GPIOH.moder().modify(|w| {
        w.set_moder(0, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(1, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(2, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(3, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(4, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(5, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(6, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(7, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(8, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(9, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(10, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(11, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(12, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(13, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(14, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(15, crate::pac::gpio::vals::Moder::ANALOG);
    });
    crate::pac::GPION.moder().modify(|w| {
        w.set_moder(0, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(1, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(2, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(3, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(4, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(5, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(6, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(7, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(8, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(9, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(10, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(11, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(12, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(13, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(14, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(15, crate::pac::gpio::vals::Moder::ANALOG);
    });
    crate::pac::GPIOO.moder().modify(|w| {
        w.set_moder(0, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(1, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(2, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(3, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(4, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(5, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(6, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(7, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(8, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(9, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(10, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(11, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(12, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(13, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(14, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(15, crate::pac::gpio::vals::Moder::ANALOG);
    });
    crate::pac::GPIOP.moder().modify(|w| {
        w.set_moder(0, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(1, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(2, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(3, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(4, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(5, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(6, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(7, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(8, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(9, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(10, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(11, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(12, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(13, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(14, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(15, crate::pac::gpio::vals::Moder::ANALOG);
    });
    crate::pac::GPIOQ.moder().modify(|w| {
        w.set_moder(0, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(1, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(2, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(3, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(4, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(5, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(6, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(7, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(8, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(9, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(10, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(11, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(12, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(13, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(14, crate::pac::gpio::vals::Moder::ANALOG);
        w.set_moder(15, crate::pac::gpio::vals::Moder::ANALOG);
    });
}
pin_trait_impl!(crate::dcmi::D0Pin, DCMI, PA1, 9u8);
pin_trait_impl!(crate::dcmi::D1Pin, DCMI, PA10, 9u8);
pin_trait_impl!(crate::dcmi::D3Pin, DCMI, PA4, 9u8);
pin_trait_impl!(crate::dcmi::D8Pin, DCMI, PA5, 9u8);
pin_trait_impl!(crate::dcmi::PixClkPin, DCMI, PA6, 9u8);
pin_trait_impl!(crate::dcmi::D0Pin, DCMI, PA9, 9u8);
pin_trait_impl!(crate::dcmi::D4Pin, DCMI, PB0, 9u8);
pin_trait_impl!(crate::dcmi::D10Pin, DCMI, PB14, 9u8);
pin_trait_impl!(crate::dcmi::VSyncPin, DCMI, PB4, 9u8);
pin_trait_impl!(crate::dcmi::D10Pin, DCMI, PB5, 9u8);
pin_trait_impl!(crate::dcmi::D6Pin, DCMI, PB6, 9u8);
pin_trait_impl!(crate::dcmi::D7Pin, DCMI, PB7, 9u8);
pin_trait_impl!(crate::dcmi::VSyncPin, DCMI, PB8, 9u8);
pin_trait_impl!(crate::dcmi::D3Pin, DCMI, PB9, 9u8);
pin_trait_impl!(crate::dcmi::HSyncPin, DCMI, PC0, 9u8);
pin_trait_impl!(crate::dcmi::D7Pin, DCMI, PC1, 9u8);
pin_trait_impl!(crate::dcmi::D4Pin, DCMI, PC11, 9u8);
pin_trait_impl!(crate::dcmi::D9Pin, DCMI, PC12, 9u8);
pin_trait_impl!(crate::dcmi::D13Pin, DCMI, PC2, 9u8);
pin_trait_impl!(crate::dcmi::D2Pin, DCMI, PC3, 9u8);
pin_trait_impl!(crate::dcmi::D2Pin, DCMI, PC5, 9u8);
pin_trait_impl!(crate::dcmi::D1Pin, DCMI, PC6, 9u8);
pin_trait_impl!(crate::dcmi::D1Pin, DCMI, PC7, 9u8);
pin_trait_impl!(crate::dcmi::D2Pin, DCMI, PC8, 9u8);
pin_trait_impl!(crate::dcmi::D3Pin, DCMI, PC9, 9u8);
pin_trait_impl!(crate::dcmi::HSyncPin, DCMI, PD0, 9u8);
pin_trait_impl!(crate::dcmi::D12Pin, DCMI, PD12, 9u8);
pin_trait_impl!(crate::dcmi::D13Pin, DCMI, PD13, 9u8);
pin_trait_impl!(crate::dcmi::D9Pin, DCMI, PD4, 9u8);
pin_trait_impl!(crate::dcmi::PixClkPin, DCMI, PD5, 9u8);
pin_trait_impl!(crate::dcmi::D0Pin, DCMI, PD7, 9u8);
pin_trait_impl!(crate::dcmi::D11Pin, DCMI, PD8, 9u8);
pin_trait_impl!(crate::dcmi::D11Pin, DCMI, PD9, 9u8);
pin_trait_impl!(crate::dcmi::D2Pin, DCMI, PE0, 9u8);
pin_trait_impl!(crate::dcmi::D8Pin, DCMI, PE1, 9u8);
pin_trait_impl!(crate::dcmi::D3Pin, DCMI, PE10, 9u8);
pin_trait_impl!(crate::dcmi::D5Pin, DCMI, PE4, 9u8);
pin_trait_impl!(crate::dcmi::D5Pin, DCMI, PE5, 9u8);
pin_trait_impl!(crate::dcmi::D1Pin, DCMI, PE6, 10u8);
pin_trait_impl!(crate::dcmi::VSyncPin, DCMI, PE6, 9u8);
pin_trait_impl!(crate::dcmi::D4Pin, DCMI, PE8, 9u8);
pin_trait_impl!(crate::dcmi::D9Pin, DCMI, PF0, 9u8);
pin_trait_impl!(crate::dcmi::D7Pin, DCMI, PF1, 9u8);
pin_trait_impl!(crate::dcmi::D11Pin, DCMI, PF10, 9u8);
pin_trait_impl!(crate::dcmi::D13Pin, DCMI, PF12, 9u8);
pin_trait_impl!(crate::dcmi::D10Pin, DCMI, PF13, 9u8);
pin_trait_impl!(crate::dcmi::HSyncPin, DCMI, PF3, 9u8);
pin_trait_impl!(crate::dcmi::HSyncPin, DCMI, PF4, 9u8);
pin_trait_impl!(crate::dcmi::D6Pin, DCMI, PF5, 9u8);
pin_trait_impl!(crate::dcmi::PixClkPin, DCMI, PG1, 9u8);
pin_trait_impl!(crate::dcmi::D2Pin, DCMI, PG10, 9u8);
pin_trait_impl!(crate::dcmi::D12Pin, DCMI, PG13, 9u8);
pin_trait_impl!(crate::dcmi::D11Pin, DCMI, PG14, 9u8);
pin_trait_impl!(crate::dcmi::D4Pin, DCMI, PG15, 9u8);
pin_trait_impl!(crate::dcmi::D6Pin, DCMI, PG2, 9u8);
pin_trait_impl!(crate::dcmi::HSyncPin, DCMI, PG3, 9u8);
pin_trait_impl!(crate::dcmi::D12Pin, DCMI, PG6, 9u8);
pin_trait_impl!(crate::dcmi::D13Pin, DCMI, PG7, 9u8);
pin_trait_impl!(crate::dcmi::D11Pin, DCMI, PH2, 9u8);
pin_trait_impl!(crate::dcmi::D6Pin, DCMI, PH9, 9u8);
pin_trait_impl!(crate::dcmi::D5Pin, DCMI, PN9, 10u8);
pin_trait_impl!(
    crate::i2c::SdaPin,
    I2C1,
    PC1,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SclPin,
    I2C1,
    PE5,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SdaPin,
    I2C1,
    PE6,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SclPin,
    I2C1,
    PH9,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SclPin,
    I2C2,
    PB10,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SdaPin,
    I2C2,
    PB11,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SclPin,
    I2C2,
    PD14,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SdaPin,
    I2C2,
    PD15,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SdaPin,
    I2C2,
    PD4,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SclPin,
    I2C3,
    PA8,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SdaPin,
    I2C3,
    PA9,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SdaPin,
    I2C3,
    PC9,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SclPin,
    I2C4,
    PC10,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SdaPin,
    I2C4,
    PC11,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SdaPin,
    I2C4,
    PD11,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SclPin,
    I2C4,
    PE13,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::i2c::SdaPin,
    I2C4,
    PE14,
    4u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(crate::rcc::McoPin, MCO1, PA8, 0u8);
pin_trait_impl!(crate::rcc::McoPin, MCO2, PC9, 0u8);
pin_trait_impl!(
    crate::spi::WsPin,
    SPI1,
    PA15,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI1,
    PA15,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CkPin,
    SPI1,
    PA5,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI1,
    PA5,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI1,
    PA6,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI1,
    PA7,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI1,
    PB4,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI1,
    PB5,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI1,
    PB8,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CkPin,
    SPI1,
    PB9,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI1,
    PB9,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CkPin,
    SPI1,
    PC0,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI1,
    PC0,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI1,
    PC3,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::WsPin,
    SPI1,
    PC5,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI1,
    PC5,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MckPin,
    SPI1,
    PD10,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::WsPin,
    SPI1,
    PF4,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI1,
    PF4,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CkPin,
    SPI1,
    PF7,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI1,
    PF7,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::WsPin,
    SPI2,
    PA11,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI2,
    PA11,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CkPin,
    SPI2,
    PA12,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI2,
    PA12,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CkPin,
    SPI2,
    PA9,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI2,
    PA9,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CkPin,
    SPI2,
    PB10,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI2,
    PB10,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::WsPin,
    SPI2,
    PB12,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI2,
    PB12,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::WsPin,
    SPI2,
    PB4,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI2,
    PB4,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::WsPin,
    SPI2,
    PC1,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI2,
    PC1,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI2,
    PC4,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MckPin,
    SPI2,
    PC6,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI2,
    PD11,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI2,
    PD2,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI2,
    PD6,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI2,
    PD7,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CkPin,
    SPI2,
    PF2,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI2,
    PF2,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CkPin,
    SPI2,
    PG10,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI2,
    PG10,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI2,
    PG8,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI2,
    PP8,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI2,
    PP9,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::WsPin,
    SPI3,
    PA15,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI3,
    PA15,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI3,
    PB2,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI3,
    PB4,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI3,
    PB5,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CkPin,
    SPI3,
    PC0,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI3,
    PC0,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CkPin,
    SPI3,
    PC10,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI3,
    PC10,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI3,
    PC11,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI3,
    PC12,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI3,
    PC2,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MckPin,
    SPI3,
    PC7,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::WsPin,
    SPI3,
    PD7,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI3,
    PD7,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::WsPin,
    SPI3,
    PF4,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI3,
    PF4,
    6u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI4,
    PB0,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI4,
    PB6,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI4,
    PB7,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI4,
    PE11,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI4,
    PE12,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI4,
    PE13,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI4,
    PE14,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI4,
    PE2,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI5,
    PA3,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI5,
    PA4,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI5,
    PD4,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI5,
    PE15,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI5,
    PF11,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI5,
    PF12,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI5,
    PF13,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI5,
    PF14,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI5,
    PF15,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI5,
    PG1,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI5,
    PG12,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI5,
    PG2,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI5,
    PH5,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI5,
    PH6,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI5,
    PH7,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI5,
    PH8,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::WsPin,
    SPI6,
    PA0,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI6,
    PA0,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::WsPin,
    SPI6,
    PA15,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI6,
    PA15,
    7u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CkPin,
    SPI6,
    PA5,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI6,
    PA5,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI6,
    PA6,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI6,
    PA7,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CkPin,
    SPI6,
    PB13,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI6,
    PB13,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::WsPin,
    SPI6,
    PB15,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI6,
    PB15,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI6,
    PB4,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI6,
    PB5,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CkPin,
    SPI6,
    PC0,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI6,
    PC0,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CkPin,
    SPI6,
    PC12,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::SckPin,
    SPI6,
    PC12,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MisoPin,
    SPI6,
    PE4,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::WsPin,
    SPI6,
    PF4,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::CsPin,
    SPI6,
    PF4,
    8u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MckPin,
    SPI6,
    PF6,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::spi::MosiPin,
    SPI6,
    PG14,
    5u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM9,
    PA0,
    3u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM9,
    PA5,
    3u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM9,
    PB1,
    3u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM9,
    PC6,
    3u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch2>,
    TIM9,
    PC7,
    3u8,
    crate::gpio::AfioRemapNotApplicable
);
pin_trait_impl!(
    crate::timer::TimerPin<Ch1>,
    TIM9,
    PF7,
    3u8,
    crate::gpio::AfioRemapNotApplicable
);
dma_trait_impl!(crate::cryp::DmaIn, CRYP, GPDMA1_CH0, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, GPDMA1_CH1, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, GPDMA1_CH2, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, GPDMA1_CH3, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, GPDMA1_CH4, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, GPDMA1_CH5, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, GPDMA1_CH6, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, GPDMA1_CH7, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, GPDMA1_CH8, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, GPDMA1_CH9, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, GPDMA1_CH10, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, GPDMA1_CH11, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, GPDMA1_CH12, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, GPDMA1_CH13, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, GPDMA1_CH14, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, GPDMA1_CH15, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, HPDMA1_CH0, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, HPDMA1_CH1, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, HPDMA1_CH2, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, HPDMA1_CH3, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, HPDMA1_CH4, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, HPDMA1_CH5, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, HPDMA1_CH6, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, HPDMA1_CH7, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, HPDMA1_CH8, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, HPDMA1_CH9, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, HPDMA1_CH10, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, HPDMA1_CH11, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, HPDMA1_CH12, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, HPDMA1_CH13, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, HPDMA1_CH14, 9u8, {});
dma_trait_impl!(crate::cryp::DmaIn, CRYP, HPDMA1_CH15, 9u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, GPDMA1_CH0, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, GPDMA1_CH1, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, GPDMA1_CH2, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, GPDMA1_CH3, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, GPDMA1_CH4, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, GPDMA1_CH5, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, GPDMA1_CH6, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, GPDMA1_CH7, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, GPDMA1_CH8, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, GPDMA1_CH9, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, GPDMA1_CH10, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, GPDMA1_CH11, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, GPDMA1_CH12, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, GPDMA1_CH13, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, GPDMA1_CH14, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, GPDMA1_CH15, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, HPDMA1_CH0, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, HPDMA1_CH1, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, HPDMA1_CH2, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, HPDMA1_CH3, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, HPDMA1_CH4, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, HPDMA1_CH5, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, HPDMA1_CH6, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, HPDMA1_CH7, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, HPDMA1_CH8, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, HPDMA1_CH9, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, HPDMA1_CH10, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, HPDMA1_CH11, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, HPDMA1_CH12, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, HPDMA1_CH13, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, HPDMA1_CH14, 10u8, {});
dma_trait_impl!(crate::cryp::DmaOut, CRYP, HPDMA1_CH15, 10u8, {});
dma_trait_impl!(crate::dcmi::FrameDma, DCMI, GPDMA1_CH0, 140u8, {});
dma_trait_impl!(crate::dcmi::FrameDma, DCMI, GPDMA1_CH1, 140u8, {});
dma_trait_impl!(crate::dcmi::FrameDma, DCMI, GPDMA1_CH2, 140u8, {});
dma_trait_impl!(crate::dcmi::FrameDma, DCMI, GPDMA1_CH3, 140u8, {});
dma_trait_impl!(crate::dcmi::FrameDma, DCMI, GPDMA1_CH4, 140u8, {});
dma_trait_impl!(crate::dcmi::FrameDma, DCMI, GPDMA1_CH5, 140u8, {});
dma_trait_impl!(crate::dcmi::FrameDma, DCMI, GPDMA1_CH6, 140u8, {});
dma_trait_impl!(crate::dcmi::FrameDma, DCMI, GPDMA1_CH7, 140u8, {});
dma_trait_impl!(crate::dcmi::FrameDma, DCMI, GPDMA1_CH8, 140u8, {});
dma_trait_impl!(crate::dcmi::FrameDma, DCMI, GPDMA1_CH9, 140u8, {});
dma_trait_impl!(crate::dcmi::FrameDma, DCMI, GPDMA1_CH10, 140u8, {});
dma_trait_impl!(crate::dcmi::FrameDma, DCMI, GPDMA1_CH11, 140u8, {});
dma_trait_impl!(crate::dcmi::FrameDma, DCMI, GPDMA1_CH12, 140u8, {});
dma_trait_impl!(crate::dcmi::FrameDma, DCMI, GPDMA1_CH13, 140u8, {});
dma_trait_impl!(crate::dcmi::FrameDma, DCMI, GPDMA1_CH14, 140u8, {});
dma_trait_impl!(crate::dcmi::FrameDma, DCMI, GPDMA1_CH15, 140u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, GPDMA1_CH0, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, GPDMA1_CH1, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, GPDMA1_CH2, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, GPDMA1_CH3, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, GPDMA1_CH4, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, GPDMA1_CH5, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, GPDMA1_CH6, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, GPDMA1_CH7, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, GPDMA1_CH8, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, GPDMA1_CH9, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, GPDMA1_CH10, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, GPDMA1_CH11, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, GPDMA1_CH12, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, GPDMA1_CH13, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, GPDMA1_CH14, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, GPDMA1_CH15, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, HPDMA1_CH0, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, HPDMA1_CH1, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, HPDMA1_CH2, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, HPDMA1_CH3, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, HPDMA1_CH4, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, HPDMA1_CH5, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, HPDMA1_CH6, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, HPDMA1_CH7, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, HPDMA1_CH8, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, HPDMA1_CH9, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, HPDMA1_CH10, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, HPDMA1_CH11, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, HPDMA1_CH12, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, HPDMA1_CH13, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, HPDMA1_CH14, 13u8, {});
dma_trait_impl!(crate::hash::Dma, HASH, HPDMA1_CH15, 13u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, GPDMA1_CH0, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, GPDMA1_CH1, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, GPDMA1_CH2, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, GPDMA1_CH3, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, GPDMA1_CH4, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, GPDMA1_CH5, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, GPDMA1_CH6, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, GPDMA1_CH7, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, GPDMA1_CH8, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, GPDMA1_CH9, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, GPDMA1_CH10, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, GPDMA1_CH11, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, GPDMA1_CH12, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, GPDMA1_CH13, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, GPDMA1_CH14, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, GPDMA1_CH15, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, HPDMA1_CH0, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, HPDMA1_CH1, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, HPDMA1_CH2, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, HPDMA1_CH3, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, HPDMA1_CH4, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, HPDMA1_CH5, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, HPDMA1_CH6, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, HPDMA1_CH7, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, HPDMA1_CH8, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, HPDMA1_CH9, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, HPDMA1_CH10, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, HPDMA1_CH11, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, HPDMA1_CH12, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, HPDMA1_CH13, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, HPDMA1_CH14, 95u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C1, HPDMA1_CH15, 95u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, GPDMA1_CH0, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, GPDMA1_CH1, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, GPDMA1_CH2, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, GPDMA1_CH3, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, GPDMA1_CH4, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, GPDMA1_CH5, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, GPDMA1_CH6, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, GPDMA1_CH7, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, GPDMA1_CH8, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, GPDMA1_CH9, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, GPDMA1_CH10, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, GPDMA1_CH11, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, GPDMA1_CH12, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, GPDMA1_CH13, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, GPDMA1_CH14, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, GPDMA1_CH15, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, HPDMA1_CH0, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, HPDMA1_CH1, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, HPDMA1_CH2, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, HPDMA1_CH3, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, HPDMA1_CH4, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, HPDMA1_CH5, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, HPDMA1_CH6, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, HPDMA1_CH7, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, HPDMA1_CH8, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, HPDMA1_CH9, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, HPDMA1_CH10, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, HPDMA1_CH11, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, HPDMA1_CH12, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, HPDMA1_CH13, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, HPDMA1_CH14, 96u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C1, HPDMA1_CH15, 96u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, GPDMA1_CH0, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, GPDMA1_CH1, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, GPDMA1_CH2, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, GPDMA1_CH3, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, GPDMA1_CH4, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, GPDMA1_CH5, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, GPDMA1_CH6, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, GPDMA1_CH7, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, GPDMA1_CH8, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, GPDMA1_CH9, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, GPDMA1_CH10, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, GPDMA1_CH11, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, GPDMA1_CH12, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, GPDMA1_CH13, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, GPDMA1_CH14, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, GPDMA1_CH15, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, HPDMA1_CH0, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, HPDMA1_CH1, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, HPDMA1_CH2, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, HPDMA1_CH3, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, HPDMA1_CH4, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, HPDMA1_CH5, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, HPDMA1_CH6, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, HPDMA1_CH7, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, HPDMA1_CH8, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, HPDMA1_CH9, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, HPDMA1_CH10, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, HPDMA1_CH11, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, HPDMA1_CH12, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, HPDMA1_CH13, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, HPDMA1_CH14, 97u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C2, HPDMA1_CH15, 97u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, GPDMA1_CH0, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, GPDMA1_CH1, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, GPDMA1_CH2, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, GPDMA1_CH3, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, GPDMA1_CH4, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, GPDMA1_CH5, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, GPDMA1_CH6, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, GPDMA1_CH7, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, GPDMA1_CH8, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, GPDMA1_CH9, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, GPDMA1_CH10, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, GPDMA1_CH11, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, GPDMA1_CH12, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, GPDMA1_CH13, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, GPDMA1_CH14, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, GPDMA1_CH15, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, HPDMA1_CH0, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, HPDMA1_CH1, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, HPDMA1_CH2, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, HPDMA1_CH3, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, HPDMA1_CH4, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, HPDMA1_CH5, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, HPDMA1_CH6, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, HPDMA1_CH7, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, HPDMA1_CH8, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, HPDMA1_CH9, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, HPDMA1_CH10, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, HPDMA1_CH11, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, HPDMA1_CH12, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, HPDMA1_CH13, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, HPDMA1_CH14, 98u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C2, HPDMA1_CH15, 98u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, GPDMA1_CH0, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, GPDMA1_CH1, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, GPDMA1_CH2, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, GPDMA1_CH3, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, GPDMA1_CH4, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, GPDMA1_CH5, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, GPDMA1_CH6, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, GPDMA1_CH7, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, GPDMA1_CH8, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, GPDMA1_CH9, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, GPDMA1_CH10, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, GPDMA1_CH11, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, GPDMA1_CH12, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, GPDMA1_CH13, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, GPDMA1_CH14, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, GPDMA1_CH15, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, HPDMA1_CH0, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, HPDMA1_CH1, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, HPDMA1_CH2, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, HPDMA1_CH3, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, HPDMA1_CH4, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, HPDMA1_CH5, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, HPDMA1_CH6, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, HPDMA1_CH7, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, HPDMA1_CH8, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, HPDMA1_CH9, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, HPDMA1_CH10, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, HPDMA1_CH11, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, HPDMA1_CH12, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, HPDMA1_CH13, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, HPDMA1_CH14, 99u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C3, HPDMA1_CH15, 99u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, GPDMA1_CH0, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, GPDMA1_CH1, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, GPDMA1_CH2, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, GPDMA1_CH3, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, GPDMA1_CH4, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, GPDMA1_CH5, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, GPDMA1_CH6, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, GPDMA1_CH7, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, GPDMA1_CH8, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, GPDMA1_CH9, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, GPDMA1_CH10, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, GPDMA1_CH11, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, GPDMA1_CH12, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, GPDMA1_CH13, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, GPDMA1_CH14, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, GPDMA1_CH15, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, HPDMA1_CH0, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, HPDMA1_CH1, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, HPDMA1_CH2, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, HPDMA1_CH3, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, HPDMA1_CH4, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, HPDMA1_CH5, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, HPDMA1_CH6, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, HPDMA1_CH7, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, HPDMA1_CH8, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, HPDMA1_CH9, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, HPDMA1_CH10, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, HPDMA1_CH11, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, HPDMA1_CH12, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, HPDMA1_CH13, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, HPDMA1_CH14, 100u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C3, HPDMA1_CH15, 100u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, GPDMA1_CH0, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, GPDMA1_CH1, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, GPDMA1_CH2, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, GPDMA1_CH3, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, GPDMA1_CH4, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, GPDMA1_CH5, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, GPDMA1_CH6, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, GPDMA1_CH7, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, GPDMA1_CH8, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, GPDMA1_CH9, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, GPDMA1_CH10, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, GPDMA1_CH11, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, GPDMA1_CH12, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, GPDMA1_CH13, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, GPDMA1_CH14, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, GPDMA1_CH15, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, HPDMA1_CH0, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, HPDMA1_CH1, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, HPDMA1_CH2, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, HPDMA1_CH3, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, HPDMA1_CH4, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, HPDMA1_CH5, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, HPDMA1_CH6, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, HPDMA1_CH7, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, HPDMA1_CH8, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, HPDMA1_CH9, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, HPDMA1_CH10, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, HPDMA1_CH11, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, HPDMA1_CH12, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, HPDMA1_CH13, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, HPDMA1_CH14, 101u8, {});
dma_trait_impl!(crate::i2c::RxDma, I2C4, HPDMA1_CH15, 101u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, GPDMA1_CH0, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, GPDMA1_CH1, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, GPDMA1_CH2, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, GPDMA1_CH3, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, GPDMA1_CH4, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, GPDMA1_CH5, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, GPDMA1_CH6, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, GPDMA1_CH7, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, GPDMA1_CH8, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, GPDMA1_CH9, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, GPDMA1_CH10, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, GPDMA1_CH11, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, GPDMA1_CH12, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, GPDMA1_CH13, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, GPDMA1_CH14, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, GPDMA1_CH15, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, HPDMA1_CH0, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, HPDMA1_CH1, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, HPDMA1_CH2, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, HPDMA1_CH3, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, HPDMA1_CH4, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, HPDMA1_CH5, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, HPDMA1_CH6, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, HPDMA1_CH7, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, HPDMA1_CH8, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, HPDMA1_CH9, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, HPDMA1_CH10, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, HPDMA1_CH11, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, HPDMA1_CH12, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, HPDMA1_CH13, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, HPDMA1_CH14, 102u8, {});
dma_trait_impl!(crate::i2c::TxDma, I2C4, HPDMA1_CH15, 102u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, GPDMA1_CH0, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, GPDMA1_CH1, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, GPDMA1_CH2, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, GPDMA1_CH3, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, GPDMA1_CH4, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, GPDMA1_CH5, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, GPDMA1_CH6, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, GPDMA1_CH7, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, GPDMA1_CH8, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, GPDMA1_CH9, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, GPDMA1_CH10, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, GPDMA1_CH11, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, GPDMA1_CH12, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, GPDMA1_CH13, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, GPDMA1_CH14, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, GPDMA1_CH15, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, HPDMA1_CH0, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, HPDMA1_CH1, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, HPDMA1_CH2, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, HPDMA1_CH3, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, HPDMA1_CH4, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, HPDMA1_CH5, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, HPDMA1_CH6, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, HPDMA1_CH7, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, HPDMA1_CH8, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, HPDMA1_CH9, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, HPDMA1_CH10, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, HPDMA1_CH11, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, HPDMA1_CH12, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, HPDMA1_CH13, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, HPDMA1_CH14, 79u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI1, HPDMA1_CH15, 79u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, GPDMA1_CH0, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, GPDMA1_CH1, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, GPDMA1_CH2, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, GPDMA1_CH3, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, GPDMA1_CH4, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, GPDMA1_CH5, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, GPDMA1_CH6, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, GPDMA1_CH7, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, GPDMA1_CH8, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, GPDMA1_CH9, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, GPDMA1_CH10, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, GPDMA1_CH11, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, GPDMA1_CH12, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, GPDMA1_CH13, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, GPDMA1_CH14, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, GPDMA1_CH15, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, HPDMA1_CH0, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, HPDMA1_CH1, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, HPDMA1_CH2, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, HPDMA1_CH3, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, HPDMA1_CH4, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, HPDMA1_CH5, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, HPDMA1_CH6, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, HPDMA1_CH7, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, HPDMA1_CH8, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, HPDMA1_CH9, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, HPDMA1_CH10, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, HPDMA1_CH11, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, HPDMA1_CH12, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, HPDMA1_CH13, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, HPDMA1_CH14, 80u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI1, HPDMA1_CH15, 80u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, GPDMA1_CH0, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, GPDMA1_CH1, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, GPDMA1_CH2, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, GPDMA1_CH3, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, GPDMA1_CH4, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, GPDMA1_CH5, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, GPDMA1_CH6, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, GPDMA1_CH7, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, GPDMA1_CH8, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, GPDMA1_CH9, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, GPDMA1_CH10, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, GPDMA1_CH11, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, GPDMA1_CH12, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, GPDMA1_CH13, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, GPDMA1_CH14, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, GPDMA1_CH15, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, HPDMA1_CH0, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, HPDMA1_CH1, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, HPDMA1_CH2, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, HPDMA1_CH3, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, HPDMA1_CH4, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, HPDMA1_CH5, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, HPDMA1_CH6, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, HPDMA1_CH7, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, HPDMA1_CH8, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, HPDMA1_CH9, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, HPDMA1_CH10, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, HPDMA1_CH11, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, HPDMA1_CH12, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, HPDMA1_CH13, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, HPDMA1_CH14, 81u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI2, HPDMA1_CH15, 81u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, GPDMA1_CH0, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, GPDMA1_CH1, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, GPDMA1_CH2, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, GPDMA1_CH3, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, GPDMA1_CH4, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, GPDMA1_CH5, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, GPDMA1_CH6, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, GPDMA1_CH7, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, GPDMA1_CH8, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, GPDMA1_CH9, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, GPDMA1_CH10, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, GPDMA1_CH11, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, GPDMA1_CH12, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, GPDMA1_CH13, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, GPDMA1_CH14, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, GPDMA1_CH15, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, HPDMA1_CH0, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, HPDMA1_CH1, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, HPDMA1_CH2, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, HPDMA1_CH3, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, HPDMA1_CH4, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, HPDMA1_CH5, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, HPDMA1_CH6, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, HPDMA1_CH7, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, HPDMA1_CH8, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, HPDMA1_CH9, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, HPDMA1_CH10, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, HPDMA1_CH11, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, HPDMA1_CH12, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, HPDMA1_CH13, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, HPDMA1_CH14, 82u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI2, HPDMA1_CH15, 82u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, GPDMA1_CH0, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, GPDMA1_CH1, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, GPDMA1_CH2, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, GPDMA1_CH3, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, GPDMA1_CH4, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, GPDMA1_CH5, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, GPDMA1_CH6, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, GPDMA1_CH7, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, GPDMA1_CH8, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, GPDMA1_CH9, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, GPDMA1_CH10, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, GPDMA1_CH11, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, GPDMA1_CH12, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, GPDMA1_CH13, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, GPDMA1_CH14, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, GPDMA1_CH15, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, HPDMA1_CH0, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, HPDMA1_CH1, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, HPDMA1_CH2, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, HPDMA1_CH3, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, HPDMA1_CH4, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, HPDMA1_CH5, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, HPDMA1_CH6, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, HPDMA1_CH7, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, HPDMA1_CH8, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, HPDMA1_CH9, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, HPDMA1_CH10, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, HPDMA1_CH11, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, HPDMA1_CH12, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, HPDMA1_CH13, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, HPDMA1_CH14, 83u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI3, HPDMA1_CH15, 83u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, GPDMA1_CH0, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, GPDMA1_CH1, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, GPDMA1_CH2, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, GPDMA1_CH3, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, GPDMA1_CH4, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, GPDMA1_CH5, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, GPDMA1_CH6, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, GPDMA1_CH7, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, GPDMA1_CH8, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, GPDMA1_CH9, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, GPDMA1_CH10, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, GPDMA1_CH11, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, GPDMA1_CH12, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, GPDMA1_CH13, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, GPDMA1_CH14, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, GPDMA1_CH15, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, HPDMA1_CH0, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, HPDMA1_CH1, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, HPDMA1_CH2, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, HPDMA1_CH3, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, HPDMA1_CH4, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, HPDMA1_CH5, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, HPDMA1_CH6, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, HPDMA1_CH7, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, HPDMA1_CH8, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, HPDMA1_CH9, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, HPDMA1_CH10, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, HPDMA1_CH11, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, HPDMA1_CH12, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, HPDMA1_CH13, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, HPDMA1_CH14, 84u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI3, HPDMA1_CH15, 84u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, GPDMA1_CH0, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, GPDMA1_CH1, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, GPDMA1_CH2, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, GPDMA1_CH3, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, GPDMA1_CH4, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, GPDMA1_CH5, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, GPDMA1_CH6, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, GPDMA1_CH7, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, GPDMA1_CH8, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, GPDMA1_CH9, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, GPDMA1_CH10, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, GPDMA1_CH11, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, GPDMA1_CH12, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, GPDMA1_CH13, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, GPDMA1_CH14, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, GPDMA1_CH15, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, HPDMA1_CH0, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, HPDMA1_CH1, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, HPDMA1_CH2, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, HPDMA1_CH3, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, HPDMA1_CH4, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, HPDMA1_CH5, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, HPDMA1_CH6, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, HPDMA1_CH7, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, HPDMA1_CH8, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, HPDMA1_CH9, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, HPDMA1_CH10, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, HPDMA1_CH11, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, HPDMA1_CH12, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, HPDMA1_CH13, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, HPDMA1_CH14, 85u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI4, HPDMA1_CH15, 85u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, GPDMA1_CH0, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, GPDMA1_CH1, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, GPDMA1_CH2, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, GPDMA1_CH3, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, GPDMA1_CH4, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, GPDMA1_CH5, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, GPDMA1_CH6, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, GPDMA1_CH7, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, GPDMA1_CH8, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, GPDMA1_CH9, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, GPDMA1_CH10, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, GPDMA1_CH11, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, GPDMA1_CH12, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, GPDMA1_CH13, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, GPDMA1_CH14, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, GPDMA1_CH15, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, HPDMA1_CH0, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, HPDMA1_CH1, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, HPDMA1_CH2, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, HPDMA1_CH3, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, HPDMA1_CH4, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, HPDMA1_CH5, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, HPDMA1_CH6, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, HPDMA1_CH7, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, HPDMA1_CH8, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, HPDMA1_CH9, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, HPDMA1_CH10, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, HPDMA1_CH11, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, HPDMA1_CH12, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, HPDMA1_CH13, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, HPDMA1_CH14, 86u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI4, HPDMA1_CH15, 86u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, GPDMA1_CH0, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, GPDMA1_CH1, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, GPDMA1_CH2, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, GPDMA1_CH3, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, GPDMA1_CH4, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, GPDMA1_CH5, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, GPDMA1_CH6, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, GPDMA1_CH7, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, GPDMA1_CH8, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, GPDMA1_CH9, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, GPDMA1_CH10, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, GPDMA1_CH11, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, GPDMA1_CH12, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, GPDMA1_CH13, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, GPDMA1_CH14, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, GPDMA1_CH15, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, HPDMA1_CH0, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, HPDMA1_CH1, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, HPDMA1_CH2, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, HPDMA1_CH3, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, HPDMA1_CH4, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, HPDMA1_CH5, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, HPDMA1_CH6, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, HPDMA1_CH7, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, HPDMA1_CH8, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, HPDMA1_CH9, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, HPDMA1_CH10, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, HPDMA1_CH11, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, HPDMA1_CH12, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, HPDMA1_CH13, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, HPDMA1_CH14, 87u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI5, HPDMA1_CH15, 87u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, GPDMA1_CH0, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, GPDMA1_CH1, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, GPDMA1_CH2, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, GPDMA1_CH3, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, GPDMA1_CH4, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, GPDMA1_CH5, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, GPDMA1_CH6, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, GPDMA1_CH7, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, GPDMA1_CH8, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, GPDMA1_CH9, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, GPDMA1_CH10, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, GPDMA1_CH11, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, GPDMA1_CH12, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, GPDMA1_CH13, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, GPDMA1_CH14, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, GPDMA1_CH15, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, HPDMA1_CH0, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, HPDMA1_CH1, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, HPDMA1_CH2, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, HPDMA1_CH3, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, HPDMA1_CH4, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, HPDMA1_CH5, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, HPDMA1_CH6, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, HPDMA1_CH7, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, HPDMA1_CH8, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, HPDMA1_CH9, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, HPDMA1_CH10, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, HPDMA1_CH11, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, HPDMA1_CH12, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, HPDMA1_CH13, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, HPDMA1_CH14, 88u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI5, HPDMA1_CH15, 88u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, GPDMA1_CH0, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, GPDMA1_CH1, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, GPDMA1_CH2, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, GPDMA1_CH3, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, GPDMA1_CH4, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, GPDMA1_CH5, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, GPDMA1_CH6, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, GPDMA1_CH7, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, GPDMA1_CH8, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, GPDMA1_CH9, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, GPDMA1_CH10, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, GPDMA1_CH11, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, GPDMA1_CH12, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, GPDMA1_CH13, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, GPDMA1_CH14, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, GPDMA1_CH15, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, HPDMA1_CH0, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, HPDMA1_CH1, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, HPDMA1_CH2, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, HPDMA1_CH3, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, HPDMA1_CH4, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, HPDMA1_CH5, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, HPDMA1_CH6, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, HPDMA1_CH7, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, HPDMA1_CH8, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, HPDMA1_CH9, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, HPDMA1_CH10, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, HPDMA1_CH11, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, HPDMA1_CH12, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, HPDMA1_CH13, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, HPDMA1_CH14, 89u8, {});
dma_trait_impl!(crate::spi::RxDma, SPI6, HPDMA1_CH15, 89u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, GPDMA1_CH0, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, GPDMA1_CH1, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, GPDMA1_CH2, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, GPDMA1_CH3, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, GPDMA1_CH4, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, GPDMA1_CH5, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, GPDMA1_CH6, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, GPDMA1_CH7, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, GPDMA1_CH8, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, GPDMA1_CH9, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, GPDMA1_CH10, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, GPDMA1_CH11, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, GPDMA1_CH12, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, GPDMA1_CH13, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, GPDMA1_CH14, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, GPDMA1_CH15, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, HPDMA1_CH0, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, HPDMA1_CH1, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, HPDMA1_CH2, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, HPDMA1_CH3, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, HPDMA1_CH4, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, HPDMA1_CH5, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, HPDMA1_CH6, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, HPDMA1_CH7, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, HPDMA1_CH8, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, HPDMA1_CH9, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, HPDMA1_CH10, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, HPDMA1_CH11, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, HPDMA1_CH12, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, HPDMA1_CH13, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, HPDMA1_CH14, 90u8, {});
dma_trait_impl!(crate::spi::TxDma, SPI6, HPDMA1_CH15, 90u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, GPDMA1_CH0, 138u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, GPDMA1_CH1, 138u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, GPDMA1_CH2, 138u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, GPDMA1_CH3, 138u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, GPDMA1_CH4, 138u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, GPDMA1_CH5, 138u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, GPDMA1_CH6, 138u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, GPDMA1_CH7, 138u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, GPDMA1_CH8, 138u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, GPDMA1_CH9, 138u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, GPDMA1_CH10, 138u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, GPDMA1_CH11, 138u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, GPDMA1_CH12, 138u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, GPDMA1_CH13, 138u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, GPDMA1_CH14, 138u8, {});
dma_trait_impl!(crate::ucpd::TxDma, UCPD1, GPDMA1_CH15, 138u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, GPDMA1_CH0, 139u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, GPDMA1_CH1, 139u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, GPDMA1_CH2, 139u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, GPDMA1_CH3, 139u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, GPDMA1_CH4, 139u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, GPDMA1_CH5, 139u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, GPDMA1_CH6, 139u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, GPDMA1_CH7, 139u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, GPDMA1_CH8, 139u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, GPDMA1_CH9, 139u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, GPDMA1_CH10, 139u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, GPDMA1_CH11, 139u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, GPDMA1_CH12, 139u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, GPDMA1_CH13, 139u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, GPDMA1_CH14, 139u8, {});
dma_trait_impl!(crate::ucpd::RxDma, UCPD1, GPDMA1_CH15, 139u8, {});
impl core::ops::Div<crate::pac::rcc::vals::Adcpre> for crate::time::Hertz {
    type Output = crate::time::Hertz;
    fn div(self, rhs: crate::pac::rcc::vals::Adcpre) -> Self::Output {
        match rhs {
            crate::pac::rcc::vals::Adcpre::DIV1 => self * 1u32 / 1u32,
            crate::pac::rcc::vals::Adcpre::DIV2 => self * 1u32 / 2u32,
            crate::pac::rcc::vals::Adcpre::DIV3 => self * 1u32 / 3u32,
            crate::pac::rcc::vals::Adcpre::DIV4 => self * 1u32 / 4u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl core::ops::Mul<crate::pac::rcc::vals::Adcpre> for crate::time::Hertz {
    type Output = crate::time::Hertz;
    fn mul(self, rhs: crate::pac::rcc::vals::Adcpre) -> Self::Output {
        match rhs {
            crate::pac::rcc::vals::Adcpre::DIV1 => self * 1u32 / 1u32,
            crate::pac::rcc::vals::Adcpre::DIV2 => self * 2u32 / 1u32,
            crate::pac::rcc::vals::Adcpre::DIV3 => self * 3u32 / 1u32,
            crate::pac::rcc::vals::Adcpre::DIV4 => self * 4u32 / 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl core::ops::Div<crate::pac::rcc::vals::Ethptpdiv> for crate::time::Hertz {
    type Output = crate::time::Hertz;
    fn div(self, rhs: crate::pac::rcc::vals::Ethptpdiv) -> Self::Output {
        match rhs {
            crate::pac::rcc::vals::Ethptpdiv::DIV1 => self * 1u32 / 1u32,
            crate::pac::rcc::vals::Ethptpdiv::DIV2 => self * 1u32 / 2u32,
            crate::pac::rcc::vals::Ethptpdiv::DIV3 => self * 1u32 / 3u32,
            crate::pac::rcc::vals::Ethptpdiv::DIV4 => self * 1u32 / 4u32,
            crate::pac::rcc::vals::Ethptpdiv::DIV16 => self * 1u32 / 16u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl core::ops::Mul<crate::pac::rcc::vals::Ethptpdiv> for crate::time::Hertz {
    type Output = crate::time::Hertz;
    fn mul(self, rhs: crate::pac::rcc::vals::Ethptpdiv) -> Self::Output {
        match rhs {
            crate::pac::rcc::vals::Ethptpdiv::DIV1 => self * 1u32 / 1u32,
            crate::pac::rcc::vals::Ethptpdiv::DIV2 => self * 2u32 / 1u32,
            crate::pac::rcc::vals::Ethptpdiv::DIV3 => self * 3u32 / 1u32,
            crate::pac::rcc::vals::Ethptpdiv::DIV4 => self * 4u32 / 1u32,
            crate::pac::rcc::vals::Ethptpdiv::DIV16 => self * 16u32 / 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl core::ops::Div<crate::pac::rcc::vals::Hpre> for crate::time::Hertz {
    type Output = crate::time::Hertz;
    fn div(self, rhs: crate::pac::rcc::vals::Hpre) -> Self::Output {
        match rhs {
            crate::pac::rcc::vals::Hpre::DIV1 => self * 1u32 / 1u32,
            crate::pac::rcc::vals::Hpre::DIV2 => self * 1u32 / 2u32,
            crate::pac::rcc::vals::Hpre::DIV4 => self * 1u32 / 4u32,
            crate::pac::rcc::vals::Hpre::DIV8 => self * 1u32 / 8u32,
            crate::pac::rcc::vals::Hpre::DIV16 => self * 1u32 / 16u32,
            crate::pac::rcc::vals::Hpre::DIV32 => self * 1u32 / 32u32,
            crate::pac::rcc::vals::Hpre::DIV64 => self * 1u32 / 64u32,
            crate::pac::rcc::vals::Hpre::DIV128 => self * 1u32 / 128u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl core::ops::Mul<crate::pac::rcc::vals::Hpre> for crate::time::Hertz {
    type Output = crate::time::Hertz;
    fn mul(self, rhs: crate::pac::rcc::vals::Hpre) -> Self::Output {
        match rhs {
            crate::pac::rcc::vals::Hpre::DIV1 => self * 1u32 / 1u32,
            crate::pac::rcc::vals::Hpre::DIV2 => self * 2u32 / 1u32,
            crate::pac::rcc::vals::Hpre::DIV4 => self * 4u32 / 1u32,
            crate::pac::rcc::vals::Hpre::DIV8 => self * 8u32 / 1u32,
            crate::pac::rcc::vals::Hpre::DIV16 => self * 16u32 / 1u32,
            crate::pac::rcc::vals::Hpre::DIV32 => self * 32u32 / 1u32,
            crate::pac::rcc::vals::Hpre::DIV64 => self * 64u32 / 1u32,
            crate::pac::rcc::vals::Hpre::DIV128 => self * 128u32 / 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl core::ops::Div<crate::pac::rcc::vals::Hsecssbpre> for crate::time::Hertz {
    type Output = crate::time::Hertz;
    fn div(self, rhs: crate::pac::rcc::vals::Hsecssbpre) -> Self::Output {
        match rhs {
            crate::pac::rcc::vals::Hsecssbpre::DIV1 => self * 1u32 / 1u32,
            crate::pac::rcc::vals::Hsecssbpre::DIV2 => self * 1u32 / 2u32,
            crate::pac::rcc::vals::Hsecssbpre::DIV3 => self * 1u32 / 3u32,
            crate::pac::rcc::vals::Hsecssbpre::DIV4 => self * 1u32 / 4u32,
            crate::pac::rcc::vals::Hsecssbpre::DIV15 => self * 1u32 / 15u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl core::ops::Mul<crate::pac::rcc::vals::Hsecssbpre> for crate::time::Hertz {
    type Output = crate::time::Hertz;
    fn mul(self, rhs: crate::pac::rcc::vals::Hsecssbpre) -> Self::Output {
        match rhs {
            crate::pac::rcc::vals::Hsecssbpre::DIV1 => self * 1u32 / 1u32,
            crate::pac::rcc::vals::Hsecssbpre::DIV2 => self * 2u32 / 1u32,
            crate::pac::rcc::vals::Hsecssbpre::DIV3 => self * 3u32 / 1u32,
            crate::pac::rcc::vals::Hsecssbpre::DIV4 => self * 4u32 / 1u32,
            crate::pac::rcc::vals::Hsecssbpre::DIV15 => self * 15u32 / 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl core::ops::Div<crate::pac::rcc::vals::Hsidiv> for crate::time::Hertz {
    type Output = crate::time::Hertz;
    fn div(self, rhs: crate::pac::rcc::vals::Hsidiv) -> Self::Output {
        match rhs {
            crate::pac::rcc::vals::Hsidiv::DIV1 => self * 1u32 / 1u32,
            crate::pac::rcc::vals::Hsidiv::DIV2 => self * 1u32 / 2u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl core::ops::Mul<crate::pac::rcc::vals::Hsidiv> for crate::time::Hertz {
    type Output = crate::time::Hertz;
    fn mul(self, rhs: crate::pac::rcc::vals::Hsidiv) -> Self::Output {
        match rhs {
            crate::pac::rcc::vals::Hsidiv::DIV1 => self * 1u32 / 1u32,
            crate::pac::rcc::vals::Hsidiv::DIV2 => self * 2u32 / 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl core::ops::Div<crate::pac::rcc::vals::Mcopre> for crate::time::Hertz {
    type Output = crate::time::Hertz;
    fn div(self, rhs: crate::pac::rcc::vals::Mcopre) -> Self::Output {
        match rhs {
            crate::pac::rcc::vals::Mcopre::DIV1 => self * 1u32 / 1u32,
            crate::pac::rcc::vals::Mcopre::DIV2 => self * 1u32 / 2u32,
            crate::pac::rcc::vals::Mcopre::DIV3 => self * 1u32 / 3u32,
            crate::pac::rcc::vals::Mcopre::DIV4 => self * 1u32 / 4u32,
            crate::pac::rcc::vals::Mcopre::DIV16 => self * 1u32 / 16u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl core::ops::Mul<crate::pac::rcc::vals::Mcopre> for crate::time::Hertz {
    type Output = crate::time::Hertz;
    fn mul(self, rhs: crate::pac::rcc::vals::Mcopre) -> Self::Output {
        match rhs {
            crate::pac::rcc::vals::Mcopre::DIV1 => self * 1u32 / 1u32,
            crate::pac::rcc::vals::Mcopre::DIV2 => self * 2u32 / 1u32,
            crate::pac::rcc::vals::Mcopre::DIV3 => self * 3u32 / 1u32,
            crate::pac::rcc::vals::Mcopre::DIV4 => self * 4u32 / 1u32,
            crate::pac::rcc::vals::Mcopre::DIV16 => self * 16u32 / 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl core::ops::Div<crate::pac::rcc::vals::Pllpdiv> for crate::time::Hertz {
    type Output = crate::time::Hertz;
    fn div(self, rhs: crate::pac::rcc::vals::Pllpdiv) -> Self::Output {
        match rhs {
            crate::pac::rcc::vals::Pllpdiv::DIV1 => self * 1u32 / 1u32,
            crate::pac::rcc::vals::Pllpdiv::DIV7 => self * 1u32 / 7u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl core::ops::Mul<crate::pac::rcc::vals::Pllpdiv> for crate::time::Hertz {
    type Output = crate::time::Hertz;
    fn mul(self, rhs: crate::pac::rcc::vals::Pllpdiv) -> Self::Output {
        match rhs {
            crate::pac::rcc::vals::Pllpdiv::DIV1 => self * 1u32 / 1u32,
            crate::pac::rcc::vals::Pllpdiv::DIV7 => self * 7u32 / 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl core::ops::Div<crate::pac::rcc::vals::Ppre> for crate::time::Hertz {
    type Output = crate::time::Hertz;
    fn div(self, rhs: crate::pac::rcc::vals::Ppre) -> Self::Output {
        match rhs {
            crate::pac::rcc::vals::Ppre::DIV1 => self * 1u32 / 1u32,
            crate::pac::rcc::vals::Ppre::DIV2 => self * 1u32 / 2u32,
            crate::pac::rcc::vals::Ppre::DIV4 => self * 1u32 / 4u32,
            crate::pac::rcc::vals::Ppre::DIV8 => self * 1u32 / 8u32,
            crate::pac::rcc::vals::Ppre::DIV16 => self * 1u32 / 16u32,
            crate::pac::rcc::vals::Ppre::DIV32 => self * 1u32 / 32u32,
            crate::pac::rcc::vals::Ppre::DIV64 => self * 1u32 / 64u32,
            crate::pac::rcc::vals::Ppre::DIV128 => self * 1u32 / 128u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl core::ops::Mul<crate::pac::rcc::vals::Ppre> for crate::time::Hertz {
    type Output = crate::time::Hertz;
    fn mul(self, rhs: crate::pac::rcc::vals::Ppre) -> Self::Output {
        match rhs {
            crate::pac::rcc::vals::Ppre::DIV1 => self * 1u32 / 1u32,
            crate::pac::rcc::vals::Ppre::DIV2 => self * 2u32 / 1u32,
            crate::pac::rcc::vals::Ppre::DIV4 => self * 4u32 / 1u32,
            crate::pac::rcc::vals::Ppre::DIV8 => self * 8u32 / 1u32,
            crate::pac::rcc::vals::Ppre::DIV16 => self * 16u32 / 1u32,
            crate::pac::rcc::vals::Ppre::DIV32 => self * 32u32 / 1u32,
            crate::pac::rcc::vals::Ppre::DIV64 => self * 64u32 / 1u32,
            crate::pac::rcc::vals::Ppre::DIV128 => self * 128u32 / 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl core::ops::Div<crate::pac::rcc::vals::Rtcpre> for crate::time::Hertz {
    type Output = crate::time::Hertz;
    fn div(self, rhs: crate::pac::rcc::vals::Rtcpre) -> Self::Output {
        match rhs {
            crate::pac::rcc::vals::Rtcpre::DIV1 => self * 1u32 / 1u32,
            crate::pac::rcc::vals::Rtcpre::DIV2 => self * 1u32 / 2u32,
            crate::pac::rcc::vals::Rtcpre::DIV3 => self * 1u32 / 3u32,
            crate::pac::rcc::vals::Rtcpre::DIV4 => self * 1u32 / 4u32,
            crate::pac::rcc::vals::Rtcpre::DIV64 => self * 1u32 / 64u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
impl core::ops::Mul<crate::pac::rcc::vals::Rtcpre> for crate::time::Hertz {
    type Output = crate::time::Hertz;
    fn mul(self, rhs: crate::pac::rcc::vals::Rtcpre) -> Self::Output {
        match rhs {
            crate::pac::rcc::vals::Rtcpre::DIV1 => self * 1u32 / 1u32,
            crate::pac::rcc::vals::Rtcpre::DIV2 => self * 2u32 / 1u32,
            crate::pac::rcc::vals::Rtcpre::DIV3 => self * 3u32 / 1u32,
            crate::pac::rcc::vals::Rtcpre::DIV4 => self * 4u32 / 1u32,
            crate::pac::rcc::vals::Rtcpre::DIV64 => self * 64u32 / 1u32,
            #[allow(unreachable_patterns)]
            _ => unreachable!(),
        }
    }
}
#[allow(non_camel_case_types)]
pub mod peripheral_interrupts {
    pub mod ADC1 {
        pub type GLOBAL = crate::interrupt::typelevel::ADC1_2;
    }
    pub mod ADC12_COMMON {}
    pub mod ADC2 {
        pub type GLOBAL = crate::interrupt::typelevel::ADC1_2;
    }
    pub mod ADF1 {
        pub type FLT0 = crate::interrupt::typelevel::ADF1_FLT0;
    }
    pub mod BSEC {}
    pub mod CACHEAXI {}
    pub mod CRC {}
    pub mod CRYP {
        pub type GLOBAL = crate::interrupt::typelevel::CRYP;
    }
    pub mod CSI {}
    pub mod DBGMCU {}
    pub mod DCMI {
        pub type GLOBAL = crate::interrupt::typelevel::DCMI_PSSI;
    }
    pub mod DCMIPP {
        pub type CSI = crate::interrupt::typelevel::CSI;
        pub type GLOBAL = crate::interrupt::typelevel::DCMIPP;
    }
    pub mod DMA2D {
        pub type GLOBAL = crate::interrupt::typelevel::DMA2D;
    }
    pub mod DTS {}
    pub mod ETH1 {
        pub type GLOBAL = crate::interrupt::typelevel::ETH1;
        pub type WKUP = crate::interrupt::typelevel::ETH1;
    }
    pub mod EXTI {
        pub type EXTI0 = crate::interrupt::typelevel::EXTI0;
        pub type EXTI1 = crate::interrupt::typelevel::EXTI1;
        pub type EXTI10 = crate::interrupt::typelevel::EXTI10;
        pub type EXTI11 = crate::interrupt::typelevel::EXTI11;
        pub type EXTI12 = crate::interrupt::typelevel::EXTI12;
        pub type EXTI13 = crate::interrupt::typelevel::EXTI13;
        pub type EXTI14 = crate::interrupt::typelevel::EXTI14;
        pub type EXTI15 = crate::interrupt::typelevel::EXTI15;
        pub type EXTI2 = crate::interrupt::typelevel::EXTI2;
        pub type EXTI3 = crate::interrupt::typelevel::EXTI3;
        pub type EXTI4 = crate::interrupt::typelevel::EXTI4;
        pub type EXTI5 = crate::interrupt::typelevel::EXTI5;
        pub type EXTI6 = crate::interrupt::typelevel::EXTI6;
        pub type EXTI7 = crate::interrupt::typelevel::EXTI7;
        pub type EXTI8 = crate::interrupt::typelevel::EXTI8;
        pub type EXTI9 = crate::interrupt::typelevel::EXTI9;
    }
    pub mod FDCAN1 {
        pub type IT0 = crate::interrupt::typelevel::FDCAN1_IT0;
        pub type IT1 = crate::interrupt::typelevel::FDCAN1_IT1;
    }
    pub mod FDCAN2 {
        pub type IT0 = crate::interrupt::typelevel::FDCAN2_IT0;
        pub type IT1 = crate::interrupt::typelevel::FDCAN2_IT1;
    }
    pub mod FDCAN3 {
        pub type IT0 = crate::interrupt::typelevel::FDCAN3_IT0;
        pub type IT1 = crate::interrupt::typelevel::FDCAN3_IT1;
    }
    pub mod FDCANRAM1 {}
    pub mod FDCANRAM2 {}
    pub mod FDCANRAM3 {}
    pub mod FMC {
        pub type GLOBAL = crate::interrupt::typelevel::FMC;
    }
    pub mod GFXMMU {
        pub type GLOBAL = crate::interrupt::typelevel::GFXMMU;
    }
    pub mod GFXTIM {
        pub type GLOBAL = crate::interrupt::typelevel::GFXTIM;
    }
    pub mod GPDMA1 {
        pub type CH0 = crate::interrupt::typelevel::GPDMA1_CHANNEL0;
        pub type CH1 = crate::interrupt::typelevel::GPDMA1_CHANNEL1;
        pub type CH10 = crate::interrupt::typelevel::GPDMA1_CHANNEL10;
        pub type CH11 = crate::interrupt::typelevel::GPDMA1_CHANNEL11;
        pub type CH12 = crate::interrupt::typelevel::GPDMA1_CHANNEL12;
        pub type CH13 = crate::interrupt::typelevel::GPDMA1_CHANNEL13;
        pub type CH14 = crate::interrupt::typelevel::GPDMA1_CHANNEL14;
        pub type CH15 = crate::interrupt::typelevel::GPDMA1_CHANNEL15;
        pub type CH2 = crate::interrupt::typelevel::GPDMA1_CHANNEL2;
        pub type CH3 = crate::interrupt::typelevel::GPDMA1_CHANNEL3;
        pub type CH4 = crate::interrupt::typelevel::GPDMA1_CHANNEL4;
        pub type CH5 = crate::interrupt::typelevel::GPDMA1_CHANNEL5;
        pub type CH6 = crate::interrupt::typelevel::GPDMA1_CHANNEL6;
        pub type CH7 = crate::interrupt::typelevel::GPDMA1_CHANNEL7;
        pub type CH8 = crate::interrupt::typelevel::GPDMA1_CHANNEL8;
        pub type CH9 = crate::interrupt::typelevel::GPDMA1_CHANNEL9;
    }
    pub mod GPIOA {}
    pub mod GPIOB {}
    pub mod GPIOC {}
    pub mod GPIOD {}
    pub mod GPIOE {}
    pub mod GPIOF {}
    pub mod GPIOG {}
    pub mod GPIOH {}
    pub mod GPION {}
    pub mod GPIOO {}
    pub mod GPIOP {}
    pub mod GPIOQ {}
    pub mod GPU2D {
        pub type ER = crate::interrupt::typelevel::GPU2D_ER;
    }
    pub mod HASH {
        pub type GLOBAL = crate::interrupt::typelevel::HASH;
    }
    pub mod HPDMA1 {
        pub type CH0 = crate::interrupt::typelevel::HPDMA1_CHANNEL0;
        pub type CH1 = crate::interrupt::typelevel::HPDMA1_CHANNEL1;
        pub type CH10 = crate::interrupt::typelevel::HPDMA1_CHANNEL10;
        pub type CH11 = crate::interrupt::typelevel::HPDMA1_CHANNEL11;
        pub type CH12 = crate::interrupt::typelevel::HPDMA1_CHANNEL12;
        pub type CH13 = crate::interrupt::typelevel::HPDMA1_CHANNEL13;
        pub type CH14 = crate::interrupt::typelevel::HPDMA1_CHANNEL14;
        pub type CH15 = crate::interrupt::typelevel::HPDMA1_CHANNEL15;
        pub type CH2 = crate::interrupt::typelevel::HPDMA1_CHANNEL2;
        pub type CH3 = crate::interrupt::typelevel::HPDMA1_CHANNEL3;
        pub type CH4 = crate::interrupt::typelevel::HPDMA1_CHANNEL4;
        pub type CH5 = crate::interrupt::typelevel::HPDMA1_CHANNEL5;
        pub type CH6 = crate::interrupt::typelevel::HPDMA1_CHANNEL6;
        pub type CH7 = crate::interrupt::typelevel::HPDMA1_CHANNEL7;
        pub type CH8 = crate::interrupt::typelevel::HPDMA1_CHANNEL8;
        pub type CH9 = crate::interrupt::typelevel::HPDMA1_CHANNEL9;
    }
    pub mod I2C1 {
        pub type ER = crate::interrupt::typelevel::I2C1_ER;
        pub type EV = crate::interrupt::typelevel::I2C1_EV;
    }
    pub mod I2C2 {
        pub type ER = crate::interrupt::typelevel::I2C2_ER;
        pub type EV = crate::interrupt::typelevel::I2C2_EV;
    }
    pub mod I2C3 {
        pub type ER = crate::interrupt::typelevel::I2C3_ER;
        pub type EV = crate::interrupt::typelevel::I2C3_EV;
    }
    pub mod I2C4 {
        pub type ER = crate::interrupt::typelevel::I2C4_ER;
        pub type EV = crate::interrupt::typelevel::I2C4_EV;
    }
    pub mod I3C1 {
        pub type ER = crate::interrupt::typelevel::I3C1_ER;
        pub type EV = crate::interrupt::typelevel::I3C1_EV;
    }
    pub mod I3C2 {
        pub type ER = crate::interrupt::typelevel::I3C2_ER;
        pub type EV = crate::interrupt::typelevel::I3C2_EV;
    }
    pub mod ICACHE {
        pub type GLOBAL = crate::interrupt::typelevel::ICACHE;
    }
    pub mod IWDG {
        pub type GLOBAL = crate::interrupt::typelevel::IWDG;
    }
    pub mod JPEG {
        pub type GLOBAL = crate::interrupt::typelevel::JPEG;
    }
    pub mod LPTIM1 {
        pub type GLOBAL = crate::interrupt::typelevel::LPTIM1;
    }
    pub mod LPTIM2 {
        pub type GLOBAL = crate::interrupt::typelevel::LPTIM2;
    }
    pub mod LPTIM3 {
        pub type GLOBAL = crate::interrupt::typelevel::LPTIM3;
    }
    pub mod LPTIM4 {
        pub type GLOBAL = crate::interrupt::typelevel::LPTIM4;
    }
    pub mod LPTIM5 {
        pub type GLOBAL = crate::interrupt::typelevel::LPTIM5;
    }
    pub mod LPUART1 {
        pub type GLOBAL = crate::interrupt::typelevel::LPUART1;
    }
    pub mod LTDC {
        pub type ERR = crate::interrupt::typelevel::LTDC_LO_ERR;
        pub type LO = crate::interrupt::typelevel::LTDC_LO;
    }
    pub mod MCE1 {
        pub type GLOBAL = crate::interrupt::typelevel::MCE1;
    }
    pub mod MCE2 {
        pub type GLOBAL = crate::interrupt::typelevel::MCE2;
    }
    pub mod MCE3 {
        pub type GLOBAL = crate::interrupt::typelevel::MCE3;
    }
    pub mod MCE4 {
        pub type GLOBAL = crate::interrupt::typelevel::MCE4;
    }
    pub mod MDF1 {
        pub type FLT0 = crate::interrupt::typelevel::MDF1_FLT0;
        pub type FLT1 = crate::interrupt::typelevel::MDF1_FLT1;
        pub type FLT2 = crate::interrupt::typelevel::MDF1_FLT2;
        pub type FLT3 = crate::interrupt::typelevel::MDF1_FLT3;
        pub type FLT4 = crate::interrupt::typelevel::MDF1_FLT4;
        pub type FLT5 = crate::interrupt::typelevel::MDF1_FLT5;
    }
    pub mod MDIOS {
        pub type GLOBAL = crate::interrupt::typelevel::MDIOS;
        pub type WKUP = crate::interrupt::typelevel::MDIOS;
    }
    pub mod PKA {
        pub type GLOBAL = crate::interrupt::typelevel::PKA;
    }
    pub mod PSSI {
        pub type GLOBAL = crate::interrupt::typelevel::DCMI_PSSI;
    }
    pub mod PWR {}
    pub mod RAMCFG {
        pub type BKP = crate::interrupt::typelevel::BKP_ECC;
        pub type ECC = crate::interrupt::typelevel::BKP_ECC;
    }
    pub mod RCC {
        pub type GLOBAL = crate::interrupt::typelevel::RCC;
    }
    pub mod RNG {
        pub type GLOBAL = crate::interrupt::typelevel::RNG;
    }
    pub mod RTC {
        pub type ALARM = crate::interrupt::typelevel::RTC;
        pub type SSRU = crate::interrupt::typelevel::RTC;
        pub type STAMP = crate::interrupt::typelevel::RTC;
        pub type TAMP = crate::interrupt::typelevel::RTC;
        pub type WKUP = crate::interrupt::typelevel::RTC;
    }
    pub mod SAES {
        pub type GLOBAL = crate::interrupt::typelevel::SAES;
    }
    pub mod SAI1 {
        pub type A = crate::interrupt::typelevel::SAI1_A;
        pub type B = crate::interrupt::typelevel::SAI1_B;
    }
    pub mod SAI2 {
        pub type A = crate::interrupt::typelevel::SAI2_A;
        pub type B = crate::interrupt::typelevel::SAI2_B;
    }
    pub mod SDMMC1 {
        pub type GLOBAL = crate::interrupt::typelevel::SDMMC1;
    }
    pub mod SDMMC2 {
        pub type GLOBAL = crate::interrupt::typelevel::SDMMC2;
    }
    pub mod SPDIFRX1 {}
    pub mod SPI1 {
        pub type GLOBAL = crate::interrupt::typelevel::SPI1;
    }
    pub mod SPI2 {
        pub type GLOBAL = crate::interrupt::typelevel::SPI2;
    }
    pub mod SPI3 {
        pub type GLOBAL = crate::interrupt::typelevel::SPI3;
    }
    pub mod SPI4 {
        pub type GLOBAL = crate::interrupt::typelevel::SPI4;
    }
    pub mod SPI5 {
        pub type GLOBAL = crate::interrupt::typelevel::SPI5;
    }
    pub mod SPI6 {
        pub type GLOBAL = crate::interrupt::typelevel::SPI6;
    }
    pub mod SYSCFG {}
    pub mod TAMP {
        pub type GLOBAL = crate::interrupt::typelevel::TAMP;
    }
    pub mod TIM1 {
        pub type BRK = crate::interrupt::typelevel::TIM1_BRK;
        pub type CC = crate::interrupt::typelevel::TIM1_CC;
        pub type COM = crate::interrupt::typelevel::TIM1_TRG_COM;
        pub type TRG = crate::interrupt::typelevel::TIM1_TRG_COM;
        pub type UP = crate::interrupt::typelevel::TIM1_UP;
    }
    pub mod TIM10 {
        pub type BRK = crate::interrupt::typelevel::TIM10;
        pub type CC = crate::interrupt::typelevel::TIM10;
        pub type COM = crate::interrupt::typelevel::TIM10;
        pub type TRG = crate::interrupt::typelevel::TIM10;
        pub type UP = crate::interrupt::typelevel::TIM10;
    }
    pub mod TIM11 {
        pub type BRK = crate::interrupt::typelevel::TIM11;
        pub type CC = crate::interrupt::typelevel::TIM11;
        pub type COM = crate::interrupt::typelevel::TIM11;
        pub type TRG = crate::interrupt::typelevel::TIM11;
        pub type UP = crate::interrupt::typelevel::TIM11;
    }
    pub mod TIM12 {
        pub type BRK = crate::interrupt::typelevel::TIM12;
        pub type CC = crate::interrupt::typelevel::TIM12;
        pub type COM = crate::interrupt::typelevel::TIM12;
        pub type TRG = crate::interrupt::typelevel::TIM12;
        pub type UP = crate::interrupt::typelevel::TIM12;
    }
    pub mod TIM13 {
        pub type BRK = crate::interrupt::typelevel::TIM13;
        pub type CC = crate::interrupt::typelevel::TIM13;
        pub type COM = crate::interrupt::typelevel::TIM13;
        pub type TRG = crate::interrupt::typelevel::TIM13;
        pub type UP = crate::interrupt::typelevel::TIM13;
    }
    pub mod TIM14 {
        pub type BRK = crate::interrupt::typelevel::TIM14;
        pub type CC = crate::interrupt::typelevel::TIM14;
        pub type COM = crate::interrupt::typelevel::TIM14;
        pub type TRG = crate::interrupt::typelevel::TIM14;
        pub type UP = crate::interrupt::typelevel::TIM14;
    }
    pub mod TIM15 {
        pub type BRK = crate::interrupt::typelevel::TIM15;
        pub type CC = crate::interrupt::typelevel::TIM15;
        pub type COM = crate::interrupt::typelevel::TIM15;
        pub type TRG = crate::interrupt::typelevel::TIM15;
        pub type UP = crate::interrupt::typelevel::TIM15;
    }
    pub mod TIM16 {
        pub type BRK = crate::interrupt::typelevel::TIM16;
        pub type CC = crate::interrupt::typelevel::TIM16;
        pub type COM = crate::interrupt::typelevel::TIM16;
        pub type TRG = crate::interrupt::typelevel::TIM16;
        pub type UP = crate::interrupt::typelevel::TIM16;
    }
    pub mod TIM17 {
        pub type BRK = crate::interrupt::typelevel::TIM17;
        pub type CC = crate::interrupt::typelevel::TIM17;
        pub type COM = crate::interrupt::typelevel::TIM17;
        pub type TRG = crate::interrupt::typelevel::TIM17;
        pub type UP = crate::interrupt::typelevel::TIM17;
    }
    pub mod TIM18 {
        pub type BRK = crate::interrupt::typelevel::TIM18;
        pub type CC = crate::interrupt::typelevel::TIM18;
        pub type COM = crate::interrupt::typelevel::TIM18;
        pub type TRG = crate::interrupt::typelevel::TIM18;
        pub type UP = crate::interrupt::typelevel::TIM18;
    }
    pub mod TIM2 {
        pub type BRK = crate::interrupt::typelevel::TIM2;
        pub type CC = crate::interrupt::typelevel::TIM2;
        pub type COM = crate::interrupt::typelevel::TIM2;
        pub type TRG = crate::interrupt::typelevel::TIM2;
        pub type UP = crate::interrupt::typelevel::TIM2;
    }
    pub mod TIM3 {
        pub type BRK = crate::interrupt::typelevel::TIM3;
        pub type CC = crate::interrupt::typelevel::TIM3;
        pub type COM = crate::interrupt::typelevel::TIM3;
        pub type TRG = crate::interrupt::typelevel::TIM3;
        pub type UP = crate::interrupt::typelevel::TIM3;
    }
    pub mod TIM4 {
        pub type BRK = crate::interrupt::typelevel::TIM4;
        pub type CC = crate::interrupt::typelevel::TIM4;
        pub type COM = crate::interrupt::typelevel::TIM4;
        pub type TRG = crate::interrupt::typelevel::TIM4;
        pub type UP = crate::interrupt::typelevel::TIM4;
    }
    pub mod TIM5 {
        pub type BRK = crate::interrupt::typelevel::TIM5;
        pub type CC = crate::interrupt::typelevel::TIM5;
        pub type COM = crate::interrupt::typelevel::TIM5;
        pub type TRG = crate::interrupt::typelevel::TIM5;
        pub type UP = crate::interrupt::typelevel::TIM5;
    }
    pub mod TIM6 {
        pub type BRK = crate::interrupt::typelevel::TIM6;
        pub type CC = crate::interrupt::typelevel::TIM6;
        pub type COM = crate::interrupt::typelevel::TIM6;
        pub type TRG = crate::interrupt::typelevel::TIM6;
        pub type UP = crate::interrupt::typelevel::TIM6;
    }
    pub mod TIM7 {
        pub type BRK = crate::interrupt::typelevel::TIM7;
        pub type CC = crate::interrupt::typelevel::TIM7;
        pub type COM = crate::interrupt::typelevel::TIM7;
        pub type TRG = crate::interrupt::typelevel::TIM7;
        pub type UP = crate::interrupt::typelevel::TIM7;
    }
    pub mod TIM8 {
        pub type BRK = crate::interrupt::typelevel::TIM8_BRK;
        pub type CC = crate::interrupt::typelevel::TIM8_CC;
        pub type COM = crate::interrupt::typelevel::TIM8_TRG_COM;
        pub type TRG = crate::interrupt::typelevel::TIM8_TRG_COM;
        pub type UP = crate::interrupt::typelevel::TIM8_UP;
    }
    pub mod TIM9 {
        pub type BRK = crate::interrupt::typelevel::TIM9;
        pub type CC = crate::interrupt::typelevel::TIM9;
        pub type COM = crate::interrupt::typelevel::TIM9;
        pub type TRG = crate::interrupt::typelevel::TIM9;
        pub type UP = crate::interrupt::typelevel::TIM9;
    }
    pub mod UART4 {
        pub type GLOBAL = crate::interrupt::typelevel::UART4;
    }
    pub mod UART5 {
        pub type GLOBAL = crate::interrupt::typelevel::UART5;
    }
    pub mod UART7 {
        pub type GLOBAL = crate::interrupt::typelevel::UART7;
    }
    pub mod UART8 {
        pub type GLOBAL = crate::interrupt::typelevel::UART8;
    }
    pub mod UART9 {
        pub type GLOBAL = crate::interrupt::typelevel::UART9;
    }
    pub mod UCPD1 {
        pub type GLOBAL = crate::interrupt::typelevel::UCPD1;
    }
    pub mod UID {}
    pub mod USART1 {
        pub type GLOBAL = crate::interrupt::typelevel::USART1;
    }
    pub mod USART10 {
        pub type GLOBAL = crate::interrupt::typelevel::USART10;
    }
    pub mod USART2 {
        pub type GLOBAL = crate::interrupt::typelevel::USART2;
    }
    pub mod USART3 {
        pub type GLOBAL = crate::interrupt::typelevel::USART3;
    }
    pub mod USART6 {
        pub type GLOBAL = crate::interrupt::typelevel::USART6;
    }
    pub mod USB1_OTG_HS {
        pub type EP1_IN = crate::interrupt::typelevel::USB1_OTG_HS;
        pub type EP1_OUT = crate::interrupt::typelevel::USB1_OTG_HS;
        pub type GLOBAL = crate::interrupt::typelevel::USB1_OTG_HS;
        pub type WKUP = crate::interrupt::typelevel::USB1_OTG_HS;
    }
    pub mod USB2_OTG_HS {
        pub type EP1_IN = crate::interrupt::typelevel::USB2_OTG_HS;
        pub type EP1_OUT = crate::interrupt::typelevel::USB2_OTG_HS;
        pub type GLOBAL = crate::interrupt::typelevel::USB2_OTG_HS;
        pub type WKUP = crate::interrupt::typelevel::USB2_OTG_HS;
    }
    pub mod VENC {}
    pub mod VREFBUF {}
    pub mod WWDG {
        pub type GLOBAL = crate::interrupt::typelevel::WWDG;
        pub type RST = crate::interrupt::typelevel::WWDG;
    }
    pub mod XSPI3 {
        pub type GLOBAL = crate::interrupt::typelevel::XSPI3;
    }
    pub mod XSPIM {}
}
dma_channel_impl!(GPDMA1_CH0, 0u8, Stop1);
dma_channel_impl!(GPDMA1_CH1, 1u8, Stop1);
dma_channel_impl!(GPDMA1_CH2, 2u8, Stop1);
dma_channel_impl!(GPDMA1_CH3, 3u8, Stop1);
dma_channel_impl!(GPDMA1_CH4, 4u8, Stop1);
dma_channel_impl!(GPDMA1_CH5, 5u8, Stop1);
dma_channel_impl!(GPDMA1_CH6, 6u8, Stop1);
dma_channel_impl!(GPDMA1_CH7, 7u8, Stop1);
dma_channel_impl!(GPDMA1_CH8, 8u8, Stop1);
dma_channel_impl!(GPDMA1_CH9, 9u8, Stop1);
dma_channel_impl!(GPDMA1_CH10, 10u8, Stop1);
dma_channel_impl!(GPDMA1_CH11, 11u8, Stop1);
dma_channel_impl!(GPDMA1_CH12, 12u8, Stop1);
dma_channel_impl!(GPDMA1_CH13, 13u8, Stop1);
dma_channel_impl!(GPDMA1_CH14, 14u8, Stop1);
dma_channel_impl!(GPDMA1_CH15, 15u8, Stop1);
dma_channel_impl!(HPDMA1_CH0, 16u8, Stop1);
dma_channel_impl!(HPDMA1_CH1, 17u8, Stop1);
dma_channel_impl!(HPDMA1_CH2, 18u8, Stop1);
dma_channel_impl!(HPDMA1_CH3, 19u8, Stop1);
dma_channel_impl!(HPDMA1_CH4, 20u8, Stop1);
dma_channel_impl!(HPDMA1_CH5, 21u8, Stop1);
dma_channel_impl!(HPDMA1_CH6, 22u8, Stop1);
dma_channel_impl!(HPDMA1_CH7, 23u8, Stop1);
dma_channel_impl!(HPDMA1_CH8, 24u8, Stop1);
dma_channel_impl!(HPDMA1_CH9, 25u8, Stop1);
dma_channel_impl!(HPDMA1_CH10, 26u8, Stop1);
dma_channel_impl!(HPDMA1_CH11, 27u8, Stop1);
dma_channel_impl!(HPDMA1_CH12, 28u8, Stop1);
dma_channel_impl!(HPDMA1_CH13, 29u8, Stop1);
dma_channel_impl!(HPDMA1_CH14, 30u8, Stop1);
dma_channel_impl!(HPDMA1_CH15, 31u8, Stop1);
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn GPDMA1_CHANNEL0() {
    <crate::peripherals::GPDMA1_CH0 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn GPDMA1_CHANNEL1() {
    <crate::peripherals::GPDMA1_CH1 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn GPDMA1_CHANNEL10() {
    <crate::peripherals::GPDMA1_CH10 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn GPDMA1_CHANNEL11() {
    <crate::peripherals::GPDMA1_CH11 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn GPDMA1_CHANNEL12() {
    <crate::peripherals::GPDMA1_CH12 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn GPDMA1_CHANNEL13() {
    <crate::peripherals::GPDMA1_CH13 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn GPDMA1_CHANNEL14() {
    <crate::peripherals::GPDMA1_CH14 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn GPDMA1_CHANNEL15() {
    <crate::peripherals::GPDMA1_CH15 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn GPDMA1_CHANNEL2() {
    <crate::peripherals::GPDMA1_CH2 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn GPDMA1_CHANNEL3() {
    <crate::peripherals::GPDMA1_CH3 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn GPDMA1_CHANNEL4() {
    <crate::peripherals::GPDMA1_CH4 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn GPDMA1_CHANNEL5() {
    <crate::peripherals::GPDMA1_CH5 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn GPDMA1_CHANNEL6() {
    <crate::peripherals::GPDMA1_CH6 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn GPDMA1_CHANNEL7() {
    <crate::peripherals::GPDMA1_CH7 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn GPDMA1_CHANNEL8() {
    <crate::peripherals::GPDMA1_CH8 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn GPDMA1_CHANNEL9() {
    <crate::peripherals::GPDMA1_CH9 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn HPDMA1_CHANNEL0() {
    <crate::peripherals::HPDMA1_CH0 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn HPDMA1_CHANNEL1() {
    <crate::peripherals::HPDMA1_CH1 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn HPDMA1_CHANNEL10() {
    <crate::peripherals::HPDMA1_CH10 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn HPDMA1_CHANNEL11() {
    <crate::peripherals::HPDMA1_CH11 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn HPDMA1_CHANNEL12() {
    <crate::peripherals::HPDMA1_CH12 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn HPDMA1_CHANNEL13() {
    <crate::peripherals::HPDMA1_CH13 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn HPDMA1_CHANNEL14() {
    <crate::peripherals::HPDMA1_CH14 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn HPDMA1_CHANNEL15() {
    <crate::peripherals::HPDMA1_CH15 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn HPDMA1_CHANNEL2() {
    <crate::peripherals::HPDMA1_CH2 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn HPDMA1_CHANNEL3() {
    <crate::peripherals::HPDMA1_CH3 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn HPDMA1_CHANNEL4() {
    <crate::peripherals::HPDMA1_CH4 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn HPDMA1_CHANNEL5() {
    <crate::peripherals::HPDMA1_CH5 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn HPDMA1_CHANNEL6() {
    <crate::peripherals::HPDMA1_CH6 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn HPDMA1_CHANNEL7() {
    <crate::peripherals::HPDMA1_CH7 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn HPDMA1_CHANNEL8() {
    <crate::peripherals::HPDMA1_CH8 as crate::dma::ChannelInterrupt>::on_irq();
}
#[cfg(feature = "rt")]
#[crate::interrupt]
unsafe fn HPDMA1_CHANNEL9() {
    <crate::peripherals::HPDMA1_CH9 as crate::dma::ChannelInterrupt>::on_irq();
}
pub(crate) const DMA_CHANNELS: &[crate::dma::ChannelInfo] = &[
    crate::dma::ChannelInfo {
        dma: crate::pac::GPDMA1,
        num: 0usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::GPDMA1,
        num: 1usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::GPDMA1,
        num: 2usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::GPDMA1,
        num: 3usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::GPDMA1,
        num: 4usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::GPDMA1,
        num: 5usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::GPDMA1,
        num: 6usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::GPDMA1,
        num: 7usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::GPDMA1,
        num: 8usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::GPDMA1,
        num: 9usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::GPDMA1,
        num: 10usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::GPDMA1,
        num: 11usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::GPDMA1,
        num: 12usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::GPDMA1,
        num: 13usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::GPDMA1,
        num: 14usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::GPDMA1,
        num: 15usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::HPDMA1,
        num: 0usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::HPDMA1,
        num: 1usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::HPDMA1,
        num: 2usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::HPDMA1,
        num: 3usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::HPDMA1,
        num: 4usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::HPDMA1,
        num: 5usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::HPDMA1,
        num: 6usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::HPDMA1,
        num: 7usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::HPDMA1,
        num: 8usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::HPDMA1,
        num: 9usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::HPDMA1,
        num: 10usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::HPDMA1,
        num: 11usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::HPDMA1,
        num: 12usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::HPDMA1,
        num: 13usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::HPDMA1,
        num: 14usize,
    },
    crate::dma::ChannelInfo {
        dma: crate::pac::HPDMA1,
        num: 15usize,
    },
];
pub fn gpio_block(n: usize) -> crate::pac::gpio::Gpio {
    unsafe { crate::pac::gpio::Gpio::from_ptr((1174536192usize + 1024usize * n) as _) }
}
