use crate::helpers::Lfsr64;
use crate::compare_three;

/// Build a minimal wasm binary from a sequence of (section_id, payload) pairs.
fn build_wasm(sections: &[(u8, &[u8])]) -> Vec<u8> {
    let mut out = vec![0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00]; // header
    for (id, payload) in sections {
        out.push(*id);
        // encode payload.len() as varuint32
        let mut len = payload.len() as u32;
        loop {
            let mut byte = (len & 0x7F) as u8;
            len >>= 7;
            if len != 0 {
                byte |= 0x80;
            }
            out.push(byte);
            if len == 0 {
                break;
            }
        }
        out.extend_from_slice(payload);
    }
    out
}

#[test]
fn empty_module() {
    let data = build_wasm(&[]);
    let r1 = w1::sections::parse_module(&data);
    let r2 = w2::sections::parse_module(&data);
    let r3 = w3::sections::parse_module(&data);
    compare_three!("empty_module", format!("{:?}", r1), format!("{:?}", r2), format!("{:?}", r3));

    let s1 = r1.unwrap();
    let s2 = r2.unwrap();
    let s3 = r3.unwrap();
    compare_three!("empty_module_len", s1.len(), s2.len(), s3.len());
    compare_three!("empty_module_is_empty", s1.is_empty(), s2.is_empty(), s3.is_empty());
}

#[test]
fn single_type_section() {
    let payload: &[u8] = &[0x01, 0x60, 0x00, 0x00]; // 1 func type, () -> ()
    let data = build_wasm(&[(1, payload)]);
    let r1 = w1::sections::parse_module(&data);
    let r2 = w2::sections::parse_module(&data);
    let r3 = w3::sections::parse_module(&data);
    compare_three!("single_type_section", format!("{:?}", r1), format!("{:?}", r2), format!("{:?}", r3));

    let s1 = r1.unwrap();
    let s2 = r2.unwrap();
    let s3 = r3.unwrap();
    compare_three!("single_type_len", s1.len(), s2.len(), s3.len());
    compare_three!("single_type_id", format!("{:?}", s1[0].id), format!("{:?}", s2[0].id), format!("{:?}", s3[0].id));
    compare_three!("single_type_payload", s1[0].payload.len(), s2[0].payload.len(), s3[0].payload.len());
}

#[test]
fn all_known_sections_ascending() {
    let payload: &[u8] = &[0x00];
    let sections: Vec<(u8, &[u8])> = (1u8..=11).map(|id| (id, payload as &[u8])).collect();
    let data = build_wasm(&sections);
    let r1 = w1::sections::parse_module(&data);
    let r2 = w2::sections::parse_module(&data);
    let r3 = w3::sections::parse_module(&data);
    compare_three!("all_known_ascending", format!("{:?}", r1), format!("{:?}", r2), format!("{:?}", r3));

    let s1 = r1.unwrap();
    let s2 = r2.unwrap();
    let s3 = r3.unwrap();
    compare_three!("all_known_count", s1.len(), s2.len(), s3.len());
    for i in 0..s1.len() {
        compare_three!(
            &format!("all_known_id_{}", i),
            format!("{:?}", s1[i].id),
            format!("{:?}", s2[i].id),
            format!("{:?}", s3[i].id)
        );
        compare_three!(
            &format!("all_known_payload_{}", i),
            s1[i].payload.len(),
            s2[i].payload.len(),
            s3[i].payload.len()
        );
    }
}

#[test]
fn custom_sections_anywhere() {
    let custom_payload: &[u8] = &[0x04, 0x74, 0x65, 0x73, 0x74]; // name "test"
    let known_payload: &[u8] = &[0x00];
    let data = build_wasm(&[
        (0, custom_payload),
        (1, known_payload),
        (0, custom_payload),
        (3, known_payload),
        (0, custom_payload),
    ]);
    let r1 = w1::sections::parse_module(&data);
    let r2 = w2::sections::parse_module(&data);
    let r3 = w3::sections::parse_module(&data);
    compare_three!("custom_anywhere", format!("{:?}", r1), format!("{:?}", r2), format!("{:?}", r3));

    let s1 = r1.unwrap();
    let s2 = r2.unwrap();
    let s3 = r3.unwrap();
    compare_three!("custom_anywhere_count", s1.len(), s2.len(), s3.len());
    for i in 0..s1.len() {
        compare_three!(
            &format!("custom_anywhere_id_{}", i),
            format!("{:?}", s1[i].id),
            format!("{:?}", s2[i].id),
            format!("{:?}", s3[i].id)
        );
    }
}

