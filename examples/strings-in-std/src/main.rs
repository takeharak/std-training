use bme280::i2c::BME280;
use embedded_graphics::{
    mono_font::{iso_8859_1::FONT_9X15, MonoTextStyleBuilder},
    pixelcolor::BinaryColor,
    prelude::*,
    text::{Baseline, Text},
};
use embedded_hal_bus::i2c::RefCellDevice;
use esp_idf_svc::hal::{
    i2c::{I2cConfig, I2cDriver},
    peripherals::Peripherals,
    prelude::*,
};
use ssd1306::{prelude::*, I2CDisplayInterface, Ssd1306};
use std::cell::RefCell;

fn main() -> Result<(), esp_idf_svc::sys::EspError> {
    // It is necessary to call this function once. Otherwise some patches to the runtime
    // implemented by esp-idf-sys might not link properly. See https://github.com/esp-rs/esp-idf-template/issues/71
    esp_idf_svc::sys::link_patches();

    // Bind the log crate to the ESP Logging facilities
    esp_idf_svc::log::EspLogger::initialize_default();

    let peripherals = Peripherals::take().unwrap();

    // Instanciate the SDA and SCL pins, correct pins.
    let sda = peripherals.pins.gpio10;
    let scl = peripherals.pins.gpio8;

    // Instanciate the i2c peripheral
    let config = I2cConfig::new()
        .baudrate(400.kHz().into())
        .sda_enable_pullup(false)
        .scl_enable_pullup(false);
    let i2c = I2cDriver::new(peripherals.i2c0, sda, scl, &config)?;
    let mut delay = esp_idf_svc::hal::delay::Ets;

    let ref_cell = RefCell::new(i2c);

    let mut bme280 = BME280::new_primary(RefCellDevice::new(&ref_cell));
    bme280.init(&mut delay).unwrap();

    let interface = I2CDisplayInterface::new(RefCellDevice::new(&ref_cell));
    let mut display = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode();
    display.init().unwrap();

    let text_style = MonoTextStyleBuilder::new()
        .font(&FONT_9X15)
        .text_color(BinaryColor::On)
        .build();

    Text::with_baseline("Hello world!", Point::zero(), text_style, Baseline::Top)
        .draw(&mut display)
        .unwrap();

    Text::with_baseline("Hello Rust!", Point::new(0, 16), text_style, Baseline::Top)
        .draw(&mut display)
        .unwrap();

    display.flush().unwrap();
    loop {
        let measurements = bme280.measure(&mut delay).unwrap();

        log::info!(
            "tempreture: {} °C, humidity : {} %, pressure : {} Pa",
            measurements.temperature,
            measurements.humidity,
            measurements.pressure
        );

        // TODO
        // Display temperature in centigrade with one decimal places
        // Display humidity in integer
        // Display pressure in hPa with thousands separator
        // Compute adn display temperature-humidity index 

        std::thread::sleep(std::time::Duration::from_millis(5000));
    }
}
