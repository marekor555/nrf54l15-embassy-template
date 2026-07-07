#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_nrf::gpio;
use embassy_time::Timer; // delays etc.
use {defmt_rtt as _, panic_probe as _}; // for info! macro
use defmt::{info, warn, debug, println};

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_nrf::init(Default::default()); // init pins
    let mut led = gpio::Output::new(p.P2_00, gpio::Level::High, gpio::OutputDrive::Standard); // led, initialized with high
    let btn = gpio::Input::new(p.P2_07, gpio::Pull::Up); // button

    loop {

        while btn.is_low() {Timer::after_millis(20).await; }
        println!("------"); // print line without formating
        // formatted output
        info!("hehe"); //    [INFO ]
        warn!("nonono"); //  [WARN ]
        debug!("dududu"); // [DEBUG]
        led.set_high();
        Timer::after_millis(300).await;
        led.set_low();
        Timer::after_millis(300).await;
    }
}