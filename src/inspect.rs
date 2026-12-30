//! Interpreting the inspected bytes as the data inspector's types.

use encoding_rs::{BIG5, GB18030, SHIFT_JIS, UTF_16BE, UTF_16LE};

/// The most bytes any inspected type reads: enough for a GUID.
pub const LOOKAHEAD: usize = 16;

/// One row of the data inspector.
pub struct Kind {
    pub label: &'static str,
    pub min_bytes: usize,
    pub convert: fn(&[u8], bool) -> String,
}

pub static TYPES: [Kind; 25] = [
    Kind {
        label: "binary",
        min_bytes: 1,
        convert: binary,
    },
    Kind {
        label: "octal",
        min_bytes: 1,
        convert: octal,
    },
    Kind {
        label: "uint8",
        min_bytes: 1,
        convert: uint8,
    },
    Kind {
        label: "int8",
        min_bytes: 1,
        convert: int8,
    },
    Kind {
        label: "uint16",
        min_bytes: 2,
        convert: uint16,
    },
    Kind {
        label: "int16",
        min_bytes: 2,
        convert: int16,
    },
    Kind {
        label: "uint24",
        min_bytes: 3,
        convert: uint24,
    },
    Kind {
        label: "int24",
        min_bytes: 3,
        convert: int24,
    },
    Kind {
        label: "uint32",
        min_bytes: 4,
        convert: uint32,
    },
    Kind {
        label: "int32",
        min_bytes: 4,
        convert: int32,
    },
    Kind {
        label: "uint64",
        min_bytes: 8,
        convert: uint64,
    },
    Kind {
        label: "int64",
        min_bytes: 8,
        convert: int64,
    },
    Kind {
        label: "ULEB128",
        min_bytes: 1,
        convert: uleb128,
    },
    Kind {
        label: "SLEB128",
        min_bytes: 1,
        convert: sleb128,
    },
    Kind {
        label: "float16",
        min_bytes: 2,
        convert: float16,
    },
    Kind {
        label: "bfloat16",
        min_bytes: 2,
        convert: bfloat16,
    },
    Kind {
        label: "float32",
        min_bytes: 4,
        convert: float32,
    },
    Kind {
        label: "float64",
        min_bytes: 8,
        convert: float64,
    },
    Kind {
        label: "GUID",
        min_bytes: 16,
        convert: guid,
    },
    Kind {
        label: "ASCII",
        min_bytes: 1,
        convert: ascii_text,
    },
    Kind {
        label: "UTF-8",
        min_bytes: 1,
        convert: utf8_text,
    },
    Kind {
        label: "UTF-16",
        min_bytes: 2,
        convert: utf16_text,
    },
    Kind {
        label: "GB18030",
        min_bytes: 2,
        convert: gb18030_text,
    },
    Kind {
        label: "BIG5",
        min_bytes: 2,
        convert: big5_text,
    },
    Kind {
        label: "SHIFT-JIS",
        min_bytes: 2,
        convert: shift_jis_text,
    },
];

/// The types shown for the inspected bytes: a selection only decodes its own
/// bytes, so types wider than it are left out.
pub fn visible(selected: Option<u64>) -> impl Iterator<Item = &'static Kind> {
    TYPES
        .iter()
        .filter(move |kind| selected.is_none_or(|count| kind.min_bytes as u64 <= count))
}

/// The value of `kind` from `bytes`, or `None` when fewer than `min_bytes` are available.
pub fn value(kind: &Kind, bytes: &[u8], little: bool) -> Option<String> {
    (bytes.len() >= kind.min_bytes).then(|| (kind.convert)(bytes, little))
}

fn binary(bytes: &[u8], _little: bool) -> String {
    format!("{:08b}", bytes[0])
}

fn octal(bytes: &[u8], _little: bool) -> String {
    format!("{:03o}", bytes[0])
}

fn uint8(bytes: &[u8], _little: bool) -> String {
    bytes[0].to_string()
}

