//! Arbitrary-precision signed integers.

use core::cmp::Ordering;
use core::fmt;
use core::ops::{Add, Div, Mul, Neg, Rem, Sub};
use core::str::FromStr;
use std::borrow::Cow;

use crate::{
    AdditiveGroup, AdditiveMonoid, AdditiveSemigroup, ExactScalar, MathError, MultiplicativeMonoid,
    MultiplicativeSemigroup, One, Ring, Zero,
};

/// Internal canonical representation.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Repr {
    /// Values that fit in `i128` are stored inline.
    Small(i128),
    /// Larger magnitudes are little-endian base-`2^32` limbs.
    Big { negative: bool, limbs: Vec<u32> },
}

/// An arbitrary-precision signed integer.
///
/// # Purpose
///
/// Represents every integer with no overflow. Small values that fit in
/// `i128` are stored inline; larger values use heap-allocated base-`2^32`
/// limbs. Arithmetic is exact.
///
/// # Invariants
///
/// - Every value that fits in `i128` is stored as [`Repr::Small`].
/// - Large values have no leading zero limbs.
/// - Zero is non-negative and has no limbs.
/// - Division truncates toward zero, and the remainder has the sign of the
///   dividend.
///
/// # Errors and panics
///
/// Addition, subtraction, multiplication, and negation cannot fail.
/// [`BigInt::gcd`] returns a non-negative result. [`BigInt::checked_div`],
/// [`BigInt::checked_rem`], and [`BigInt::try_from`] to `i128` report
/// [`MathError::DivisionByZero`] or [`MathError::Overflow`]. The `/` and
/// `%` operators panic only on a zero divisor.
///
/// # Complexity
///
/// Addition and subtraction are `O(n + m)` limb operations. Multiplication
/// is `O(n m)` (schoolbook). Division is `O(bits * limbs)` bitwise
/// shift-subtract. GCD is binary (Stein) GCD.
///
/// # Examples
///
/// ```
/// use tusi::BigInt;
///
/// let a: BigInt = "123456789012345678901234567890".parse().unwrap();
/// let b = a.checked_div(&BigInt::from(3)).unwrap();
/// assert_eq!(b * BigInt::from(3), a);
/// assert_eq!(a.to_string(), "123456789012345678901234567890");
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BigInt(Repr);

fn trim(limbs: &mut Vec<u32>) {
    while matches!(limbs.last(), Some(&0)) {
        limbs.pop();
    }
}

fn small_magnitude(n: i128) -> Vec<u32> {
    let mut mag = n.unsigned_abs();
    let mut out = Vec::new();
    while mag != 0 {
        out.push(mag as u32);
        mag >>= 32;
    }
    out
}

fn cmp_mag(a: &[u32], b: &[u32]) -> Ordering {
    match a.len().cmp(&b.len()) {
        Ordering::Equal => {
            for i in (0..a.len()).rev() {
                match a[i].cmp(&b[i]) {
                    Ordering::Equal => {}
                    other => return other,
                }
            }
            Ordering::Equal
        }
        other => other,
    }
}

fn add_mag(a: &[u32], b: &[u32]) -> Vec<u32> {
    let (long, short) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    let mut out = Vec::with_capacity(long.len() + 1);
    let mut carry = 0_u64;
    for (i, &limb) in long.iter().enumerate() {
        let sum = limb as u64 + short.get(i).copied().unwrap_or(0) as u64 + carry;
        out.push(sum as u32);
        carry = sum >> 32;
    }
    if carry != 0 {
        out.push(carry as u32);
    }
    out
}

/// Subtracts magnitudes; requires `a >= b`.
fn sub_mag(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut out = Vec::with_capacity(a.len());
    let mut borrow = 0_i64;
    for (i, &limb) in a.iter().enumerate() {
        let diff = limb as i64 - b.get(i).copied().unwrap_or(0) as i64 - borrow;
        if diff < 0 {
            out.push((diff + (1_i64 << 32)) as u32);
            borrow = 1;
        } else {
            out.push(diff as u32);
            borrow = 0;
        }
    }
    debug_assert_eq!(borrow, 0);
    trim(&mut out);
    out
}

