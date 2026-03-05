/// Differential tests for Memory struct across w1, w2, w3.

use crate::helpers::Lfsr64;
use crate::compare_three;

const SEED: u64 = 0xCAFE_BABE_DEAD_BEEF;

#[test]
fn new_page_count() {
    for &(min, max) in &[(0, None), (1, None), (2, Some(4)), (0, Some(0)), (5, Some(10))] {
        let m1 = w1::memory::Memory::new(min, max);
        let m2 = w2::memory::Memory::new(min, max);
        let m3 = w3::memory::Memory::new(min, max);
        compare_three!(
            format!("page_count after new({}, {:?})", min, max),
            m1.page_count(), m2.page_count(), m3.page_count()
        );
        assert_eq!(m1.page_count(), min);
    }
}

#[test]
fn grow_success() {
    let mut m1 = w1::memory::Memory::new(1, Some(4));
    let mut m2 = w2::memory::Memory::new(1, Some(4));
    let mut m3 = w3::memory::Memory::new(1, Some(4));
    let r1 = m1.grow(2);
    let r2 = m2.grow(2);
    let r3 = m3.grow(2);
    compare_three!("grow(2) return", r1, r2, r3);
    assert_eq!(r1, 1); // old page count
    compare_three!("page_count after grow", m1.page_count(), m2.page_count(), m3.page_count());
    assert_eq!(m1.page_count(), 3);
}

#[test]
fn grow_to_max() {
    let mut m1 = w1::memory::Memory::new(2, Some(3));
    let mut m2 = w2::memory::Memory::new(2, Some(3));
    let mut m3 = w3::memory::Memory::new(2, Some(3));
    // Grow exactly to max
    let r1 = m1.grow(1);
    let r2 = m2.grow(1);
    let r3 = m3.grow(1);
    compare_three!("grow to max", r1, r2, r3);
    assert_eq!(r1, 2);
    // Exceed max
    let f1 = m1.grow(1);
    let f2 = m2.grow(1);
    let f3 = m3.grow(1);
    compare_three!("grow past max", f1, f2, f3);
    assert_eq!(f1, -1);
}

#[test]
fn grow_zero_delta() {
    let mut m1 = w1::memory::Memory::new(1, None);
    let mut m2 = w2::memory::Memory::new(1, None);
    let mut m3 = w3::memory::Memory::new(1, None);
    let r1 = m1.grow(0);
    let r2 = m2.grow(0);
    let r3 = m3.grow(0);
    compare_three!("grow(0)", r1, r2, r3);
    assert_eq!(r1, 1);
    assert_eq!(m1.page_count(), 1);
}

#[test]
fn grow_overflow_returns_neg1() {
    let mut m1 = w1::memory::Memory::new(1, None);
    let mut m2 = w2::memory::Memory::new(1, None);
    let mut m3 = w3::memory::Memory::new(1, None);
    let r1 = m1.grow(u32::MAX);
    let r2 = m2.grow(u32::MAX);
    let r3 = m3.grow(u32::MAX);
    compare_three!("grow(u32::MAX) overflow", r1, r2, r3);
    assert_eq!(r1, -1);
}

#[test]
fn grow_hard_cap() {
    // No explicit max, but try to exceed 65536 pages
    let mut m1 = w1::memory::Memory::new(0, None);
    let mut m2 = w2::memory::Memory::new(0, None);
    let mut m3 = w3::memory::Memory::new(0, None);
    let r1 = m1.grow(65537);
    let r2 = m2.grow(65537);
    let r3 = m3.grow(65537);
    compare_three!("grow past hard cap", r1, r2, r3);
    assert_eq!(r1, -1);
}

#[test]
fn write_read_bytes_roundtrip() {
    let mut m1 = w1::memory::Memory::new(1, None);
    let mut m2 = w2::memory::Memory::new(1, None);
    let mut m3 = w3::memory::Memory::new(1, None);
    let data = b"hello wasm";
    m1.write_bytes(100, data).unwrap();
    m2.write_bytes(100, data).unwrap();
    m3.write_bytes(100, data).unwrap();
    let r1 = m1.read_bytes(100, data.len() as u32).unwrap();
    let r2 = m2.read_bytes(100, data.len() as u32).unwrap();
    let r3 = m3.read_bytes(100, data.len() as u32).unwrap();
    compare_three!("read_bytes roundtrip", r1, r2, r3);
    assert_eq!(r1, data);
}

