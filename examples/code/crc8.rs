fn crc8(data: &[u8]) -> u8 {
    let mut crc = 0u8;
    for &b in data {
        crc ^= b;
        for _ in 0..8 {
            crc = if crc & 0x80 != 0 { (crc << 1) ^ 0x07 } else { crc << 1 };
        }
    }
    crc
}

fn make_frame(payload: &[u8]) -> Vec<u8> {
    let mut f = payload.to_vec();
    f.push(crc8(payload));
    f
}

fn check_frame(frame: &[u8]) -> Option<&[u8]> {
    let (&crc, payload) = frame.split_last()?;
    (crc8(payload) == crc).then_some(payload)
}

fn main() {
    println!("CRC-8(\"123456789\") = {:#04x}", crc8(b"123456789"));

    let frame = make_frame(&[0x01, 0x02, 0x03]);
    println!("кадр: {frame:02x?}");
    println!("проверка: {:?}", check_frame(&frame));

    let mut bad = frame.clone();
    bad[1] ^= 0x10; // один испорченный бит
    println!("испорченный: {:?}", check_frame(&bad));
}
