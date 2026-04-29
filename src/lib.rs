#[derive(Debug, Clone, Copy)]
pub struct FixedPoint<const FRAC_BITS: u8>(i8);

impl<const FRAC_BITS: u8> FixedPoint<FRAC_BITS> {
    const FIXED_POINT_BITS: u8 = (size_of::<FixedPoint<FRAC_BITS>>() << 3) as u8;
    const FIXED_POINT_INT_BITS: u8 = Self::FIXED_POINT_BITS - FRAC_BITS;
    const FIXED_POINT_INT_MASK: i8 = ((1 << Self::FIXED_POINT_INT_BITS) - 1) << FRAC_BITS;
    const FIXED_POINT_FRAC_MASK: i8 = (1 << FRAC_BITS) - 1;
    const FIXED_POINT_SCALE_FACTOR: i8 = 1 << FRAC_BITS;
    const FIXED_POINT_VAL_1: i8 = 1 << FRAC_BITS;
    const FIXED_POINT_VAL_HALF: i8 = (1 << FRAC_BITS) >> 1;
    const MAX: Self = Self(i8::MAX);
    const MIN: Self = Self(i8::MIN);

    /// This is assuming chip is using 2's complement
    /// arithmetic.
    pub fn abs(self) -> Self {
        if !self.is_negative() {
            return self;
        }

        // 2's complement representation is 1's complement plus 1
        Self(!self.0 + 1)
    }

    pub fn floor(self) -> Self {
        Self(Self::FIXED_POINT_INT_MASK & self.0)
    }

    /// Rounds towards 0
    pub fn trunc(self) -> Self {
        if self.is_negative() && self.has_fraction() {
            return Self((Self::FIXED_POINT_INT_MASK & self.0) + Self::FIXED_POINT_VAL_1);
        }

        self.floor()
    }

    pub fn ceil(self) -> Self {
        if !self.has_fraction() {
            return self;
        }

        Self(self.floor().0 + Self::FIXED_POINT_VAL_1)
    }

    /// nearest interger
    /// if fractional part is >= .5, round up; otherwise, round down
    pub fn round(self) -> Self {
        let frac = self.frac();
        if frac.0 >= Self::FIXED_POINT_VAL_HALF {
            if self.is_negative() {
                return self.floor();
            }

            return self.ceil();
        }

        if self.is_negative() {
            return self.ceil();
        }

        self.floor()
    }

    pub fn is_negative(self) -> bool {
        let res = (self.0 >> (Self::FIXED_POINT_BITS - 1)) & 1;

        if res == 0 {
            return false;
        }

        true
    }

    pub fn has_fraction(&self) -> bool {
        if (self.0 & Self::FIXED_POINT_FRAC_MASK) == 0 {
            return false;
        }

        true
    }

    pub fn frac(self) -> Self {
        Self(self.abs().0 & Self::FIXED_POINT_FRAC_MASK)
    }
}

impl<const FRAC_BITS: u8> TryFrom<f32> for FixedPoint<FRAC_BITS> {
    type Error = ();
    fn try_from(fp: f32) -> Result<Self, Self::Error> {
        if fp.is_nan() || fp.is_infinite() {
            return Err(());
        }

        let scaled = fp * Self::FIXED_POINT_SCALE_FACTOR as f32;
        Ok(FixedPoint(scaled as i8))
    }
}

impl<const FRAC_BITS: u8> From<i8> for FixedPoint<FRAC_BITS> {
    fn from(fp: i8) -> Self {
        let (scaled, overflowed) = fp.overflowing_mul(Self::FIXED_POINT_SCALE_FACTOR);
        assert!(!overflowed, "overflowed :(");
        FixedPoint(scaled)
    }
}