#[test]
fn read_write_bytes_out_of_bounds() {
    let m1 = w1::memory::Memory::new(1, None);
    let m2 = w2::memory::Memory::new(1, None);
    let m3 = w3::memory::Memory::new(1, None);
    // Read past end
    let r1 = m1.read_bytes(65530, 10);
    let r2 = m2.read_bytes(65530, 10);
    let r3 = m3.read_bytes(65530, 10);
    compare_three!("read_bytes oob", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
    // Write past end
    let mut m1 = w1::memory::Memory::new(1, None);
    let mut m2 = w2::memory::Memory::new(1, None);
    let mut m3 = w3::memory::Memory::new(1, None);
    let r1 = m1.write_bytes(65530, &[0u8; 10]);
    let r2 = m2.write_bytes(65530, &[0u8; 10]);
    let r3 = m3.write_bytes(65530, &[0u8; 10]);
    compare_three!("write_bytes oob", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn zero_page_memory_all_oob() {
    let m1 = w1::memory::Memory::new(0, Some(0));
    let m2 = w2::memory::Memory::new(0, Some(0));
    let m3 = w3::memory::Memory::new(0, Some(0));
    compare_three!("zero-page page_count", m1.page_count(), m2.page_count(), m3.page_count());
    assert_eq!(m1.page_count(), 0);
    let r1 = m1.read_bytes(0, 1);
    let r2 = m2.read_bytes(0, 1);
    let r3 = m3.read_bytes(0, 1);
    compare_three!("zero-page read oob", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn typed_u8_roundtrip() {
    let mut m1 = w1::memory::Memory::new(1, None);
    let mut m2 = w2::memory::Memory::new(1, None);
    let mut m3 = w3::memory::Memory::new(1, None);
    m1.write_u8(0, 0xAB).unwrap();
    m2.write_u8(0, 0xAB).unwrap();
    m3.write_u8(0, 0xAB).unwrap();
    compare_three!("read_u8", m1.read_u8(0).unwrap(), m2.read_u8(0).unwrap(), m3.read_u8(0).unwrap());
    m1.write_i8(1, -42).unwrap();
    m2.write_i8(1, -42).unwrap();
    m3.write_i8(1, -42).unwrap();
    compare_three!("read_i8", m1.read_i8(1).unwrap(), m2.read_i8(1).unwrap(), m3.read_i8(1).unwrap());
}

#[test]
fn typed_16_32_64_roundtrip() {
    let mut m1 = w1::memory::Memory::new(1, None);
    let mut m2 = w2::memory::Memory::new(1, None);
    let mut m3 = w3::memory::Memory::new(1, None);
    let off = 0u32;
    m1.write_u16_le(off, 0x1234).unwrap(); m2.write_u16_le(off, 0x1234).unwrap(); m3.write_u16_le(off, 0x1234).unwrap();
    compare_three!("u16", m1.read_u16_le(off).unwrap(), m2.read_u16_le(off).unwrap(), m3.read_u16_le(off).unwrap());
    m1.write_i16_le(off, -1000).unwrap(); m2.write_i16_le(off, -1000).unwrap(); m3.write_i16_le(off, -1000).unwrap();
    compare_three!("i16", m1.read_i16_le(off).unwrap(), m2.read_i16_le(off).unwrap(), m3.read_i16_le(off).unwrap());
    m1.write_u32_le(off, 0xDEADBEEF).unwrap(); m2.write_u32_le(off, 0xDEADBEEF).unwrap(); m3.write_u32_le(off, 0xDEADBEEF).unwrap();
    compare_three!("u32", m1.read_u32_le(off).unwrap(), m2.read_u32_le(off).unwrap(), m3.read_u32_le(off).unwrap());
    m1.write_i32_le(off, -123456).unwrap(); m2.write_i32_le(off, -123456).unwrap(); m3.write_i32_le(off, -123456).unwrap();
    compare_three!("i32", m1.read_i32_le(off).unwrap(), m2.read_i32_le(off).unwrap(), m3.read_i32_le(off).unwrap());
    m1.write_u64_le(off, 0xCAFEBABE_12345678).unwrap(); m2.write_u64_le(off, 0xCAFEBABE_12345678).unwrap(); m3.write_u64_le(off, 0xCAFEBABE_12345678).unwrap();
    compare_three!("u64", m1.read_u64_le(off).unwrap(), m2.read_u64_le(off).unwrap(), m3.read_u64_le(off).unwrap());
    m1.write_i64_le(off, -99999999999).unwrap(); m2.write_i64_le(off, -99999999999).unwrap(); m3.write_i64_le(off, -99999999999).unwrap();
    compare_three!("i64", m1.read_i64_le(off).unwrap(), m2.read_i64_le(off).unwrap(), m3.read_i64_le(off).unwrap());
}

#[test]
fn typed_float_roundtrip() {
    let mut m1 = w1::memory::Memory::new(1, None);
    let mut m2 = w2::memory::Memory::new(1, None);
    let mut m3 = w3::memory::Memory::new(1, None);
    m1.write_f32_le(0, 3.14).unwrap(); m2.write_f32_le(0, 3.14).unwrap(); m3.write_f32_le(0, 3.14).unwrap();
    compare_three!("f32 bits", m1.read_f32_le(0).unwrap().to_bits(), m2.read_f32_le(0).unwrap().to_bits(), m3.read_f32_le(0).unwrap().to_bits());
    m1.write_f64_le(8, -2.71828).unwrap(); m2.write_f64_le(8, -2.71828).unwrap(); m3.write_f64_le(8, -2.71828).unwrap();
    compare_three!("f64 bits", m1.read_f64_le(8).unwrap().to_bits(), m2.read_f64_le(8).unwrap().to_bits(), m3.read_f64_le(8).unwrap().to_bits());
}

#[test]
fn boundary_offset_read_write() {
    let page_size: u32 = 65536;
    let mut m1 = w1::memory::Memory::new(1, None);
    let mut m2 = w2::memory::Memory::new(1, None);
    let mut m3 = w3::memory::Memory::new(1, None);
    // Last byte of page
    m1.write_u8(page_size - 1, 0xFF).unwrap();
    m2.write_u8(page_size - 1, 0xFF).unwrap();
    m3.write_u8(page_size - 1, 0xFF).unwrap();
    compare_three!("boundary u8", m1.read_u8(page_size - 1).unwrap(), m2.read_u8(page_size - 1).unwrap(), m3.read_u8(page_size - 1).unwrap());
    // u32 at last 4 bytes
    m1.write_u32_le(page_size - 4, 0x12345678).unwrap();
    m2.write_u32_le(page_size - 4, 0x12345678).unwrap();
    m3.write_u32_le(page_size - 4, 0x12345678).unwrap();
    compare_three!("boundary u32", m1.read_u32_le(page_size - 4).unwrap(), m2.read_u32_le(page_size - 4).unwrap(), m3.read_u32_le(page_size - 4).unwrap());
    // One byte past end should fail
    let r1 = m1.read_u8(page_size);
    let r2 = m2.read_u8(page_size);
    let r3 = m3.read_u8(page_size);
    compare_three!("past boundary oob", r1.is_err(), r2.is_err(), r3.is_err());
    assert!(r1.is_err());
}

#[test]
fn randomized_write_read() {
    let mut rng1 = Lfsr64::new(SEED);
    let mut m1 = w1::memory::Memory::new(1, None);
    let mut m2 = w2::memory::Memory::new(1, None);
    let mut m3 = w3::memory::Memory::new(1, None);
    for i in 0..50 {
        let off = (rng1.next_u32() % 65500) as u32;
        let val = rng1.next_u32();
        m1.write_u32_le(off, val).unwrap();
        m2.write_u32_le(off, val).unwrap();
        m3.write_u32_le(off, val).unwrap();
        compare_three!(
            format!("random write/read iter {}", i),
            m1.read_u32_le(off).unwrap(),
            m2.read_u32_le(off).unwrap(),
            m3.read_u32_le(off).unwrap()
        );
    }
}
