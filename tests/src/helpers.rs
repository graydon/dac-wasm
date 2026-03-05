/// Common test helpers for differential testing of w1, w2, w3.

/// A 64-bit Galois LFSR pseudo-random number generator.
/// Deterministic given a seed — use a constant seed for reproducible tests.
pub struct Lfsr64 {
    state: u64,
}

impl Lfsr64 {
    /// Create a new LFSR with the given seed. Panics if seed is 0.
    pub fn new(seed: u64) -> Self {
        assert!(seed != 0, "LFSR seed must be non-zero");
        Lfsr64 { state: seed }
    }

    /// Advance the LFSR and return the next 64-bit value.
    pub fn next(&mut self) -> u64 {
        let mut s = self.state;
        let bit = s & 1;
        s >>= 1;
        if bit != 0 {
            // Polynomial: x^64 + x^63 + x^61 + x^60 + 1
            s ^= 0xD800_0000_0000_0000;
        }
        self.state = s;
        s
    }

    /// Return a random u8.
    pub fn next_u8(&mut self) -> u8 {
        self.next() as u8
    }

    /// Return a random u32.
    pub fn next_u32(&mut self) -> u32 {
        self.next() as u32
    }

    /// Return a random i32.
    pub fn next_i32(&mut self) -> i32 {
        self.next() as i32
    }

    /// Return a random i64.
    pub fn next_i64(&mut self) -> i64 {
        self.next() as i64
    }

    /// Return a random f32 (reinterpreted from bits).
    pub fn next_f32(&mut self) -> f32 {
        f32::from_bits(self.next_u32())
    }

    /// Return a random f64 (reinterpreted from bits).
    pub fn next_f64(&mut self) -> f64 {
        f64::from_bits(self.next())
    }
}

/// Compare three values (by their Debug representation) and assert they are
/// all identical.  Works across distinct types from w1/w2/w3 because it
/// compares formatted strings.
#[macro_export]
macro_rules! compare_three {
    ($label:expr, $v1:expr, $v2:expr, $v3:expr) => {{
        let a = format!("{:?}", $v1);
        let b = format!("{:?}", $v2);
        let c = format!("{:?}", $v3);
        assert!(
            a == b && b == c,
            "{}: w1={}, w2={}, w3={}",
            $label, a, b, c
        );
    }};
}
