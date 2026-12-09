#![no_std]

use subtle::{Choice, ConditionallySelectable, ConstantTimeEq};
use zeroize::Zeroize;

/// Irreducible polynomial x^4 + x + 1 over GF(2): 0b1_0011 = 0x13.
const F16_POLY_MOD: u8 = 0x13;

/// Element of GF(16) = GF(2)[x]/(x^4 + x + 1), stored in the low 4 bits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Zeroize)]
pub struct F16(u8);

impl F16 {
    pub const ZERO: Self = Self(0);
    pub const ONE: Self = Self(1);

    /// Creates a new `F16` element by masking to the low 4 bits.
    #[inline]
    pub const fn new(val: u8) -> Self {
        Self(val & 0x0F)
    }

    /// Returns the raw value in `0..=15`.
    #[inline]
    pub const fn value(self) -> u8 {
        self.0 & 0x0F
    }

    /// GF(16) addition (bitwise XOR).
    #[inline]
    pub const fn add(self, rhs: Self) -> Self {
        Self((self.0 ^ rhs.0) & 0x0F)
    }

    /// GF(16) multiplication modulo x^4 + x + 1.
    #[inline]
    pub const fn mul(self, rhs: Self) -> Self {
        let mut a = self.0 & 0x0F;
        let mut b = rhs.0 & 0x0F;
        let mut acc: u8 = 0;

        let mut i = 0;
        while i < 4 {
            if (b & 1) != 0 {
                acc ^= a;
            }
            let carry = a & 0x08;
            a = (a << 1) & 0x0F;
            if carry != 0 {
                a ^= F16_POLY_MOD & 0x0F;
            }
            b >>= 1;
            i += 1;
        }

        Self(acc & 0x0F)
    }

    /// GF(16) squaring: x -> x^2 (linear map in characteristic 2).
    #[inline]
    pub const fn square(self) -> Self {
        self.mul(self)
    }

    /// GF(16) multiplicative inverse via Fermat's little theorem: a^(15 - 1) = a^14.
    /// Returns `F16::ZERO` if `self == F16::ZERO`.
    #[inline]
    pub const fn inv(self) -> Self {
        let a2 = self.square();      // a^2
        let a4 = a2.square();        // a^4
        let a6 = a4.mul(a2);         // a^6
        let a8 = a4.square();        // a^8
        let a14 = a8.mul(a6);        // a^14
        Self(a14.0 & 0x0F)
    }
}

impl ConstantTimeEq for F16 {
    #[inline]
    fn ct_eq(&self, other: &Self) -> Choice {
        self.0.ct_eq(&other.0)
    }
}

impl ConditionallySelectable for F16 {
    #[inline]
    fn conditional_select(a: &Self, b: &Self, choice: Choice) -> Self {
        Self(u8::conditional_select(&a.0, &b.0, choice) & 0x0F)
    }
}

/// Evaluates a quadratic form `x^T * A * y` over `GF(16)` for `N`-element vectors `x` and `y`
/// and an `N x N` row-major matrix `a`.
pub fn eval_bilinear_f16<const N: usize>(x: &[F16; N], a: &[F16], y: &[F16; N]) -> F16 {
    assert_eq!(a.len(), N * N);
    let mut total = F16::ZERO;

    for (i, &xi) in x.iter().enumerate() {
        if xi.value() == 0 {
            continue;
        }
        let row_offset = i * N;
        let mut row_acc = F16::ZERO;
        for (j, &yj) in y.iter().enumerate() {
            let term = a[row_offset + j].mul(yj);
            row_acc = row_acc.add(term);
        }
        total = total.add(xi.mul(row_acc));
    }

    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f16_field_axioms() {
        for a_raw in 0u8..16 {
            let a = F16::new(a_raw);
            assert_eq!(a.add(F16::ZERO), a);
            assert_eq!(a.add(a), F16::ZERO);
            assert_eq!(a.mul(F16::ONE), a);
            assert_eq!(a.mul(F16::ZERO), F16::ZERO);

            if a_raw != 0 {
                let inv = a.inv();
                assert_eq!(a.mul(inv), F16::ONE, "failed inverse for {}", a_raw);
            }
        }
    }

    #[test]
    fn bilinear_form_matches_manual_sum() {
        let x = [F16::new(3), F16::new(7)];
        let y = [F16::new(5), F16::new(11)];
        // 2x2 matrix A in row-major order
        let a = [
            F16::new(2), F16::new(1),
            F16::new(4), F16::new(9),
        ];

        let got = eval_bilinear_f16(&x, &a, &y);

        // Manual calculation:
        // x0*(a00*y0 + a01*y1) + x1*(a10*y0 + a11*y1)
        let r0 = a[0].mul(y[0]).add(a[1].mul(y[1]));
        let r1 = a[2].mul(y[0]).add(a[3].mul(y[1]));
        let expected = x[0].mul(r0).add(x[1].mul(r1));

        assert_eq!(got, expected);
    }
}
