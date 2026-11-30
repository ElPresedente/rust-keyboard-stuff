#![no_std]
#![no_main]

#[used]
#[unsafe(link_section = ".boot2")]
static BOOT2: [u8; 256] = rp2040_boot2::BOOT_LOADER_GENERIC_03H;


use hal::clocks::Clock;
use hal::pio::PIOExt;
use smart_leds::{SmartLedsWrite, RGB8};
use ws2812_pio::Ws2812;


use rp2040_hal as hal;
use embedded_hal::digital::InputPin;
use embedded_hal::delay::DelayNs;

#[hal::entry]
fn main() -> ! {
    let mut pac = hal::pac::Peripherals::take().unwrap();

    let mut watchdog = hal::Watchdog::new(pac.WATCHDOG);

    let clocks = hal::clocks::init_clocks_and_plls(
        12_000_000,
        pac.XOSC,
        pac.CLOCKS,
        pac.PLL_SYS,
        pac.PLL_USB,
        &mut pac.RESETS,
        &mut watchdog,
    ).ok().unwrap();

    let sio = hal::Sio::new(pac.SIO);

    let pins = hal::gpio::Pins::new(
        pac.IO_BANK0,
        pac.PADS_BANK0,
        sio.gpio_bank0,
        &mut pac.RESETS,
    );

    let mut button = pins.gpio22.into_pull_up_input();

    let mut timer = hal::Timer::new(
        pac.TIMER,
        &mut pac.RESETS,
        &clocks,
    );

    let (mut pio, sm0, _, _, _) =
        pac.PIO0.split(&mut pac.RESETS);

    let mut leds = Ws2812::new(
        pins.gpio10.into_function::<hal::gpio::FunctionPio0>(),
        &mut pio,
        sm0,
        clocks.peripheral_clock.freq(),
        timer.count_down(),
    );

timer.delay_ms(100);

    let mut button_state = false;

loop {
    if button.is_low().unwrap() && !button_state {
        leds.write([RGB8 { r: 32, g: 0, b: 0 }; 23]).unwrap();
        button_state = true;
    }
    else if button.is_high().unwrap() && button_state{
        leds.write([RGB8 { r: 0, g: 0, b: 0 }; 23]).unwrap();
        button_state = false;
    }
}
}

use core::panic::PanicInfo;

#[panic_handler]
fn panic_handler( _t: &PanicInfo ) -> ! {
    loop{}
}