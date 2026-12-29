use weezl::{decode::Decoder, BitOrder};

fn pack_lsb(codes: &[u32], w: u32) -> Vec<u8> {
    let (mut acc, mut n, mut out) = (0u64, 0u32, vec![]);
    for &c in codes {
        acc |= (c as u64) << n;
        n += w;
        while n >= 8 {
            out.push(acc as u8);
            acc >>= 8;
            n -= 8;
        }
    }
    if n > 0 {
        out.push(acc as u8);
    }
    out
}

/// This previously let you have an internal code size of 13-bits.
///
/// Consequently, it could misinterpret input simultaneously as a next code but also look into its
/// internal table at index `2` (wrapping via the implicit 12-bit mask).
#[test]
fn codesize_12_misinterprets_next_code_as_word() {
    let inp = pack_lsb(&[65, 4098, 4098], 13);
    let mut out = vec![0u8; 64];
    let r = Decoder::new(BitOrder::Lsb, 12).decode_bytes(&inp, &mut out);
    println!("{:?}", r.status);
}

/// Just a sanity check, that 12-bit causing a 13-bit code size is special.
#[test]
fn codesize_8_equivalent() {
    let inp = pack_lsb(&[65, 258, 258], 9);
    let mut out = vec![0u8; 64];
    let r = Decoder::new(BitOrder::Lsb, 8).decode_bytes(&inp, &mut out);
    println!("{:?}", r.status);
}
