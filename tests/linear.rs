//! Conformance and property-style tests for `Vector` and `Matrix`.

use core::num::Wrapping;

use tusi::{Complex, Matrix, Rational, Vector};

fn i(n: i128) -> Rational {
    Rational::from_integer(n)
}

/// A small deterministic linear congruential generator. It gives wide,
/// reproducible test inputs without an external dependency.
struct Lcg(u64);

impl Lcg {
    fn next_u64(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }

    fn int(&mut self) -> i128 {
        (self.next_u64() % 11) as i128 - 5
    }

    fn rational(&mut self) -> Rational {
        let num = self.int();
        let den = (self.next_u64() % 5 + 1) as i128;
        Rational::new(num, den).expect("valid rational")
    }
}

#[test]
fn vector_basics() {
    let a = Vector::new([i(1), i(2), i(3)]);
    let b = Vector::new([i(4), i(5), i(6)]);
    assert_eq!(a + b, Vector::new([i(5), i(7), i(9)]));
    assert_eq!(b - a, Vector::new([i(3), i(3), i(3)]));
    assert_eq!(-a, Vector::new([i(-1), i(-2), i(-3)]));
    assert_eq!(a * i(2), Vector::new([i(2), i(4), i(6)]));
    assert_eq!(a.scale(i(3)), Vector::new([i(3), i(6), i(9)]));
    assert_eq!(a.dot(&b), i(32));
    assert_eq!(a[1], i(2));
    assert_eq!(a.get(3), None);
    assert_eq!(a.as_slice(), &[i(1), i(2), i(3)]);
    assert_eq!(
        Vector::<Rational, 3>::zero(),
        Vector::new([i(0), i(0), i(0)])
    );
    assert_eq!(
        Vector::<Rational, 3>::basis(2),
        Some(Vector::new([i(0), i(0), i(1)]))
    );
    assert_eq!(Vector::<Rational, 3>::basis(3), None);
}

#[test]
fn vector_zero_is_additive_identity() {
    let mut rng = Lcg(42);
    for _ in 0..50 {
        let v = Vector::new([rng.rational(), rng.rational(), rng.rational()]);
        assert_eq!(v + Vector::zero(), v);
        assert_eq!(Vector::zero() + v, v);
        assert_eq!(v - v, Vector::zero());
        assert_eq!(v + (-v), Vector::zero());
    }
}

#[test]
fn vector_over_wrapping_ring() {
    let a = Vector::new([Wrapping(i64::MAX), Wrapping(2)]);
    let b = Vector::new([Wrapping(1), Wrapping(3)]);
    assert_eq!(a + b, Vector::new([Wrapping(i64::MIN), Wrapping(5)]));
    assert_eq!(a.dot(&b), Wrapping(i64::MAX) + Wrapping(6));
}

#[test]
fn matrix_basics() {
    let a = Matrix::new([[i(1), i(2)], [i(3), i(4)]]);
    let b = Matrix::new([[i(5), i(6)], [i(7), i(8)]]);
    assert_eq!(a + b, Matrix::new([[i(6), i(8)], [i(10), i(12)]]));
    assert_eq!(b - a, Matrix::new([[i(4), i(4)], [i(4), i(4)]]));
    assert_eq!(a * i(2), Matrix::new([[i(2), i(4)], [i(6), i(8)]]));
    assert_eq!(a.transpose(), Matrix::new([[i(1), i(3)], [i(2), i(4)]]));
    assert_eq!(a.transpose().transpose(), a);
    assert_eq!(a.trace(), i(5));
    assert_eq!(a[(1, 0)], i(3));
    assert_eq!(a[0][1], i(2));
    assert_eq!(a.get(2, 0), None);
    assert_eq!(a.get(0, 2), None);
    assert_eq!(a.as_rows(), &[[i(1), i(2)], [i(3), i(4)]]);
    assert_eq!(
        Matrix::<Rational, 2, 3>::zero(),
        Matrix::new([[i(0), i(0), i(0)], [i(0), i(0), i(0)]])
    );
}

#[test]
fn matrix_multiplication_examples() {
    let a = Matrix::new([[i(1), i(2)], [i(3), i(4)]]);
    let b = Matrix::new([[i(0), i(1)], [i(1), i(0)]]);
    assert_eq!(a * b, Matrix::new([[i(2), i(1)], [i(4), i(3)]]));

    // Non-square: 2x3 times 3x1.
    let m = Matrix::new([[i(1), i(2), i(3)], [i(4), i(5), i(6)]]);
    let n = Matrix::new([[i(7)], [i(8)], [i(9)]]);
    assert_eq!(m * n, Matrix::new([[i(50)], [i(122)]]));

    // Matrix-vector product.
    let v = Vector::new([i(7), i(8), i(9)]);
    assert_eq!(m * v, Vector::new([i(50), i(122)]));
}

