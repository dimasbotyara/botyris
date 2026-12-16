//! Фиксированный 14-байтный заголовок BYR.

use crate::{Error, Result};
use std::io::{Read, Write};

pub const HEADER_SIZE: usize = 14;
pub const MAGIC: [u8; 4] = *b"BOTY";
pub const VERSION: u8 = 1;

/// Метаданные одного файла BYR. Числа ширины и высоты сериализуются big-endian.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub version: u8,
    pub encrypted: bool,
    pub depth: u8,
    pub width: u16,
    pub height: u16,
}

impl Header {
    pub fn new(depth: u8, width: u16, height: u16, encrypted: bool) -> Result<Self> {
        validate_depth(depth)?;
        if width == 0 || height == 0 {
            return Err(Error::ZeroDimensions);
        }
        Ok(Self { version: VERSION, encrypted, depth, width, height })
    }

    pub fn write_to<W: Write>(&self, mut writer: W) -> Result<()> {
        validate_depth(self.depth)?;
        if self.version != VERSION {
            return Err(Error::InvalidHeader(format!("неподдерживаемая версия {}", self.version)));
        }
        if self.width == 0 || self.height == 0 {
            return Err(Error::ZeroDimensions);
        }
        writer.write_all(&MAGIC)?;
        writer.write_all(&[self.version, u8::from(self.encrypted), self.depth])?;
        writer.write_all(&self.width.to_be_bytes())?;
        writer.write_all(&self.height.to_be_bytes())?;
        // В описании полей сумма размеров равна 13, хотя задан заголовок 14 байт.
        // Нулевой байт расширения сохраняет обе заявленные резервные байты и размер 14.
        writer.write_all(&[0, 0, 0])?;
        Ok(())
    }

    pub fn read_from<R: Read>(mut reader: R) -> Result<Self> {
        let mut bytes = [0_u8; HEADER_SIZE];
        reader.read_exact(&mut bytes)?;
        if bytes[..4] != MAGIC {
            return Err(Error::InvalidHeader("неверная сигнатура (ожидалась BOTY)".into()));
        }
        if bytes[4] != VERSION {
            return Err(Error::InvalidHeader(format!("неподдерживаемая версия {}", bytes[4])));
        }
        if bytes[5] & !1 != 0 {
            return Err(Error::InvalidHeader(format!("неизвестные флаги 0x{:02x}", bytes[5])));
        }
        if bytes[11] != 0 || bytes[12] != 0 || bytes[13] != 0 {
            return Err(Error::InvalidHeader("резервные байты и байт расширения должны быть нулевыми".into()));
        }
        let depth = bytes[6];
        validate_depth(depth)?;
        let width = u16::from_be_bytes([bytes[7], bytes[8]]);
        let height = u16::from_be_bytes([bytes[9], bytes[10]]);
        if width == 0 || height == 0 {
            return Err(Error::ZeroDimensions);
        }
        Ok(Self { version: bytes[4], encrypted: bytes[5] == 1, depth, width, height })
    }

    /// Размер полезной нагрузки в байтах с проверкой переполнения.
    pub fn payload_len(&self) -> Result<usize> {
        validate_depth(self.depth)?;
        let bits_per_pixel = usize::from(self.depth).checked_mul(8).ok_or(Error::SizeOverflow)?;
        usize::from(self.width)
            .checked_mul(usize::from(self.height))
            .and_then(|pixels| pixels.checked_mul(bits_per_pixel))
            .map(|bits| bits.div_ceil(8))
            .ok_or(Error::SizeOverflow)
    }
}

pub fn validate_depth(depth: u8) -> Result<()> {
    if depth == 4 || depth == 5 { Ok(()) } else { Err(Error::UnsupportedDepth(depth)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_round_trip_and_layout() {
        let header = Header::new(5, 0x1234, 0x5678, true).unwrap();
        let mut bytes = Vec::new();
        header.write_to(&mut bytes).unwrap();
        assert_eq!(bytes.len(), 14);
        assert_eq!(&bytes[..4], b"BOTY");
        assert_eq!(&bytes[7..11], &[0x12, 0x34, 0x56, 0x78]);
        assert_eq!(Header::read_from(&bytes[..]).unwrap(), header);
    }
}
