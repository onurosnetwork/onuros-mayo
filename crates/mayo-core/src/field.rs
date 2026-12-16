//! Finite Field F_16 (GF(2^4) = GF(2)[x] / (x^4 + x + 1))
//!
//! High-performance constant-time Galois field arithmetic for MAYO-3.

use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

/// An element of the finite field GF(16), stored in the low 4 bits of a u8.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GF16(pub u8);

impl core::fmt::Debug for GF16 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "GF16({:x})", self.0)
    }
}

/// Precomputed multiplication table for GF(16): (a * b)
/// Generated using polynomial modulus x^4 + x + 1 (0x13).
#[cfg(test)]
const MUL_TABLE: [[u8; 16]; 16] = [
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
    [0, 2, 4, 6, 8, 10, 12, 14, 3, 1, 7, 5, 11, 9, 15, 13],
    [0, 3, 6, 5, 12, 15, 10, 9, 11, 8, 13, 14, 7, 4, 1, 2],
    [0, 4, 8, 12, 3, 7, 11, 15, 6, 2, 14, 10, 5, 1, 13, 9],
    [0, 5, 10, 15, 7, 2, 13, 8, 14, 11, 4, 1, 9, 12, 3, 6],
    [0, 6, 12, 10, 11, 13, 7, 1, 5, 3, 9, 15, 14, 8, 2, 4],
    [0, 7, 14, 9, 15, 8, 1, 6, 13, 10, 3, 4, 2, 5, 12, 11],
    [0, 8, 3, 11, 6, 14, 5, 13, 12, 4, 15, 7, 10, 2, 9, 1],
    [0, 9, 1, 8, 2, 11, 3, 10, 4, 13, 5, 12, 6, 15, 7, 14],
    [0, 10, 7, 13, 14, 4, 9, 3, 15, 5, 8, 2, 1, 11, 6, 12],
    [0, 11, 5, 14, 10, 1, 15, 4, 7, 12, 2, 9, 13, 6, 8, 3],
    [0, 12, 11, 7, 5, 9, 14, 2, 10, 6, 1, 13, 15, 3, 4, 8],
    [0, 13, 9, 4, 1, 12, 8, 5, 2, 15, 11, 6, 3, 14, 10, 7],
    [0, 14, 15, 1, 13, 3, 2, 12, 9, 7, 6, 8, 4, 10, 11, 5],
    [0, 15, 13, 2, 9, 6, 4, 11, 1, 14, 12, 3, 8, 7, 5, 10],
];

impl GF16 {
    pub const ZERO: Self = Self(0);
    pub const ONE: Self = Self(1);

    #[inline(always)]
    pub const fn new(val: u8) -> Self {
        Self(val & 0x0F)
    }

    #[inline(always)]
    pub const fn value(self) -> u8 {
        self.0
    }

    /// Returns a branchable boolean; do not use this predicate on secret values.
    #[inline(always)]
    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    /// Computes the multiplicative inverse with fixed-operation exponentiation.
    /// Zero maps to zero; no secret-indexed lookup is used.
    #[inline(always)]
    pub const fn inv(self) -> Self {
        let a2 = self.mul_ct(self);
        let a4 = a2.mul_ct(a2);
        let a6 = a4.mul_ct(a2);
        let a8 = a4.mul_ct(a4);
        a8.mul_ct(a6)
    }

    /// Constant-time select. The caller must provide a canonical 0-or-1 choice.
    #[inline(always)]
    pub const fn select(a: Self, b: Self, choice: u8) -> Self {
        let mask = 0u8.wrapping_sub(choice & 1);
        Self((a.0 & mask) | (b.0 & !mask))
    }

    /// Fixed-iteration, branch-free GF(16) multiplication.
    #[inline(always)]
    const fn mul_ct(self, rhs: Self) -> Self {
        let mut a = self.0 & 0x0F;
        let mut b = rhs.0 & 0x0F;
        let mut acc = 0u8;
        let mut i = 0;
        while i < 4 {
            let bit_mask = 0u8.wrapping_sub(b & 1);
            acc ^= a & bit_mask;
            let carry = (a >> 3) & 1;
            a = (a << 1) & 0x0F;
            let reduce_mask = 0u8.wrapping_sub(carry);
            a ^= 0x03 & reduce_mask;
            b >>= 1;
            i += 1;
        }
        Self(acc & 0x0F)
    }
}

#[allow(clippy::suspicious_arithmetic_impl)]
impl Add for GF16 {
    type Output = Self;
    #[inline(always)]
    fn add(self, rhs: Self) -> Self {
        Self(self.0 ^ rhs.0)
    }
}

#[allow(clippy::suspicious_op_assign_impl)]
impl AddAssign for GF16 {
    #[inline(always)]
    fn add_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
    }
}

#[allow(clippy::suspicious_arithmetic_impl)]
impl Sub for GF16 {
    type Output = Self;
    #[inline(always)]
    fn sub(self, rhs: Self) -> Self {
        Self(self.0 ^ rhs.0) // Addition and subtraction are identical in characteristic 2
    }
}

#[allow(clippy::suspicious_op_assign_impl)]
impl SubAssign for GF16 {
    #[inline(always)]
    fn sub_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
    }
}

impl Neg for GF16 {
    type Output = Self;
    #[inline(always)]
    fn neg(self) -> Self {
        self // Negation is identity in characteristic 2
    }
}

impl Mul for GF16 {
    type Output = Self;
    #[inline(always)]
    fn mul(self, rhs: Self) -> Self {
        self.mul_ct(rhs)
    }
}

impl MulAssign for GF16 {
    #[inline(always)]
    fn mul_assign(&mut self, rhs: Self) {
        self.0 = (*self * rhs).0;
    }
}

#[allow(clippy::suspicious_arithmetic_impl)]
impl Div for GF16 {
    type Output = Self;
    #[inline(always)]
    fn div(self, rhs: Self) -> Self {
        self * rhs.inv()
    }
}

impl DivAssign for GF16 {
    #[inline(always)]
    fn div_assign(&mut self, rhs: Self) {
        *self = *self / rhs;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_addition_properties() {
        for a in 0..16 {
            let x = GF16::new(a);
            assert_eq!(x + GF16::ZERO, x);
            assert_eq!(x + x, GF16::ZERO); // Characteristic 2: x + x = 0
        }
    }

    #[test]
    fn test_multiplication_properties() {
        for a in 0..16 {
            let x = GF16::new(a);
            assert_eq!(x * GF16::ZERO, GF16::ZERO);
            assert_eq!(x * GF16::ONE, x);
            if a > 0 {
                assert_eq!(x * x.inv(), GF16::ONE, "Inversion failed for {a}");
            }
        }
    }

    #[test]
    fn branchless_multiplication_matches_reference_table() {
        for a in 0u8..16 {
            for b in 0u8..16 {
                assert_eq!(
                    (GF16::new(a) * GF16::new(b)).value(),
                    MUL_TABLE[a as usize][b as usize]
                );
            }
        }
    }

    #[test]
    fn multiplication_assignment_matches_constant_time_multiplication() {
        for a in 0u8..16 {
            for b in 0u8..16 {
                let mut assigned = GF16::new(a);
                assigned *= GF16::new(b);
                assert_eq!(assigned, GF16::new(a) * GF16::new(b));
            }
        }
    }

    #[test]
    fn test_distributivity() {
        for a in 0..16 {
            for b in 0..16 {
                for c in 0..16 {
                    let x = GF16::new(a);
                    let y = GF16::new(b);
                    let z = GF16::new(c);
                    assert_eq!(x * (y + z), (x * y) + (x * z));
                }
            }
        }
    }
}
