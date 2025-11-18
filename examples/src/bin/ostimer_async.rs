#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use {defmt_rtt as _, embassy_mcxa as hal, panic_probe as _};

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let _p = hal::init(hal::config::Config::default());

    defmt::info!("OSTIMER async example starting...");

    loop {
        defmt::info!("tick");
        Timer::after(Duration::from_millis(1000)).await;
    }
}
