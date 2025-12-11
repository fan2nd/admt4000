#![no_std]

use embedded_hal::spi::SpiDevice;

pub struct Admt4000<T> {
    spi: T,
}
impl<T: SpiDevice> Admt4000<T> {
    const CRC_MASK: u8 = 0x1f;
    pub fn new(spi_device: T) -> Self {
        Self { spi: spi_device }
    }
    fn calc_crc(input: u32) -> u8 {
        let mut shft = [1u8, 1, 1, 1, 1];

        for i in (5..=30).rev() {
            let data_bit = ((input >> i) & 1) as u8;

            let xor_0 = data_bit ^ shft[4];

            shft[4] = shft[3];
            shft[3] = shft[2];
            shft[2] = shft[1] ^ xor_0;
            shft[1] = shft[0];
            shft[0] = xor_0;
        }
        let mut crc5 = 0u8;
        for i in 0..5 {
            crc5 |= shft[i] << i;
        }
        crc5
    }

    pub fn read_reg_raw(&mut self, addr: u8) -> Option<u16> {
        assert!(addr < (1 << 6));
        let tx_buffer = &[addr, 0, 0, 0];
        let rx_buffer = &mut [0; 4];
        self.spi.transfer(rx_buffer, tx_buffer).unwrap();
        let crc = Self::calc_crc(u32::from_be_bytes([
            tx_buffer[0],
            rx_buffer[1],
            rx_buffer[2],
            rx_buffer[3],
        ]));
        if crc == (rx_buffer[3] & Self::CRC_MASK) {
            Some(u16::from_be_bytes([rx_buffer[1], rx_buffer[2]]))
        } else {
            None
        }
    }
    pub fn write_reg_raw(&mut self, addr: u8, value: u16) {
        assert!(addr < (1 << 6));
        const WRITE_MASK: u8 = 1 << 6;

        let addr = addr | WRITE_MASK;
        let [hi, lo] = value.to_be_bytes();
        let crc = Self::calc_crc(u32::from_be_bytes([addr, hi, lo, 0]));

        self.spi.write(&[addr, hi, lo, crc]).unwrap();
    }
    pub fn read_abs_angle(&mut self) -> Option<(i8, f32)> {
        let Some(r) = self.read_reg_raw(0x03) else {
            return None;
        };
        let circle = r >> 10;
        let circle = if circle == 0b110110 {
            return None;
        } else if circle < 0b110110 {
            (r >> 10) as i8
        } else {
            ((r as i16) >> 10) as i8
        };
        Some((circle, (r & 0x3ff) as f32 / 1024. * 360.))
    }
    pub fn read_angle(&mut self) -> Option<f32> {
        let Some(r) = self.read_reg_raw(0x05) else {
            return None;
        };
        Some(r as f32 / 65536. * 360.)
    }
    pub fn read_fault(&mut self) -> u16 {
        self.read_reg_raw(0x06).unwrap()
    }
    pub fn clear_fault(&mut self) {
        self.write_reg_raw(0x06, 0)
    }
}