impl<const FRAC_BITS: u8> std::fmt::Display for FixedPoint<FRAC_BITS> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let raw = self.0 as i16;
        let scale = Self::FIXED_POINT_SCALE_FACTOR as i16;
        let abs_raw = raw.abs();
        let int_part = abs_raw >> FRAC_BITS;
        let mut frac_raw = abs_raw & (scale - 1);

        if self.is_negative() {
            write!(f, "-")?;
        }

        write!(f, "{int_part}")?;

        match f.precision() {
            Some(precision) => {
                if precision > 0 {
                    write!(f, ".")?;
                    for _ in 0..precision {
                        frac_raw *= 10;
                        write!(f, "{}", frac_raw / scale)?;
                        frac_raw %= scale;
                    }
                }
            }
            None => {
                if frac_raw != 0 {
                    write!(f, ".")?;
                    while frac_raw != 0 {
                        frac_raw *= 10;
                        write!(f, "{}", frac_raw / scale)?;
                        frac_raw %= scale;
                    }
                }
            }
        }

        Ok(())
    }
}

impl<const FRAC_BITS: u8> std::ops::Add<FixedPoint<FRAC_BITS>> for FixedPoint<FRAC_BITS> {
    type Output = FixedPoint<FRAC_BITS>;
    fn add(self, rhs: FixedPoint<FRAC_BITS>) -> Self::Output {
        let result = (self.0 as i16) + (rhs.0 as i16);
        if result > Self::MAX.0 as i16 || result < Self::MIN.0 as i16 {
            panic!(
                "addition overflow for fixed point with {} frac bits",
                FRAC_BITS
            );
        }
        Self(result as i8)
    }
}

impl<const FRAC_BITS: u8> std::ops::Sub<FixedPoint<FRAC_BITS>> for FixedPoint<FRAC_BITS> {
    type Output = FixedPoint<FRAC_BITS>;
    fn sub(self, rhs: FixedPoint<FRAC_BITS>) -> Self::Output {
        let result = (self.0 as i16) - (rhs.0 as i16);
        if result < Self::MIN.0 as i16 {
            panic!(
                "subtraction overflow for fixed point with {} frac bits",
                FRAC_BITS
            );
        }
        Self(result as i8)
    }
}

impl<const FRAC_BITS: u8> std::ops::Mul<FixedPoint<FRAC_BITS>> for FixedPoint<FRAC_BITS> {
    type Output = FixedPoint<FRAC_BITS>;
    fn mul(self, rhs: FixedPoint<FRAC_BITS>) -> Self::Output {
        let result = (self.0 as i16) * (rhs.0 as i16);
        if result > Self::MAX.0 as i16 || result < Self::MIN.0 as i16 {
            panic!(
                "multiplication overflow for fixed point with {} frac bits",
                FRAC_BITS
            )
        }
        FixedPoint((result >> FRAC_BITS) as i8)
    }
}

