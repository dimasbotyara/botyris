//! Декодирование BYR в PNG.

use crate::{bitpack::unpack_channels, converter::{spectral_to_rgba, SpectralPixel}, encryption::xor_with_password,
    header::Header, Error, Result};
use image::{ImageBuffer, Rgba};
use std::{fs::File, io::{BufReader, Read}, path::Path};

/// Декодирует BYR. Для зашифрованного файла пароль обязателен.
pub fn decode_byr(input: impl AsRef<Path>, output: impl AsRef<Path>, password: Option<&str>) -> Result<()> {
    let mut reader = BufReader::new(File::open(input)?);
    let header = Header::read_from(&mut reader)?;
    let expected = header.payload_len()?;
    // Читаем не больше ожидаемого размера плюс байт: так лишние данные не
    // заставят выделять память сверх предусмотренного payload.
    let mut payload = Vec::new();
    reader.take(expected as u64 + 1).read_to_end(&mut payload)?;
    if payload.len() != expected {
        return Err(Error::InvalidPayloadLength { expected, actual: payload.len() });
    }
    if header.encrypted {
        let password = password.ok_or(Error::PasswordRequired)?;
        xor_with_password(&mut payload, password);
    }

    let pixel_count = usize::from(header.width).checked_mul(usize::from(header.height)).ok_or(Error::SizeOverflow)?;
    let channel_count = pixel_count.checked_mul(8).ok_or(Error::SizeOverflow)?;
    let channels = unpack_channels(&payload, header.depth, channel_count)?;
    let mut image = ImageBuffer::<Rgba<u8>, Vec<u8>>::new(u32::from(header.width), u32::from(header.height));
    for (pixel_index, pixel) in image.pixels_mut().enumerate() {
        let start = pixel_index * 8;
        let spectral: SpectralPixel = channels[start..start + 8].try_into()
            .map_err(|_| Error::InvalidChannelCount { expected: 8, actual: channels.len() })?;
        *pixel = Rgba(spectral_to_rgba(spectral, header.depth)?);
    }
    image.save_with_format(output, image::ImageFormat::Png)?;
    Ok(())
}