#[test]
fn duplicate_known_section() {
    let payload: &[u8] = &[0x00];
    let data = build_wasm(&[(1, payload), (1, payload)]);
    let r1 = w1::sections::parse_module(&data);
    let r2 = w2::sections::parse_module(&data);
    let r3 = w3::sections::parse_module(&data);
    compare_three!("duplicate_known_is_err", r1.is_err(), r2.is_err(), r3.is_err());
}

#[test]
fn out_of_order_sections() {
    let payload: &[u8] = &[0x00];
    let data = build_wasm(&[(3, payload), (1, payload)]);
    let r1 = w1::sections::parse_module(&data);
    let r2 = w2::sections::parse_module(&data);
    let r3 = w3::sections::parse_module(&data);
    compare_three!("out_of_order_is_err", r1.is_err(), r2.is_err(), r3.is_err());
}

#[test]
fn invalid_section_id() {
    let payload: &[u8] = &[0x00];
    let data = build_wasm(&[(12, payload)]);
    let r1 = w1::sections::parse_module(&data);
    let r2 = w2::sections::parse_module(&data);
    let r3 = w3::sections::parse_module(&data);
    compare_three!("invalid_section_id_is_err", r1.is_err(), r2.is_err(), r3.is_err());
}

#[test]
fn truncated_payload() {
    // Header + section id 1 + varuint32 length=100 + only 5 bytes of payload
    let mut data = vec![0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00];
    data.push(1); // section id
    data.push(100); // payload_len = 100 (fits in one byte)
    data.extend_from_slice(&[0xAA; 5]); // only 5 bytes
    let r1 = w1::sections::parse_module(&data);
    let r2 = w2::sections::parse_module(&data);
    let r3 = w3::sections::parse_module(&data);
    compare_three!("truncated_payload_is_err", r1.is_err(), r2.is_err(), r3.is_err());
}

#[test]
fn empty_payload_sections() {
    let empty: &[u8] = &[];
    let sections: Vec<(u8, &[u8])> = (1u8..=11).map(|id| (id, empty as &[u8])).collect();
    let data = build_wasm(&sections);
    let r1 = w1::sections::parse_module(&data);
    let r2 = w2::sections::parse_module(&data);
    let r3 = w3::sections::parse_module(&data);
    compare_three!("empty_payload", format!("{:?}", r1), format!("{:?}", r2), format!("{:?}", r3));

    let s1 = r1.unwrap();
    let s2 = r2.unwrap();
    let s3 = r3.unwrap();
    compare_three!("empty_payload_count", s1.len(), s2.len(), s3.len());
    for i in 0..s1.len() {
        compare_three!(
            &format!("empty_payload_len_{}", i),
            s1[i].payload.len(),
            s2[i].payload.len(),
            s3[i].payload.len()
        );
    }
}

#[test]
fn lfsr_fuzz_sections() {
    let mut rng = Lfsr64::new(0xDEAD_BEEF_CAFE_1234);
    for round in 0..50 {
        let total_len = (rng.next() % 64) as usize + 8;
        let mut data = vec![0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00];
        for _ in 8..total_len {
            data.push(rng.next_u8());
        }
        let r1 = w1::sections::parse_module(&data);
        let r2 = w2::sections::parse_module(&data);
        let r3 = w3::sections::parse_module(&data);
        compare_three!(
            &format!("lfsr_fuzz_{}_is_ok", round),
            r1.is_ok(),
            r2.is_ok(),
            r3.is_ok()
        );
        if r1.is_ok() {
            let s1 = r1.unwrap();
            let s2 = r2.unwrap();
            let s3 = r3.unwrap();
            compare_three!(
                &format!("lfsr_fuzz_{}_count", round),
                s1.len(),
                s2.len(),
                s3.len()
            );
            for i in 0..s1.len() {
                compare_three!(
                    &format!("lfsr_fuzz_{}_id_{}", round, i),
                    format!("{:?}", s1[i].id),
                    format!("{:?}", s2[i].id),
                    format!("{:?}", s3[i].id)
                );
                compare_three!(
                    &format!("lfsr_fuzz_{}_payload_{}", round, i),
                    s1[i].payload,
                    s2[i].payload,
                    s3[i].payload
                );
            }
        }
    }
}
