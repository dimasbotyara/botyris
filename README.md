# botyris 🌈

**botyris** is a compact spectral image format and Rust command-line tool. Each pixel stores eight channels—Red, Orange, Yellow, Green, Cyan, Blue, Violet, Alpha (ROYGCBV+A)—at 4 or 5 bits per channel. Files use the `.byr` extension.

[Русская версия документации](README.ru.md)

## ✨ Features

- 4-bit (16-level) or 5-bit (32-level) channels.
- Continuous MSB-first bit packing: 4 bytes per pixel at 4-bit depth, 5 bytes at 5-bit depth.
- PNG encoding/decoding, metadata inspection, and authenticated encryption for payloads.
- Rust library API and the `byr` CLI.

## 📦 Version 2 file format

Version 2 has a 26-byte header followed by the payload:

| Offset | Size | Meaning |
|---:|---:|---|
| 0 | 4 | Magic bytes `BOTY` |
| 4 | 1 | Version (`2`) |
| 5 | 1 | Flags (`0` plaintext, `1` ChaCha20-Poly1305) |
| 6 | 1 | Bits per channel (`4` or `5`) |
| 7 | 2 | Width, unsigned big-endian |
| 9 | 2 | Height, unsigned big-endian |
| 11 | 2 | Reserved, must be zero |
| 13 | 12 | Nonce; random for encrypted files, all zero for plaintext |
| 25 | 1 | Zero extension byte |
| 26 | variable | Pixel payload |

The listed fields total 25 bytes, although the format requires 26. To keep all specified offsets unchanged and preserve the fixed header size, byte 25 is a zero extension byte. It is included in authenticated additional data (AAD).

Channel order is `R, O, Y, G, C, B, V, A`. Bits are written most-significant-bit first in a continuous stream, with pixels ordered left-to-right, top-to-bottom. Eight 4-bit channels use 4 bytes; eight 5-bit channels use exactly 5 bytes.

Encoding computes these 0–255 channel values, then quantizes with `round(value / 17)` for 4-bit or `round(value / 8)` for 5-bit depth, clamping to the channel maximum:

- `R = r`, `O = 0.7r + 0.3g`, `Y = 0.5r + 0.5g`, `G = g`
- `C = 0.5g + 0.5b`, `B = b`, `V = 0.7b + 0.3r`, `A = a`

Decoding reconstructs RGB and alpha from the primary `R`, `G`, `B`, and `A` channels, scaling by 17 or 8 and clamping to 0–255. Derived bands are not added back, so RGB round-trips within quantization error (at most 8 values for 4-bit and 7 for 5-bit; 5-bit white becomes 248).

## 🔐 Security

Encrypted files use **ChaCha20-Poly1305**, an authenticated-encryption (AEAD) algorithm. The 32-byte key is `SHA-256(UTF-8(password))`; a fresh cryptographically random 12-byte nonce is generated for every encode and stored in the header. The header is supplied as AEAD additional authenticated data, and the 16-byte Poly1305 tag is appended to the encrypted payload. A wrong password, modified payload, or modified authenticated header fails authentication; no PNG is written before verification succeeds.

Use a strong, unique password. SHA-256 is used directly to match this format version, but it is not a password-stretching function. For production systems, a future format revision should derive keys with a password KDF such as Argon2 (with a stored salt and explicit KDF parameters). Nonces must never be reused with the same key; the encoder generates a new random nonce each time.

Unencrypted files use a zero nonce and have no authentication tag. **Version 1 files are rejected** with a clear message: they used the old unauthenticated repeating-XOR scheme and must be re-encoded with version 2.

## 🛠️ Build and test

Requires stable Rust and Cargo.

```sh
cargo build --release
cargo test --all-targets
cargo fmt --all -- --check
```

The executable is `target/release/byr` (or use `cargo run --release -- ...`). GitHub Actions runs the build, test, and formatting checks for pushes and pull requests.

## 🚀 CLI usage

Run `byr` with no arguments in a terminal to open the interactive menu for encoding, decoding, and inspecting BYR files. The menu lets you choose channel depth and optionally encrypt with a password entered without echo. For scripts and automation, use the commands below as before.

```sh
# Interactive menu (interactive terminals only)
byr

# Encode at 4-bit depth by default, or choose 5-bit depth
byr encode input.png output.byr
byr encode input.png output.byr --depth 5

# Encrypt using a command-line password
byr encode input.png private.byr --password 'a strong passphrase'

# Decode; prompts if encrypted and neither --password nor BYR_PASSWORD is set
byr decode private.byr restored.png
byr decode private.byr restored.png --password 'a strong passphrase'

# Inspect version-2 metadata
byr info private.byr
```

For scripts, `BYR_PASSWORD` supplies a password when `--password` is omitted:

```sh
BYR_PASSWORD='a strong passphrase' byr encode input.png private.byr
BYR_PASSWORD='a strong passphrase' byr decode private.byr restored.png
```

Command-line passwords may be visible in shell history and process listings; prefer the environment variable or the interactive decode prompt where practical.

## 🧪 Rust API

```rust,no_run
use botyris::{decoder::decode_byr, encoder::encode_png};

encode_png("input.png", "image.byr", 5, Some("strong passphrase"))?;
decode_byr("image.byr", "copy.png", Some("strong passphrase"))?;
# Ok::<(), botyris::Error>(())
```

## License

Apache-2.0. See [LICENSE](LICENSE).
