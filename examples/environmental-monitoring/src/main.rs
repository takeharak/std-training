use bme280::i2c::BME280;
use esp_idf_svc::hal::{
    i2c::{I2cConfig, I2cDriver},
    peripherals::Peripherals,
    prelude::*,
};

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

    let mut bme280 = BME280::new_primary(i2c);
    bme280.init(&mut delay).unwrap();

    loop {
        let measurements = bme280.measure(&mut delay).unwrap();

        log::info!(
            "tempreture: {} °C, humidity : {} %, pressure : {} Pa",
            measurements.temperature,
            measurements.humidity,
            measurements.pressure
        );

        std::thread::sleep(std::time::Duration::from_millis(5000));
    }
}