fn mul_mag(a: &[u32], b: &[u32]) -> Vec<u32> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut out = vec![0_u32; a.len() + b.len()];
    for (i, &ai) in a.iter().enumerate() {
        if ai == 0 {
            continue;
        }
        let mut carry = 0_u64;
        for (j, &bj) in b.iter().enumerate() {
            let idx = i + j;
            let cur = out[idx] as u64 + (ai as u64) * (bj as u64) + carry;
            out[idx] = cur as u32;
            carry = cur >> 32;
        }
        let mut idx = i + b.len();
        while carry != 0 {
            if idx < out.len() {
                let cur = out[idx] as u64 + carry;
                out[idx] = cur as u32;
                carry = cur >> 32;
            } else {
                out.push(carry as u32);
                carry = 0;
            }
            idx += 1;
        }
    }
    trim(&mut out);
    out
}

fn div_rem_small(a: &[u32], d: u32) -> (Vec<u32>, u32) {
    debug_assert!(d != 0);
    let mut q = vec![0_u32; a.len()];
    let mut rem = 0_u64;
    for i in (0..a.len()).rev() {
        let cur = (rem << 32) | a[i] as u64;
        q[i] = (cur / d as u64) as u32;
        rem = cur % d as u64;
    }
    trim(&mut q);
    (q, rem as u32)
}

fn bit_len(a: &[u32]) -> usize {
    if a.is_empty() {
        0
    } else {
        (a.len() - 1) * 32 + (32 - a.last().expect("non-empty").leading_zeros() as usize)
    }
}

fn shl_bits(a: &[u32], bits: usize) -> Vec<u32> {
    if a.is_empty() || bits == 0 {
        return a.to_vec();
    }
    let word_shift = bits / 32;
    let bit_shift = bits % 32;
    let mut out = vec![0_u32; word_shift];
    if bit_shift == 0 {
        out.extend_from_slice(a);
        return out;
    }
    let mut carry = 0_u32;
    for &x in a {
        let value = ((x as u64) << bit_shift) | carry as u64;
        out.push(value as u32);
        carry = (value >> 32) as u32;
    }
    if carry != 0 {
        out.push(carry);
    }
    out
}

fn shr_bits(a: &[u32], bits: usize) -> Vec<u32> {
    if a.is_empty() || bits == 0 {
        return a.to_vec();
    }
    let word_shift = bits / 32;
    let bit_shift = bits % 32;
    if word_shift >= a.len() {
        return Vec::new();
    }
    let out_len = a.len() - word_shift;
    let mut out = vec![0_u32; out_len];
    if bit_shift == 0 {
        out.copy_from_slice(&a[word_shift..]);
        return out;
    }
    for (i, slot) in out.iter_mut().enumerate() {
        let idx = i + word_shift;
        let low = a[idx] >> bit_shift;
        let high = if idx + 1 < a.len() {
            a[idx + 1] << (32 - bit_shift)
        } else {
            0
        };
        *slot = low | high;
    }
    trim(&mut out);
    out
}

fn shr_one_in_place(d: &mut Vec<u32>) {
    let mut carry = 0_u32;
    for limb in d.iter_mut().rev() {
        let next_carry = *limb & 1;
        *limb = (*limb >> 1) | (carry << 31);
        carry = next_carry;
    }
    trim(d);
}

/// Divides magnitudes with truncation; requires a non-empty divisor.
fn div_rem_mag(a: &[u32], b: &[u32]) -> (Vec<u32>, Vec<u32>) {
    debug_assert!(!b.is_empty());
    match cmp_mag(a, b) {
        Ordering::Less => return (Vec::new(), a.to_vec()),
        Ordering::Equal => return (vec![1], Vec::new()),
        Ordering::Greater => {}
    }
    if b.len() == 1 {
        let (q, r) = div_rem_small(a, b[0]);
        let rem = if r == 0 { Vec::new() } else { vec![r] };
        return (q, rem);
    }
    let shift = bit_len(a) - bit_len(b);
    let mut d = shl_bits(b, shift);
    let mut r = a.to_vec();
    let mut q = vec![0_u32; shift / 32 + 1];
    for bit in (0..=shift).rev() {
        if cmp_mag(&r, &d) != Ordering::Less {
            r = sub_mag(&r, &d);
            q[bit / 32] |= 1_u32 << (bit % 32);
        }
        if bit != 0 {
            shr_one_in_place(&mut d);
        }
    }
    trim(&mut q);
    trim(&mut r);
    (q, r)
}

