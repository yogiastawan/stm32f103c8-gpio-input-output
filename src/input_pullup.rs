#![no_std]
#![no_main]

use defmt_rtt as _;
use panic_probe as _;

use cortex_m::delay::Delay;
use cortex_m_rt::entry;
use stm32f1xx_hal::{
    flash::FlashExt,
    gpio::GpioExt,
    pac,
    rcc::{Config, RccExt},
    time::Hertz,
};

#[entry]
fn main() -> ! {
    defmt::println!("STM32F103C8 Acess GPIO as Input Pullup");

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

    // Mengakses periferal GPIO Port B
    let mut gpiob = dp.GPIOB.split(&mut clocks);

    let button_pullup = gpiob.pb0.into_pull_up_input(&mut gpiob.crl);

    // tunggu 50 ms
    delay.delay_ms(50);

    loop {
        // Cek jika tombol ditekan maka PB0 akan low
        if button_pullup.is_low() {
            // mengirim pesan ke PC/laptop
            defmt::println!("button_pullup is pressed");
            // tunggu 500ms
            delay.delay_ms(500);
        }
    }
}