fn int8(bytes: &[u8], _little: bool) -> String {
    (bytes[0] as i8).to_string()
}

fn pair(bytes: &[u8], little: bool) -> u16 {
    let bytes = [bytes[0], bytes[1]];
    if little {
        u16::from_le_bytes(bytes)
    } else {
        u16::from_be_bytes(bytes)
    }
}

fn uint16(bytes: &[u8], little: bool) -> String {
    pair(bytes, little).to_string()
}

fn int16(bytes: &[u8], little: bool) -> String {
    (pair(bytes, little) as i16).to_string()
}

fn triple(bytes: &[u8], little: bool) -> u32 {
    let [a, b, c] = [
        u32::from(bytes[0]),
        u32::from(bytes[1]),
        u32::from(bytes[2]),
    ];
    if little {
        a | b << 8 | c << 16
    } else {
        a << 16 | b << 8 | c
    }
}

fn uint24(bytes: &[u8], little: bool) -> String {
    triple(bytes, little).to_string()
}

fn int24(bytes: &[u8], little: bool) -> String {
    let value = triple(bytes, little);
    let signed = if value & 0x80_0000 != 0 {
        value as i32 - 0x100_0000
    } else {
        value as i32
    };
    signed.to_string()
}

fn quad(bytes: &[u8], little: bool) -> u32 {
    let mut buffer = [0u8; 4];
    buffer.copy_from_slice(&bytes[..4]);
    if little {
        u32::from_le_bytes(buffer)
    } else {
        u32::from_be_bytes(buffer)
    }
}

fn uint32(bytes: &[u8], little: bool) -> String {
    quad(bytes, little).to_string()
}

fn int32(bytes: &[u8], little: bool) -> String {
    (quad(bytes, little) as i32).to_string()
}

fn octa(bytes: &[u8], little: bool) -> u64 {
    let mut buffer = [0u8; 8];
    buffer.copy_from_slice(&bytes[..8]);
    if little {
        u64::from_le_bytes(buffer)
    } else {
        u64::from_be_bytes(buffer)
    }
}

fn uint64(bytes: &[u8], little: bool) -> String {
    octa(bytes, little).to_string()
}

fn int64(bytes: &[u8], little: bool) -> String {
    (octa(bytes, little) as i64).to_string()
}

fn uleb128(bytes: &[u8], _little: bool) -> String {
    let mut result = 0u128;
    let mut shift = 0u32;
    let mut index = 0usize;
    loop {
        if shift > 128 || index >= bytes.len() {
            return String::new();
        }
        let byte = bytes[index];
        index += 1;
        result |= u128::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return result.to_string();
        }
        shift += 7;
    }
}

fn sleb128(bytes: &[u8], _little: bool) -> String {
    let mut result = 0u128;
    let mut shift = 0u32;
    let mut index = 0usize;
    loop {
        if shift > 128 || index >= bytes.len() {
            return String::new();
        }
        let byte = bytes[index];
        index += 1;
        result |= u128::from(byte & 0x7f) << shift;
        shift += 7;
        if byte & 0x80 == 0 {
            if shift < 128 && byte & 0x40 != 0 {
                result |= u128::MAX << shift;
            }
            return (result as i128).to_string();
        }
    }
}

fn half(bytes: &[u8], little: bool, exponent_width: u32, precision: u32) -> f64 {
    let bits = pair(bytes, little);
    let exponent_mask = ((1u32 << exponent_width) - 1) << precision;
    let fraction_mask = (1u32 << precision) - 1;
    let bias = (1i32 << (exponent_width - 1)) - 1;
    let min_exponent = 1 - bias;
    let exponent = (u32::from(bits) & exponent_mask) >> precision;
    let fraction = u32::from(bits) & fraction_mask;
    let sign = if bits >> 15 != 0 { -1.0 } else { 1.0 };
    let scale = f64::from(1u32 << precision);
    if exponent == 0 {
        sign * 2f64.powi(min_exponent) * (f64::from(fraction) / scale)
    } else if exponent == (1 << exponent_width) - 1 {
        if fraction != 0 {
            f64::NAN
        } else {
            sign * f64::INFINITY
        }
    } else {
        sign * 2f64.powi(exponent as i32 - bias) * (1.0 + f64::from(fraction) / scale)
    }
}

