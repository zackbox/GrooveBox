// Blink the green LED (LD1) on the NUCLEO-H753ZI once per second.

// There is no operating system, so the Rust standard library is not available.
#![no_std]
// We do not use the normal "main" entry point. cortex-m-rt provides its own.
#![no_main]

// Marks the function where the program starts.
use cortex_m_rt::entry;
// If the program panics, halt the processor. The "as _" means we only need
// the crate to be linked in, we never call it by name.
use panic_halt as _;
// "pac" gives raw access to the chip's peripherals.
// "prelude" brings in helper methods such as .constrain() and .MHz().
use stm32h7xx_hal::{pac, prelude::*};

#[entry]
fn main() -> ! {
    // "-> !" means this function never returns. Firmware runs forever.

    // Take ownership of the processor core peripherals (for example the SysTick timer).
    // take() works only once, which stops two parts of the code from
    // controlling the same hardware by accident.
    let cp = cortex_m::Peripherals::take().unwrap();
    // Take ownership of the chip peripherals (GPIO ports, timers, and so on).
    let dp = pac::Peripherals::take().unwrap();

    // Power setup. This board feeds the processor core through its internal
    // regulator (LDO), which is the default the library selects here.
    let pwr = dp.PWR.constrain();
    let pwrcfg = pwr.freeze();

    // Clock setup. Run the system clock at 64 MHz from the chip's internal
    // oscillator. freeze() locks the settings so they cannot change later.
    let rcc = dp.RCC.constrain();
    let ccdr = rcc.sys_ck(64.MHz()).freeze(pwrcfg, &dp.SYSCFG);

    // Switch on GPIO port B and split it into individual pins.
    let gpiob = dp.GPIOB.split(ccdr.peripheral.GPIOB);
    // LD1 (green) is wired to pin PB0. Configure that pin as an output.
    let mut led = gpiob.pb0.into_push_pull_output();

    // Build a delay helper from the SysTick timer, using the clock speeds above.
    let mut delay = cp.SYST.delay(ccdr.clocks);

    // Main loop: runs until power is removed.
    loop {
        // Drive the pin to 3.3 V: LED on.
        led.set_high();
        // Wait 500 milliseconds.
        delay.delay_ms(500_u16);
        // Drive the pin to 0 V: LED off.
        led.set_low();
        delay.delay_ms(500_u16);
    }
}