impl<const FRAC_BITS: u8> std::ops::Div<FixedPoint<FRAC_BITS>> for FixedPoint<FRAC_BITS> {
    type Output = FixedPoint<FRAC_BITS>;
    fn div(self, rhs: FixedPoint<FRAC_BITS>) -> Self::Output {
        if rhs.0 == 0 {
            panic!("attempted to divide by zero")
        }
        let scaled = (self.0 as i16) << FRAC_BITS;
        FixedPoint((scaled / rhs.0 as i16) as i8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const FRAC_2: u8 = 2u8;

    #[test]
    fn test_has_fraction() {
        let fp = FixedPoint::<FRAC_2>::from(10);
        assert!(!fp.has_fraction());
        let fp = FixedPoint::<FRAC_2>::try_from(10.5).unwrap();
        assert!(fp.has_fraction());
    }

    #[test]
    fn test_fraction() {
        let fp = FixedPoint::<FRAC_2>::from(10);
        assert_eq!(fp.frac().0, 0);
        let fp = FixedPoint::<FRAC_2>::try_from(10.5).unwrap();
        assert_eq!(fp.frac().0, 2);
        let fp = FixedPoint::<FRAC_2>::try_from(3.75).unwrap();
        assert_eq!(fp.frac().0, 3);
    }

    #[test]
    fn test_is_negative() {
        let fp = FixedPoint::<FRAC_2>::from(-10);
        assert!(fp.is_negative());
        let fp = FixedPoint::<FRAC_2>::from(10);
        assert!(!fp.is_negative());
    }

    #[test]
    fn test_abs() {
        let fp = FixedPoint::<FRAC_2>::from(-10);
        assert_eq!(
            fp.abs().0,
            10 * FixedPoint::<FRAC_2>::FIXED_POINT_SCALE_FACTOR
        );
        let fp = FixedPoint::<FRAC_2>::from(10);
        assert_eq!(
            fp.abs().0,
            10 * FixedPoint::<FRAC_2>::FIXED_POINT_SCALE_FACTOR
        );
    }

    #[test]
    fn test_truncation() {
        let fp = FixedPoint::<FRAC_2>::try_from(10.5).unwrap();
        assert_eq!(
            fp.0,
            (10.5_f32 * FixedPoint::<FRAC_2>::FIXED_POINT_SCALE_FACTOR as f32) as i8
        );
        assert_eq!(
            fp.trunc().0,
            10 * FixedPoint::<FRAC_2>::FIXED_POINT_SCALE_FACTOR
        );
    }

    #[test]
    fn test_floor() {
        let fp = FixedPoint::<FRAC_2>::try_from(10.5).unwrap();
        assert_eq!(
            fp.0,
            (10.5_f32 * FixedPoint::<FRAC_2>::FIXED_POINT_SCALE_FACTOR as f32) as i8
        );
        assert_eq!(
            fp.floor().0,
            10 * FixedPoint::<FRAC_2>::FIXED_POINT_SCALE_FACTOR
        );
        let fp = FixedPoint::<FRAC_2>::try_from(10.75).unwrap();
        assert_eq!(
            fp.0,
            (10.75_f32 * FixedPoint::<FRAC_2>::FIXED_POINT_SCALE_FACTOR as f32) as i8
        );
        assert_eq!(
            fp.floor().0,
            10 * FixedPoint::<FRAC_2>::FIXED_POINT_SCALE_FACTOR
        );
        let fp = FixedPoint::<FRAC_2>::try_from(-10.75).unwrap();
        assert_eq!(
            fp.floor().0,
            -11 * FixedPoint::<FRAC_2>::FIXED_POINT_SCALE_FACTOR
        );
    }

    #[test]
    fn test_round() {
        let fp = FixedPoint::<FRAC_2>::try_from(10.5).unwrap();
        assert_eq!(
            fp.0,
            (10.5_f32 * FixedPoint::<FRAC_2>::FIXED_POINT_SCALE_FACTOR as f32) as i8
        );
        assert_eq!(
            fp.round().0,
            11 * FixedPoint::<FRAC_2>::FIXED_POINT_SCALE_FACTOR
        );
        let fp = FixedPoint::<FRAC_2>::try_from(10.75).unwrap();
        assert_eq!(
            fp.round().0,
            11 * FixedPoint::<FRAC_2>::FIXED_POINT_SCALE_FACTOR
        );
        let fp = FixedPoint::<FRAC_2>::try_from(-10.75).unwrap();
        assert_eq!(
            fp.round().0,
            -11 * FixedPoint::<FRAC_2>::FIXED_POINT_SCALE_FACTOR
        );
        let fp = FixedPoint::<3>::try_from(10.125).unwrap();
        assert_eq!(fp.round().0, 10 * FixedPoint::<3>::FIXED_POINT_SCALE_FACTOR);
    }

    #[test]
    fn test_ceil() {
        let fp = FixedPoint::<FRAC_2>::try_from(10.5).unwrap();
        assert_eq!(
            fp.0,
            (10.5_f32 * FixedPoint::<FRAC_2>::FIXED_POINT_SCALE_FACTOR as f32) as i8
        );
        assert_eq!(
            fp.ceil().0,
            11 * FixedPoint::<FRAC_2>::FIXED_POINT_SCALE_FACTOR
        );
        let fp = FixedPoint::<FRAC_2>::try_from(10.75).unwrap();
        assert_eq!(
            fp.ceil().0,
            11 * FixedPoint::<FRAC_2>::FIXED_POINT_SCALE_FACTOR
        );
        let fp = FixedPoint::<FRAC_2>::try_from(-10.75).unwrap();
        assert_eq!(
            fp.ceil().0,
            -10 * FixedPoint::<FRAC_2>::FIXED_POINT_SCALE_FACTOR
        );
        let fp = FixedPoint::<3>::try_from(10.125).unwrap();
        assert_eq!(fp.ceil().0, 11 * FixedPoint::<3>::FIXED_POINT_SCALE_FACTOR);
    }

    #[test]
    fn test_add() {
        let fp1 = FixedPoint::<FRAC_2>::from(10);
        let fp2 = FixedPoint::<FRAC_2>::from(20);
        let result = fp1 + fp2;
        assert_eq!(
            result.0,
            30 * FixedPoint::<FRAC_2>::FIXED_POINT_SCALE_FACTOR
        );

        let fp1 = FixedPoint::<FRAC_2>::try_from(5.5).unwrap();
        let fp2 = FixedPoint::<FRAC_2>::try_from(3.5).unwrap();
        let result = fp1 + fp2;
        assert_eq!(
            result.0,
            (9.0 * FixedPoint::<FRAC_2>::FIXED_POINT_SCALE_FACTOR as f32) as i8
        );
    }

    #[test]
    #[should_panic]
    fn test_add_overflow() {
        let fp1 = FixedPoint::<FRAC_2>::from(30);
        let fp2 = FixedPoint::<FRAC_2>::from(20);
        let _result = fp1 + fp2;
    }

    #[test]
    #[should_panic]
    fn test_sub_overflow() {
        let fp1 = FixedPoint::<FRAC_2>::from(-10);
        let fp2 = FixedPoint::<FRAC_2>::from(30);
        let _result = fp1 - fp2;
    }

    #[test]
    fn test_mul() {
        let fp1 = FixedPoint::<FRAC_2>::from(5);
        let fp2 = FixedPoint::<FRAC_2>::from(3);
        let result = fp1 * fp2;
        assert_eq!(
            result.0,
            15 * FixedPoint::<FRAC_2>::FIXED_POINT_SCALE_FACTOR
        );

        let fp1 = FixedPoint::<FRAC_2>::try_from(5.5).unwrap();
        let fp2 = FixedPoint::<FRAC_2>::try_from(3.5).unwrap();
        let result = fp1 * fp2;
        assert_eq!(
            result.0,
            (19.25 * FixedPoint::<FRAC_2>::FIXED_POINT_SCALE_FACTOR as f32) as i8
        );
    }

    #[test]
    #[should_panic]
    fn test_mul_overflow() {
        let fp1 = FixedPoint::<FRAC_2>::from(30);
        let fp2 = FixedPoint::<FRAC_2>::from(2);
        let _result = fp1 * fp2;
    }

    #[test]
    fn test_div() {
        let fp1 = FixedPoint::<FRAC_2>::from(4);
        let fp2 = FixedPoint::<FRAC_2>::from(2);
        let result = fp1 / fp2;
        assert_eq!(result.0, 2 * FixedPoint::<FRAC_2>::FIXED_POINT_SCALE_FACTOR);

        let fp1 = FixedPoint::<FRAC_2>::try_from(4.5).unwrap();
        let fp2 = FixedPoint::<FRAC_2>::from(2);
        let result = fp1 / fp2;
        assert_eq!(
            result.0,
            (2.25_f32 * FixedPoint::<FRAC_2>::FIXED_POINT_SCALE_FACTOR as f32) as i8
        );
    }

    #[test]
    fn test_display() {
        let fp = FixedPoint::<FRAC_2>::from(-10);
        let s = format!("{}", fp);
        assert_eq!(s, "-10");

        let fp = FixedPoint::<FRAC_2>::try_from(-10.5).unwrap();
        let s = format!("{}", fp);
        assert_eq!(s, "-10.5");

        let fp = FixedPoint::<FRAC_2>::try_from(10.5).unwrap();
        let s = format!("{}", fp);
        assert_eq!(s, "10.5");

        let s = format!("{}", FixedPoint::<FRAC_2>::MAX);
        assert_eq!(s, "31.75");

        let s = format!("{:.2}", FixedPoint::<FRAC_2>::MIN);
        assert_eq!(s, "-32.00");
    }
}