#[test]
fn matrix_laws_on_random_inputs() {
    let mut rng = Lcg(7);
    for _ in 0..20 {
        let a = Matrix::new([
            [rng.rational(), rng.rational(), rng.rational()],
            [rng.rational(), rng.rational(), rng.rational()],
            [rng.rational(), rng.rational(), rng.rational()],
        ]);
        let b = Matrix::new([
            [rng.rational(), rng.rational(), rng.rational()],
            [rng.rational(), rng.rational(), rng.rational()],
            [rng.rational(), rng.rational(), rng.rational()],
        ]);
        let c = Matrix::new([
            [rng.rational(), rng.rational(), rng.rational()],
            [rng.rational(), rng.rational(), rng.rational()],
            [rng.rational(), rng.rational(), rng.rational()],
        ]);
        let identity = Matrix::<Rational, 3, 3>::identity();
        assert_eq!(a * identity, a);
        assert_eq!(identity * a, a);
        assert_eq!((a * b) * c, a * (b * c));
        assert_eq!(a * (b + c), a * b + a * c);
        assert_eq!((a + b) * c, a * c + b * c);
        assert_eq!((a + b).transpose(), a.transpose() + b.transpose());
        assert_eq!((a * b).transpose(), b.transpose() * a.transpose());
        assert_eq!(a.trace(), a.transpose().trace());
    }
}

#[test]
fn matrix_laws_over_wrapping_ring() {
    let a = Matrix::new([
        [Wrapping(i64::MAX), Wrapping(1)],
        [Wrapping(0), Wrapping(2)],
    ]);
    let b = Matrix::new([
        [Wrapping(2), Wrapping(0)],
        [Wrapping(1), Wrapping(i64::MIN)],
    ]);
    let identity = Matrix::<Wrapping<i64>, 2, 2>::identity();
    assert_eq!(a * identity, a);
    assert_eq!(identity * b, b);
    let one = Matrix::new([[Wrapping(1), Wrapping(0)], [Wrapping(0), Wrapping(1)]]);
    assert_eq!(a * one, a);
}

#[test]
fn determinants_2x2_and_3x3() {
    let m2 = Matrix::new([[i(1), i(2)], [i(3), i(4)]]);
    assert_eq!(m2.determinant(), i(-2));
    assert_eq!(
        Matrix::<Rational, 2, 2>::identity().determinant(),
        Rational::ONE
    );
    assert_eq!(
        Matrix::new([[i(2), i(4)], [i(1), i(2)]]).determinant(),
        Rational::ZERO
    );

    let m3 = Matrix::new([[i(2), i(0), i(1)], [i(1), i(3), i(2)], [i(1), i(1), i(4)]]);
    assert_eq!(m3.determinant(), i(18));
    let rank_two = Matrix::new([[i(2), i(0), i(1)], [i(1), i(3), i(2)], [i(1), i(1), i(1)]]);
    assert_eq!(rank_two.determinant(), Rational::ZERO);
    assert_eq!(
        Matrix::<Rational, 3, 3>::identity().determinant(),
        Rational::ONE
    );
    let singular = Matrix::new([[i(1), i(2), i(3)], [i(4), i(5), i(6)], [i(7), i(8), i(9)]]);
    assert_eq!(singular.determinant(), Rational::ZERO);
}

#[test]
fn determinant_is_multiplicative_and_transpose_invariant() {
    let mut rng = Lcg(99);
    for _ in 0..20 {
        let a = Matrix::new([
            [rng.rational(), rng.rational(), rng.rational()],
            [rng.rational(), rng.rational(), rng.rational()],
            [rng.rational(), rng.rational(), rng.rational()],
        ]);
        let b = Matrix::new([
            [rng.rational(), rng.rational(), rng.rational()],
            [rng.rational(), rng.rational(), rng.rational()],
            [rng.rational(), rng.rational(), rng.rational()],
        ]);
        assert_eq!((a * b).determinant(), a.determinant() * b.determinant());
        assert_eq!(a.determinant(), a.transpose().determinant());

        let d = Matrix::new([
            [rng.rational(), Rational::ZERO, Rational::ZERO],
            [Rational::ZERO, rng.rational(), Rational::ZERO],
            [Rational::ZERO, Rational::ZERO, rng.rational()],
        ]);
        assert_eq!(d.determinant(), d[(0, 0)] * d[(1, 1)] * d[(2, 2)]);
    }
}

#[test]
fn matrices_and_vectors_work_with_complex_scalars() {
    let a = Matrix::new([
        [Complex::new(i(1), i(1)), Complex::ZERO],
        [Complex::ZERO, Complex::new(i(1), i(-1))],
    ]);
    let v = Vector::new([Complex::ONE, Complex::new(i(1), i(1))]);
    let product = Complex::new(i(1), i(-1)) * Complex::new(i(1), i(1));
    assert_eq!(product, Complex::new(i(2), i(0)));
    assert_eq!(a * v, Vector::new([Complex::new(i(1), i(1)), product]));
    assert_eq!(a.trace(), Complex::new(i(2), i(0)));
    let identity = Matrix::<Complex<Rational>, 2, 2>::identity();
    assert_eq!(a * identity, a);
}