fn trailing_zero_bits(a: &[u32]) -> usize {
    for (i, &limb) in a.iter().enumerate() {
        if limb != 0 {
            return i * 32 + limb.trailing_zeros() as usize;
        }
    }
    0
}

/// Binary (Stein) GCD of magnitudes.
fn gcd_mag(a: &[u32], b: &[u32]) -> Vec<u32> {
    if a.is_empty() {
        return b.to_vec();
    }
    if b.is_empty() {
        return a.to_vec();
    }
    let mut x = a.to_vec();
    let mut y = b.to_vec();
    let shift = trailing_zero_bits(&x).min(trailing_zero_bits(&y));
    x = shr_bits(&x, trailing_zero_bits(&x));
    y = shr_bits(&y, trailing_zero_bits(&y));
    while x != y {
        if cmp_mag(&x, &y) == Ordering::Greater {
            x = sub_mag(&x, &y);
            x = shr_bits(&x, trailing_zero_bits(&x));
        } else {
            y = sub_mag(&y, &x);
            y = shr_bits(&y, trailing_zero_bits(&y));
        }
    }
    shl_bits(&x, shift)
}

fn mul_small_add(limbs: &mut Vec<u32>, mul: u32, add: u32) {
    let mut carry = add as u64;
    for limb in limbs.iter_mut() {
        let value = (*limb as u64) * (mul as u64) + carry;
        *limb = value as u32;
        carry = value >> 32;
    }
    if carry != 0 {
        limbs.push(carry as u32);
    }
}

fn panic_div_zero(err: MathError) -> ! {
    panic!("big integer division failed: {err}")
}

impl BigInt {
    /// The integer `0`.
    pub const ZERO: Self = Self(Repr::Small(0));

    /// The integer `1`.
    pub const ONE: Self = Self(Repr::Small(1));

    /// Creates a `BigInt` from an `i128`.
    ///
    /// Cost: `O(1)`, no allocation.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::BigInt;
    ///
    /// assert_eq!(BigInt::from_i128(-42).to_i128(), Some(-42));
    /// ```
    pub const fn from_i128(n: i128) -> Self {
        Self(Repr::Small(n))
    }

    /// Returns the value as `i128` when it fits, or `None`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::BigInt;
    ///
    /// let big: BigInt = "10000000000000000000000000000000000000000".parse().unwrap();
    /// assert_eq!(big.to_i128(), None);
    /// assert_eq!(BigInt::from_i128(7).to_i128(), Some(7));
    /// ```
    pub fn to_i128(&self) -> Option<i128> {
        match &self.0 {
            Repr::Small(n) => Some(*n),
            Repr::Big { .. } => None,
        }
    }

    /// Builds a canonical value from a sign and magnitude limbs.
    fn from_parts(negative: bool, mut limbs: Vec<u32>) -> Self {
        trim(&mut limbs);
        if limbs.is_empty() {
            return Self::ZERO;
        }
        if limbs.len() <= 4 {
            let mut mag = 0_u128;
            for (i, &limb) in limbs.iter().enumerate() {
                mag |= (limb as u128) << (32 * i);
            }
            if negative {
                const MIN_MAG: u128 = 1_u128 << 127;
                if mag < MIN_MAG {
                    return Self(Repr::Small(-(mag as i128)));
                }
                if mag == MIN_MAG {
                    return Self(Repr::Small(i128::MIN));
                }
            } else if mag <= i128::MAX as u128 {
                return Self(Repr::Small(mag as i128));
            }
        }
        Self(Repr::Big { negative, limbs })
    }

    fn parts(&self) -> (bool, Cow<'_, [u32]>) {
        match &self.0 {
            Repr::Small(n) => (*n < 0, Cow::Owned(small_magnitude(*n))),
            Repr::Big { negative, limbs } => (*negative, Cow::Borrowed(limbs.as_slice())),
        }
    }

    /// Returns `true` when the value is zero.
    ///
    /// Cost: `O(1)`.
    pub fn is_zero(&self) -> bool {
        matches!(&self.0, Repr::Small(0))
    }

    /// Returns `true` when the value is strictly negative.
    ///
    /// Cost: `O(1)`.
    pub fn is_negative(&self) -> bool {
        match &self.0 {
            Repr::Small(n) => *n < 0,
            Repr::Big { negative, .. } => *negative,
        }
    }

