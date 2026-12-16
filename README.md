# Botyris 🌈

**Botyris** is a compact spectral image format and Rust command-line tool. It stores each pixel as eight channels—Red, Orange, Yellow, Green, Cyan, Blue, Violet, Alpha (ROYGCBV+A)—at either 4 or 5 bits per channel. The file extension is `.byr`.

[Русская версия документации](README.ru.md)

> **Color round trips:** the primary `R`, `G`, and `B` channels retain the source components directly, so decoding uses those channels rather than adding the derived spectral bands a second time. RGB and alpha therefore round-trip within the selected quantization error (up to 8 values at 4-bit depth, or 7 at 5-bit depth; 5-bit white decodes to 248 because channels are scaled by 8).

## ✨ Features

- 4-bit (16 levels) and 5-bit (32 levels) channels.
- Continuous MSB-first bit packing: 4 bytes per pixel at 4-bit depth and 5 bytes per pixel at 5-bit depth.
- PNG input/output, metadata inspection, and optional payload XOR transformation.
- Rust library API as well as the `byr` CLI.

## 📦 File format

The 14-byte header is followed by the packed payload:

| Offset | Size | Meaning |
|---:|---:|---|
| 0 | 4 | Magic bytes `BOTY` |
| 4 | 1 | Version (`1`) |
| 5 | 1 | Flags (`0` plain, `1` XOR transformed) |
| 6 | 1 | Bits per channel (`4` or `5`) |
| 7 | 2 | Width, unsigned big-endian |
| 9 | 2 | Height, unsigned big-endian |
| 11 | 1 | Zero padding/extension byte (the listed fields otherwise total 13 bytes) |
| 12 | 2 | Reserved, must be zero |
| 14 | variable | Pixel stream, left-to-right then top-to-bottom |

Channel order is `R, O, Y, G, C, B, V, A`. Each channel is written most-significant bit first; channels and pixels share a continuous bit stream. Eight 4-bit channels naturally occupy 4 bytes; eight 5-bit channels occupy exactly 5 bytes.

Encoding first computes the following 0–255 values, then quantizes to the selected depth (`round(value / 17)` for 4-bit and `round(value / 8)` for 5-bit), clamping to the channel maximum:

- `R = r`, `O = 0.7r + 0.3g`, `Y = 0.5r + 0.5g`, `G = g`
- `C = 0.5g + 0.5b`, `B = b`, `V = 0.7b + 0.3r`, `A = a`

Decoding scales the primary `R`, `G`, `B`, and `A` channels directly by 17 (4-bit) or 8 (5-bit), clamping to 0–255. The mixed bands `O`, `Y`, `C`, and `V` are derived from RGB and are not added back: doing so would count source color more than once and make the transformation non-invertible. Quantization is the only loss; at 5-bit depth, 255 maps to 31 and decodes to 248.

## 🛠️ Build

Requires a recent stable Rust toolchain and Cargo.

```sh
cargo build --release
cargo test
cargo fmt --check
```

The executable is `target/release/byr` (or `cargo run --release -- ...`).

## 🚀 Usage

```sh
# Encode; depth defaults to 4
byr encode input.png output.byr
byr encode input.png output.byr --depth 5

# Optional XOR transformation (see Security below)
byr encode input.png private.byr --depth 5 --password 'your password'

# Decode; asks for a password interactively if encrypted and --password is omitted
byr decode private.byr restored.png
byr decode private.byr restored.png --password 'your password'

# Inspect header metadata
byr info output.byr
```

Passing a password on the command line can expose it in shell history or process listings. Prefer a protected environment and avoid sharing terminal sessions; the current CLI follows the requested `--password` interface.

## 🔐 Security note

Encryption is implemented exactly as specified: SHA-256 of the UTF-8 password, repeated as a 32-byte XOR key over the payload. This construction is **not secure encryption**: it has no salt, nonce, or authentication, and reuses a deterministic keystream. A wrong password cannot be reliably detected. Use it only for compatibility, experiments, or non-sensitive data—not to protect confidential images. The header remains in plaintext.

## 🧪 Rust API

```rust,no_run
use botyris::{encoder::encode_png, decoder::decode_byr};

encode_png("input.png", "image.byr", 5, None)?;
decode_byr("image.byr", "copy.png", None)?;
# Ok::<(), botyris::Error>(())
```

## License

Apache-2.0. See [LICENSE](LICENSE).
