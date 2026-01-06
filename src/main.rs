#![no_std]
#![no_main]

use defmt_rtt as _;
use panic_probe as _;

use cortex_m::delay::Delay;
use cortex_m_rt::entry;
use stm32f1xx_hal::{
    flash::FlashExt,
    gpio::{GpioExt, PinState},
    pac,
    rcc::{Config, RccExt},
    time::Hertz,
};

#[entry]
fn main() -> ! {
    defmt::println!("STM32F103C8 Acess GPIO as Output");

    // Mengakses periferal STM32F103C8
    let dp = pac::Peripherals::take().unwrap();

    // Mengakses core peripherals (cortex-M3) STM32F103C8
    let cp = pac::CorePeripherals::take().unwrap();

    // Mengakses periferal FLASH yang akan digunakan untuk menyesuaikan 'wait states' saat konfigurasi Clock.
    let mut flash = dp.FLASH.constrain();

    // Mengakses periferal Reset & Control Clock agar dapat dikonfigurasi
    let rcc = dp.RCC.constrain();

    // membuat konfigurasi Reset & Control clock (RCC)
    let clock_config = Config::default()
        .use_hse(Hertz::MHz(8)) // menggunakan clock external 8MHZ
        .sysclk(Hertz::MHz(72)) //mengatur frekuensi CPU ke 72MHZ
        .hclk(Hertz::MHz(72)); //mengatur frekuensi BUS (jalur akses SRAM dan FLASH) ke 72MHZ

    // mengaplikasikan konfigurasi clock ke rcc dan mmenyesuaikan 'wait states' memori flash
    let mut clocks = rcc.freeze(clock_config, &mut flash.acr);

    // membuat instans delay dengan menggunakan Timer System.
    let mut delay = Delay::new(cp.SYST, clocks.clocks.hclk().to_Hz());

    // Mengakses periferal GPIO Port C
    let mut gpioc = dp.GPIOC.split(&mut clocks);

    // Mengatur GPIOC pin 13 sebagai output push-pull untuk menyalakan dan mematikan LED.
    let mut led = gpioc.pc13.into_open_drain_output(&mut gpioc.crh);
    // .into_open_drain_output_with_state(&mut gpioc.crh, PinState::High);
    // .into_push_pull_output_with_state(&mut gpioc.crh, PinState::High);

    //  Tunggu 5 detik dan lihat kondisi LED on atau off?
    defmt::println!("default value of pin output:");
    defmt::println!("\tlow: {}", led.is_set_low());
    defmt::println!("\thigh: {}", led.is_set_high());
    delay.delay_ms(5000);

    // disini program akan dijalankan secara berulang terus menerus
    loop {
        // mengirim pesan ke PC/laptop
        defmt::println!("LED off");
        // Membuat Led mati
        led.set_high();
        // Delay selama 2 detik
        delay.delay_ms(2000);

        // mengirim pesan ke PC/laptop
        defmt::println!("LED on");
        // Membuat Led menyala
        led.set_low();
        // Delay selama 5 detik
        delay.delay_ms(2000);
    }
}
