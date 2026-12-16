//! Побайтовый XOR payload с циклическим SHA-256 ключом (как задано спецификацией).
//!
//! ВНИМАНИЕ: такой режим не обеспечивает аутентификацию и не является современной
//! криптографической защитой. Он реализован только для совместимости формата.

use sha2::{Digest, Sha256};

/// Применяет обратимое XOR-преобразование к данным.
pub fn xor_with_password(data: &mut [u8], password: &str) {
    let key = Sha256::digest(password.as_bytes());
    for (index, byte) in data.iter_mut().enumerate() {
        *byte ^= key[index % key.len()];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xor_is_reversible_and_password_sensitive() {
        let original = b"payload bytes";
        let mut encrypted = original.to_vec();
        xor_with_password(&mut encrypted, "secret");
        assert_ne!(encrypted, original);
        xor_with_password(&mut encrypted, "secret");
        assert_eq!(encrypted, original);
    }
}
