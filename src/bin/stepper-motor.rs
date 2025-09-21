#![no_std]
#![no_main]

use defmt::*;
use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_time::Timer;
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(_spawner: Spawner) -> ! {
    let p = embassy_stm32::init(Default::default());
    let input_4 = Output::new(p.PC10, Level::Low, Speed::Low);
    let input_3 = Output::new(p.PC11, Level::Low, Speed::Low);
    let input_2 = Output::new(p.PC12, Level::Low, Speed::Low);
    let input_1 = Output::new(p.PD2, Level::Low, Speed::Low);

    let mut outputs = [input_4, input_3, input_2, input_1];
    let mut idx = 0;

    loop {
        info!("Index: {}", idx);
        idx %= 4;
        let pin = &mut outputs[idx];
        pin.set_high();
        Timer::after_millis(15).await;
        pin.set_low();
        idx += 1;
    }
}