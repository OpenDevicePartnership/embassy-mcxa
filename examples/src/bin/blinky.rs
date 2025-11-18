#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_mcxa as hal;
use embassy_mcxa::bind_interrupts;
use embassy_mcxa_examples::init_led_gpio_clocks;
use embassy_time::Timer;
use hal::gpio::{Level, Output};

// Bind only OS_EVENT for timer interrupts
bind_interrupts!(struct Irqs {
    OS_EVENT => hal::ostimer::time_driver::OsEventHandler;
});

#[used]
#[no_mangle]
static KEEP_OS_EVENT: unsafe extern "C" fn() = OS_EVENT;

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = hal::init(hal::config::Config::default());

    unsafe {
        init_led_gpio_clocks(hal::pac());
    }

    defmt::info!("Blink example");

    // Initialize embassy-time global driver backed by OSTIMER0
    hal::ostimer::time_driver::init(hal::config::Config::default().time_interrupt_priority, 1_000_000);

    let mut led = Output::new(p.P3_18, Level::High);

    loop {
        defmt::info!("Toggle LED");
        led.toggle();
        Timer::after_secs(1).await;
    }
}