    /// Returns `true` when the value is strictly positive.
    ///
    /// Cost: `O(1)`.
    pub fn is_positive(&self) -> bool {
        match &self.0 {
            Repr::Small(n) => *n > 0,
            Repr::Big { negative, .. } => !*negative,
        }
    }

    /// Returns the sign as `-1`, `0`, or `1`.
    ///
    /// Cost: `O(1)`.
    pub fn signum(&self) -> i8 {
        if self.is_zero() {
            0
        } else if self.is_negative() {
            -1
        } else {
            1
        }
    }

    /// Returns the absolute value.
    ///
    /// Cost: `O(n)` for a large value, `O(1)` for a small value.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::BigInt;
    ///
    /// assert_eq!(BigInt::from_i128(-5).abs(), BigInt::from_i128(5));
    /// ```
    pub fn abs(&self) -> Self {
        match &self.0 {
            Repr::Small(n) => {
                if *n == i128::MIN {
                    Self::from_parts(false, small_magnitude(*n))
                } else {
                    Self(Repr::Small(n.abs()))
                }
            }
            Repr::Big { limbs, .. } => Self(Repr::Big {
                negative: false,
                limbs: limbs.clone(),
            }),
        }
    }

    /// Divides by `rhs`, truncating toward zero.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::DivisionByZero`] when `rhs` is zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::{BigInt, MathError};
    ///
    /// let a = BigInt::from_i128(-7);
    /// let b = BigInt::from_i128(3);
    /// assert_eq!(a.checked_div(&b), Ok(BigInt::from_i128(-2)));
    /// assert_eq!(a.checked_rem(&b), Ok(BigInt::from_i128(-1)));
    /// assert_eq!(a.checked_div(&BigInt::ZERO), Err(MathError::DivisionByZero));
    /// ```
    pub fn checked_div(&self, rhs: &Self) -> Result<Self, MathError> {
        self.div_rem(rhs).map(|(quotient, _)| quotient)
    }

    /// Returns the remainder of division by `rhs`.
    ///
    /// The remainder has the sign of the dividend. Truncation toward zero
    /// means `a = q * b + r` with `|r| < |b|`.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::DivisionByZero`] when `rhs` is zero.
    pub fn checked_rem(&self, rhs: &Self) -> Result<Self, MathError> {
        self.div_rem(rhs).map(|(_, remainder)| remainder)
    }

    fn div_rem(&self, rhs: &Self) -> Result<(Self, Self), MathError> {
        if rhs.is_zero() {
            return Err(MathError::DivisionByZero);
        }
        if self.is_zero() {
            return Ok((Self::ZERO, Self::ZERO));
        }
        let (neg_a, a) = self.parts();
        let (neg_b, b) = rhs.parts();
        let (q_mag, r_mag) = div_rem_mag(&a, &b);
        let quotient = Self::from_parts(neg_a ^ neg_b, q_mag);
        let remainder = Self::from_parts(neg_a, r_mag);
        Ok((quotient, remainder))
    }

    /// Returns the greatest common divisor of `self` and `rhs`.
    ///
    /// The result is non-negative, and `gcd(0, 0) = 0`.
    ///
    /// # Complexity
    ///
    /// Binary GCD using shifts and subtractions, `O(bits^2 / word)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::BigInt;
    ///
    /// let a: BigInt = "12345678901234567890".parse().unwrap();
    /// let b = BigInt::from_i128(6);
    /// assert_eq!(a.gcd(&b), BigInt::from_i128(6));
    /// assert_eq!(BigInt::ZERO.gcd(&BigInt::from_i128(-9)), BigInt::from_i128(9));
    /// ```
    pub fn gcd(&self, rhs: &Self) -> Self {
        let (_, a) = self.parts();
        let (_, b) = rhs.parts();
        Self::from_parts(false, gcd_mag(&a, &b))
    }

    /// Raises `self` to a non-negative integer power.
    ///
    /// `pow(0, 0)` returns `1`, matching conventional algebraic
    /// simplification. The result can be large; the caller controls the
    /// exponent and therefore the resource use.
    ///
    /// # Examples
    ///
    /// ```
    /// use tusi::BigInt;
    ///
    /// assert_eq!(BigInt::from_i128(2).pow(10), BigInt::from_i128(1024));
    /// assert_eq!(BigInt::ZERO.pow(0), BigInt::ONE);
    /// ```
    pub fn pow(&self, mut exp: u32) -> Self {
        let mut result = Self::ONE;
        let mut base = self.clone();
        while exp > 0 {
            if exp & 1 == 1 {
                result = result * base.clone();
            }
            exp >>= 1;
            if exp > 0 {
                base = base.clone() * base;
            }
        }
        result
    }
}