fn format_f64(value: f64) -> String {
    if value.is_nan() {
        return "NaN".to_owned();
    }
    if value.is_infinite() {
        return if value.is_sign_negative() {
            "-Infinity"
        } else {
            "Infinity"
        }
        .to_owned();
    }
    if value == 0.0 {
        return "0".to_owned();
    }
    let magnitude = value.abs();
    if magnitude < 1e-6 || magnitude >= 1e21 {
        let text = format!("{value:e}");
        if let Some((mantissa, exponent)) = text.split_once('e')
            && !exponent.starts_with('-')
        {
            return format!("{mantissa}e+{exponent}");
        }
        return text;
    }
    format!("{value}")
}

fn float16(bytes: &[u8], little: bool) -> String {
    format_f64(half(bytes, little, 5, 10))
}

fn bfloat16(bytes: &[u8], little: bool) -> String {
    format_f64(half(bytes, little, 8, 7))
}

fn float32(bytes: &[u8], little: bool) -> String {
    format_f64(f64::from(f32::from_bits(quad(bytes, little))))
}

fn float64(bytes: &[u8], little: bool) -> String {
    format_f64(f64::from_bits(octa(bytes, little)))
}

fn guid(bytes: &[u8], little: bool) -> String {
    const ORDER: [usize; 16] = [3, 2, 1, 0, 5, 4, 7, 6, 8, 9, 10, 11, 12, 13, 14, 15];
    let mut ordered = [0u8; 16];
    for (index, slot) in ordered.iter_mut().enumerate() {
        *slot = bytes[if little { ORDER[index] } else { index }];
    }
    let hex = |range: std::ops::Range<usize>| -> String {
        ordered[range]
            .iter()
            .map(|byte| format!("{byte:02X}"))
            .collect()
    };
    format!(
        "{{{}-{}-{}-{}-{}}}",
        hex(0..4),
        hex(4..6),
        hex(6..8),
        hex(8..10),
        hex(10..16)
    )
}

fn first_char(text: &str) -> String {
    match text.chars().next() {
        Some(c) if !c.is_control() => c.to_string(),
        _ => String::new(),
    }
}

fn ascii_text(bytes: &[u8], _little: bool) -> String {
    let c = if bytes[0] < 0x80 {
        char::from(bytes[0])
    } else {
        '\u{FFFD}'
    };
    first_char(&c.to_string())
}

fn utf8_text(bytes: &[u8], _little: bool) -> String {
    first_char(&String::from_utf8_lossy(bytes))
}

fn utf16_text(bytes: &[u8], little: bool) -> String {
    let encoding = if little { UTF_16LE } else { UTF_16BE };
    let (text, _) = encoding.decode_with_bom_removal(bytes);
    first_char(&text)
}

fn gb18030_text(bytes: &[u8], _little: bool) -> String {
    let (text, _) = GB18030.decode_without_bom_handling(bytes);
    first_char(&text)
}

fn big5_text(bytes: &[u8], _little: bool) -> String {
    let (text, _) = BIG5.decode_without_bom_handling(bytes);
    first_char(&text)
}

