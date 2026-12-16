//! Общие типы ошибок библиотеки.

use thiserror::Error;

/// Ошибки чтения, проверки и преобразования файлов Botyris.
#[derive(Debug, Error)]
pub enum Error {
    #[error("ошибка ввода-вывода: {0}")]
    Io(#[from] std::io::Error),
    #[error("ошибка обработки изображения: {0}")]
    Image(#[from] image::ImageError),
    #[error("неверный заголовок Botyris: {0}")]
    InvalidHeader(String),
    #[error("неподдерживаемая глубина каналов: {0} (допустимы 4 и 5)")]
    UnsupportedDepth(u8),
    #[error("размеры изображения должны быть ненулевыми")]
    ZeroDimensions,
    #[error("размер данных переполняет адресное пространство")]
    SizeOverflow,
    #[error("неверная длина payload: ожидалось {expected} байт, получено {actual}")]
    InvalidPayloadLength { expected: usize, actual: usize },
    #[error("неверное число каналов: ожидалось {expected}, получено {actual}")]
    InvalidChannelCount { expected: usize, actual: usize },
    #[error("значение канала {value} не помещается в {depth} бит")]
    ChannelOutOfRange { value: u8, depth: u8 },
    #[error("пароль требуется для чтения зашифрованного файла")]
    PasswordRequired,
}

pub type Result<T> = std::result::Result<T, Error>;