impl PartialOrd for BigInt {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for BigInt {
    fn cmp(&self, other: &Self) -> Ordering {
        if let (Repr::Small(a), Repr::Small(b)) = (&self.0, &other.0) {
            return a.cmp(b);
        }
        match (self.is_negative(), other.is_negative()) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (negative, _) => {
                let (_, a) = self.parts();
                let (_, b) = other.parts();
                let ordering = cmp_mag(&a, &b);
                if negative {
                    ordering.reverse()
                } else {
                    ordering
                }
            }
        }
    }
}

impl Add for BigInt {
    type Output = Self;

    /// Adds two integers. This cannot fail.
    fn add(self, rhs: Self) -> Self {
        if let (Repr::Small(a), Repr::Small(b)) = (&self.0, &rhs.0) {
            if let Some(sum) = a.checked_add(*b) {
                return Self(Repr::Small(sum));
            }
        }
        let (neg_a, a) = self.parts();
        let (neg_b, b) = rhs.parts();
        if neg_a == neg_b {
            Self::from_parts(neg_a, add_mag(&a, &b))
        } else {
            match cmp_mag(&a, &b) {
                Ordering::Greater => Self::from_parts(neg_a, sub_mag(&a, &b)),
                Ordering::Less => Self::from_parts(neg_b, sub_mag(&b, &a)),
                Ordering::Equal => Self::ZERO,
            }
        }
    }
}

impl Sub for BigInt {
    type Output = Self;

    /// Subtracts two integers. This cannot fail.
    fn sub(self, rhs: Self) -> Self {
        if let (Repr::Small(a), Repr::Small(b)) = (&self.0, &rhs.0) {
            if let Some(diff) = a.checked_sub(*b) {
                return Self(Repr::Small(diff));
            }
        }
        let (neg_a, a) = self.parts();
        let (neg_b, b) = rhs.parts();
        if neg_a != neg_b {
            Self::from_parts(neg_a, add_mag(&a, &b))
        } else {
            match cmp_mag(&a, &b) {
                Ordering::Greater => Self::from_parts(neg_a, sub_mag(&a, &b)),
                Ordering::Less => Self::from_parts(!neg_a, sub_mag(&b, &a)),
                Ordering::Equal => Self::ZERO,
            }
        }
    }
}

impl Mul for BigInt {
    type Output = Self;

    /// Multiplies two integers. This cannot fail.
    fn mul(self, rhs: Self) -> Self {
        if let (Repr::Small(a), Repr::Small(b)) = (&self.0, &rhs.0) {
            if let Some(product) = a.checked_mul(*b) {
                return Self(Repr::Small(product));
            }
        }
        let (neg_a, a) = self.parts();
        let (neg_b, b) = rhs.parts();
        Self::from_parts(neg_a ^ neg_b, mul_mag(&a, &b))
    }
}

impl Div for BigInt {
    type Output = Self;

    /// Divides two integers, truncating toward zero.
    ///
    /// # Panics
    ///
    /// Panics when the divisor is zero. Use [`BigInt::checked_div`] to
    /// handle that case.
    fn div(self, rhs: Self) -> Self {
        match self.checked_div(&rhs) {
            Ok(value) => value,
            Err(err) => panic_div_zero(err),
        }
    }
}

impl Rem for BigInt {
    type Output = Self;

    /// Returns the remainder of division.
    ///
    /// # Panics
    ///
    /// Panics when the divisor is zero. Use [`BigInt::checked_rem`] to
    /// handle that case.
    fn rem(self, rhs: Self) -> Self {
        match self.checked_rem(&rhs) {
            Ok(value) => value,
            Err(err) => panic_div_zero(err),
        }
    }
}

impl Neg for BigInt {
    type Output = Self;

    /// Negates the integer. This cannot fail.
    fn neg(self) -> Self {
        match self.0 {
            Repr::Small(0) => Self::ZERO,
            Repr::Small(n) if n == i128::MIN => Self::from_parts(false, small_magnitude(n)),
            Repr::Small(n) => Self(Repr::Small(-n)),
            Repr::Big { negative, limbs } => Self(Repr::Big {
                negative: !negative,
                limbs,
            }),
        }
    }
}

