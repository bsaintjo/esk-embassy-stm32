#![no_std]
#![no_main]

use defmt::*;
use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_time::{Delay, Timer};
use tm1637_embedded_hal::{Brightness, TM1637Builder};
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(_spawner: Spawner) -> ! {
    let p = embassy_stm32::init(Default::default());
    let dio = Output::new(p.PB9, Level::High, Speed::High);
    let clk = Output::new(p.PB8, Level::High, Speed::High);
    let delay = Delay;
    let builder = TM1637Builder::new(clk, dio, delay).brightness(Brightness::L0);
    let mut tm1637 = builder.build_blocking::<4>();
    tm1637.init().ok();

    loop {
        tm1637
            .options()
            .str("HELLO. ruSt.")
            .scroll()
            .linear()
            .finish()
            .run();
        Timer::after_secs(1).await;
    }
}