fn shift_jis_text(bytes: &[u8], _little: bool) -> String {
    let (text, _) = SHIFT_JIS.decode_without_bom_handling(bytes);
    first_char(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value_of(label: &str, bytes: &[u8], little: bool) -> String {
        let kind = TYPES.iter().find(|kind| kind.label == label).expect(label);
        value(kind, bytes, little).expect("enough bytes")
    }

    #[test]
    fn types_are_listed_in_the_inspector_order() {
        let labels: Vec<&str> = TYPES.iter().map(|kind| kind.label).collect();
        assert_eq!(
            labels,
            [
                "binary",
                "octal",
                "uint8",
                "int8",
                "uint16",
                "int16",
                "uint24",
                "int24",
                "uint32",
                "int32",
                "uint64",
                "int64",
                "ULEB128",
                "SLEB128",
                "float16",
                "bfloat16",
                "float32",
                "float64",
                "GUID",
                "ASCII",
                "UTF-8",
                "UTF-16",
                "GB18030",
                "BIG5",
                "SHIFT-JIS",
            ]
        );
    }

    #[test]
    fn a_selection_only_shows_types_that_fit_its_bytes() {
        assert_eq!(visible(None).count(), 25);
        assert_eq!(visible(Some(1)).count(), 8);
        assert_eq!(visible(Some(2)).count(), 16);
        assert_eq!(visible(Some(3)).count(), 18);
        assert_eq!(visible(Some(4)).count(), 21);
        assert_eq!(visible(Some(8)).count(), 24);
        assert_eq!(visible(Some(16)).count(), 25);
        assert_eq!(visible(Some(64)).count(), 25);
        assert!(visible(Some(1)).all(|kind| matches!(
            kind.label,
            "binary" | "octal" | "uint8" | "int8" | "ULEB128" | "SLEB128" | "ASCII" | "UTF-8"
        )));
    }

    #[test]
    fn value_needs_the_types_minimum_bytes() {
        let guid = TYPES.iter().find(|kind| kind.label == "GUID").unwrap();
        assert_eq!(value(guid, &[0u8; 15], true), None);
        assert!(value(guid, &[0u8; 16], true).is_some());
        let uint16 = TYPES.iter().find(|kind| kind.label == "uint16").unwrap();
        assert_eq!(value(uint16, &[0x01], true), None);
    }

    #[test]
    fn single_byte_types_read_the_first_byte() {
        assert_eq!(value_of("binary", &[0x7F], true), "01111111");
        assert_eq!(value_of("octal", &[0x7F], true), "177");
        assert_eq!(value_of("octal", &[0x08], true), "010");
        assert_eq!(value_of("uint8", &[0xFF], true), "255");
        assert_eq!(value_of("int8", &[0xFF], true), "-1");
        assert_eq!(value_of("int8", &[0x7F], true), "127");
    }

    #[test]
    fn integers_follow_the_endianness() {
        let bytes = [0x7F, 0x45, 0x4C, 0x46, 0x02, 0x01, 0x01, 0x00];
        assert_eq!(value_of("uint16", &bytes, true), "17791");
        assert_eq!(value_of("uint16", &bytes, false), "32581");
        assert_eq!(value_of("int16", &[0xFF, 0xFF], true), "-1");
        assert_eq!(value_of("uint24", &bytes, true), "4998527");
        assert_eq!(value_of("uint24", &bytes, false), "8340812");
        assert_eq!(value_of("int24", &[0xFF, 0xFF, 0xFF], true), "-1");
        assert_eq!(value_of("int24", &[0x00, 0x00, 0x80], true), "-8388608");
        assert_eq!(value_of("uint32", &bytes, true), "1179403647");
        assert_eq!(value_of("uint32", &bytes, false), "2135247942");
        assert_eq!(value_of("int32", &[0xFF, 0xFF, 0xFF, 0xFF], true), "-1");
        assert_eq!(value_of("uint64", &bytes, true), "282584257676671");
        assert_eq!(value_of("int64", &[0xFF; 8], true), "-1");
    }

    #[test]
    fn leb128_reads_until_the_terminator() {
        assert_eq!(value_of("ULEB128", &[0xE5, 0x8E, 0x26], true), "624485");
        assert_eq!(value_of("ULEB128", &[0x7F], true), "127");
        assert_eq!(value_of("ULEB128", &[0x80], true), "");
        assert_eq!(value_of("SLEB128", &[0x7F], true), "-1");
        assert_eq!(value_of("SLEB128", &[0x3F], true), "63");
        assert_eq!(value_of("SLEB128", &[0x9B, 0xF1, 0x59], true), "-624485");
        assert_eq!(value_of("SLEB128", &[0x80], true), "");
    }

    #[test]
    fn half_floats_follow_ieee_and_bfloat16_rules() {
        assert_eq!(value_of("float16", &[0x00, 0x3C], true), "1");
        assert_eq!(value_of("float16", &[0x3C, 0x00], false), "1");
        assert_eq!(value_of("float16", &[0x00, 0x7C], true), "Infinity");
        assert_eq!(value_of("float16", &[0x01, 0x7E], true), "NaN");
        assert_eq!(
            value_of("float16", &[0x01, 0x00], true),
            "5.960464477539063e-8"
        );
        assert_eq!(value_of("bfloat16", &[0x80, 0x3F], true), "1");
        assert_eq!(value_of("bfloat16", &[0x80, 0x7F], true), "Infinity");
        assert_eq!(value_of("bfloat16", &[0xC0, 0x7F], true), "NaN");
        assert_eq!(
            value_of("bfloat16", &[0x01, 0x00], true),
            "9.183549615799121e-41"
        );
    }

    #[test]
    fn wider_floats_follow_the_endianness_and_use_js_style_text() {
        assert_eq!(value_of("float32", &[0x00, 0x00, 0x80, 0x3F], true), "1");
        assert_eq!(
            value_of("float32", &[0x7F, 0x45, 0x4C, 0x46], true),
            "13073.3740234375"
        );
        assert_eq!(
            value_of("float64", &[0, 0, 0, 0, 0, 0, 0xF0, 0x3F], true),
            "1"
        );
        assert_eq!(value_of("float64", &[0, 0, 0, 0, 0, 0, 0, 0x80], true), "0");
        assert_eq!(
            value_of("float64", &[0, 0, 0, 0, 0, 0, 0xF0, 0x7F], true),
            "Infinity"
        );
        assert_eq!(
            value_of("float64", &[0, 0, 0, 0, 0, 0, 0xF8, 0x7F], true),
            "NaN"
        );
        assert_eq!(
            value_of(
                "float64",
                &[0x7F, 0x45, 0x4C, 0x46, 0x02, 0x01, 0x01, 0x00],
                true
            ),
            "1.396151737735937e-309"
        );
    }

    #[test]
    fn guid_reorders_the_first_groups_when_little_endian() {
        let bytes: [u8; 16] = std::array::from_fn(|i| (i + 1) as u8);
        assert_eq!(
            value_of("GUID", &bytes, true),
            "{04030201-0605-0807-090A-0B0C0D0E0F10}"
        );
        assert_eq!(
            value_of("GUID", &bytes, false),
            "{01020304-0506-0708-090A-0B0C0D0E0F10}"
        );
    }

    #[test]
    fn text_types_show_the_first_decoded_character() {
        assert_eq!(value_of("ASCII", &[0x41], true), "A");
        assert_eq!(value_of("ASCII", &[0x7F], true), "");
        assert_eq!(value_of("ASCII", &[0xFF], true), "\u{FFFD}");
        assert_eq!(value_of("UTF-8", &[0xC3, 0xA9], true), "é");
        assert_eq!(value_of("UTF-8", &[0x7F], true), "");
        assert_eq!(value_of("UTF-16", &[0x41, 0x00], true), "A");
        assert_eq!(value_of("UTF-16", &[0x00, 0x41], false), "A");
        assert_eq!(value_of("GB18030", &[0xD6, 0xD0], true), "中");
        assert_eq!(value_of("BIG5", &[0xA4, 0xA4], true), "中");
        assert_eq!(value_of("SHIFT-JIS", &[0x82, 0xA0], true), "あ");
    }
}