impl From<i128> for BigInt {
    fn from(value: i128) -> Self {
        Self::from_i128(value)
    }
}

impl From<i64> for BigInt {
    fn from(value: i64) -> Self {
        Self::from_i128(value as i128)
    }
}

impl From<i32> for BigInt {
    fn from(value: i32) -> Self {
        Self::from_i128(value as i128)
    }
}

impl From<u64> for BigInt {
    fn from(value: u64) -> Self {
        Self::from_i128(value as i128)
    }
}

impl From<u32> for BigInt {
    fn from(value: u32) -> Self {
        Self::from_i128(value as i128)
    }
}

impl TryFrom<BigInt> for i128 {
    type Error = MathError;

    /// Converts a `BigInt` to `i128`.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Overflow`] when the value does not fit.
    fn try_from(value: BigInt) -> Result<Self, Self::Error> {
        value.to_i128().ok_or(MathError::Overflow)
    }
}

impl TryFrom<&BigInt> for i128 {
    type Error = MathError;

    /// Converts a `BigInt` reference to `i128`.
    ///
    /// # Errors
    ///
    /// Returns [`MathError::Overflow`] when the value does not fit.
    fn try_from(value: &BigInt) -> Result<Self, Self::Error> {
        value.to_i128().ok_or(MathError::Overflow)
    }
}

impl Zero for BigInt {
    fn zero() -> Self {
        Self::ZERO
    }

    fn is_zero(&self) -> bool {
        BigInt::is_zero(self)
    }
}

impl One for BigInt {
    fn one() -> Self {
        Self::ONE
    }
}

impl AdditiveSemigroup for BigInt {}
impl AdditiveMonoid for BigInt {}
impl AdditiveGroup for BigInt {}
impl MultiplicativeSemigroup for BigInt {}
impl MultiplicativeMonoid for BigInt {}
impl Ring for BigInt {}
impl ExactScalar for BigInt {}

impl fmt::Display for BigInt {
    /// Formats the value in base 10.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Repr::Small(n) => write!(f, "{n}"),
            Repr::Big { negative, limbs } => {
                let mut mag = limbs.clone();
                let mut chunks = Vec::new();
                while !mag.is_empty() {
                    let (quotient, remainder) = div_rem_small(&mag, 1_000_000_000);
                    chunks.push(remainder);
                    mag = quotient;
                }
                if *negative {
                    f.write_str("-")?;
                }
                let mut iter = chunks.iter().rev();
                if let Some(first) = iter.next() {
                    write!(f, "{first}")?;
                }
                for chunk in iter {
                    write!(f, "{chunk:09}")?;
                }
                Ok(())
            }
        }
    }
}

/// Error returned when a string is not a valid `BigInt`.
///
/// # Examples
///
/// ```
/// use tusi::BigInt;
///
/// assert!("-123456789012345678901234567890".parse::<BigInt>().is_ok());
/// assert!("12a".parse::<BigInt>().is_err());
/// assert!("".parse::<BigInt>().is_err());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParseBigIntError {
    reason: &'static str,
}

impl fmt::Display for ParseBigIntError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid integer: {}", self.reason)
    }
}

impl std::error::Error for ParseBigIntError {}

impl FromStr for BigInt {
    type Err = ParseBigIntError;

    /// Parses decimal integer text with an optional sign and whitespace.
    ///
    /// Empty input, a lone sign, and non-digit characters are rejected.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let s = text.trim();
        if s.is_empty() {
            return Err(ParseBigIntError {
                reason: "empty input",
            });
        }
        let (negative, digits) = match s.as_bytes()[0] {
            b'-' => (true, &s[1..]),
            b'+' => (false, &s[1..]),
            _ => (false, s),
        };
        if digits.is_empty() {
            return Err(ParseBigIntError {
                reason: "missing digits",
            });
        }
        if !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(ParseBigIntError {
                reason: "non-digit character",
            });
        }
        let mut limbs = Vec::new();
        for byte in digits.bytes() {
            mul_small_add(&mut limbs, 10, (byte - b'0') as u32);
        }
        Ok(Self::from_parts(negative, limbs))
    }
}
