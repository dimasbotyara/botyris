use botyris::{decoder::decode_byr, encoder::{encode_png, read_header}};
use image::{ImageBuffer, Rgba};
use tempfile::tempdir;

#[test]
fn png_byr_png_for_both_depths() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("source.png");
    let image = ImageBuffer::from_fn(3, 2, |x, y| match (x, y) {
        (0, 0) => Rgba([0, 0, 0, 0]),
        (1, 0) => Rgba([255, 0, 0, 255]),
        (2, 0) => Rgba([0, 255, 0, 127]),
        (0, 1) => Rgba([0, 0, 255, 64]),
        (1, 1) => Rgba([20, 40, 60, 200]),
        _ => Rgba([255, 255, 255, 255]),
    });
    image.save(&input).unwrap();

    for depth in [4, 5] {
        let byr = dir.path().join(format!("sample-{depth}.byr"));
        let output = dir.path().join(format!("decoded-{depth}.png"));
        encode_png(&input, &byr, depth, None).unwrap();
        let header = read_header(&byr).unwrap();
        assert_eq!((header.width, header.height, header.depth), (3, 2, depth));
        assert_eq!(header.payload_len().unwrap(), 6 * usize::from(depth));
        decode_byr(&byr, &output, None).unwrap();
        let decoded = image::open(output).unwrap().to_rgba8();
        assert_eq!(decoded.dimensions(), (3, 2));
        // RGB и альфа восстанавливаются из соответствующих первичных каналов;
        // остаётся только погрешность квантования выбранной глубины.
        let max_error = if depth == 4 { 8 } else { 7 };
        for (original, restored) in image.pixels().zip(decoded.pixels()) {
            for channel in 0..4 {
                assert!((i16::from(original[channel]) - i16::from(restored[channel])).abs() <= max_error);
            }
        }
    }
}

#[test]
fn encrypted_file_round_trip_requires_and_accepts_password() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("source.png");
    let byr = dir.path().join("secret.byr");
    let output = dir.path().join("decoded.png");
    ImageBuffer::from_pixel(1, 1, Rgba([0, 0, 0, 255])).save(&input).unwrap();
    encode_png(&input, &byr, 5, Some("correct horse")).unwrap();
    assert!(read_header(&byr).unwrap().encrypted);
    assert!(decode_byr(&byr, &output, None).is_err());
    decode_byr(&byr, &output, Some("correct horse")).unwrap();
    assert_eq!(image::open(output).unwrap().to_rgba8().get_pixel(0, 0)[3], 255);
}
