//! Vectors and quaternions in `f64`, built only from operations IEEE-754 rounds exactly (addition,
//! subtraction, multiplication, division and square root), in a fixed order, so that every
//! platform computes the same bits (constitution III). No fused multiply-add, no trigonometry.

use std::ops::{Add, Mul, Neg, Sub};

/// A vector in three dimensions.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    /// X component.
    pub x: f64,
    /// Y component.
    pub y: f64,
    /// Z component.
    pub z: f64,
}

impl Vec3 {
    /// The zero vector.
    pub const ZERO: Vec3 = Vec3::new(0.0, 0.0, 0.0);

    /// A vector from its components.
    pub const fn new(x: f64, y: f64, z: f64) -> Vec3 {
        Vec3 { x, y, z }
    }

    /// Dot product.
    pub fn dot(self, o: Vec3) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    /// Cross product, `self × o`.
    pub fn cross(self, o: Vec3) -> Vec3 {
        Vec3::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    /// Euclidean length.
    pub fn norm(self) -> f64 {
        self.dot(self).sqrt()
    }
}

impl Add for Vec3 {
    type Output = Vec3;
    fn add(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}

impl Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}

impl Neg for Vec3 {
    type Output = Vec3;
    fn neg(self) -> Vec3 {
        Vec3::new(-self.x, -self.y, -self.z)
    }
}

impl Mul<f64> for Vec3 {
    type Output = Vec3;
    fn mul(self, k: f64) -> Vec3 {
        Vec3::new(self.x * k, self.y * k, self.z * k)
    }
}

/// A quaternion `w + xi + yj + zk`, Hamilton convention. As an attitude it is a unit quaternion
/// rotating body axes into the inertial frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat {
    /// Scalar part.
    pub w: f64,
    /// I component.
    pub x: f64,
    /// J component.
    pub y: f64,
    /// K component.
    pub z: f64,
}

impl Default for Quat {
    fn default() -> Quat {
        Quat::IDENTITY
    }
}

impl Quat {
    /// No rotation.
    pub const IDENTITY: Quat = Quat::new(1.0, 0.0, 0.0, 0.0);

    /// A quaternion from its components.
    pub const fn new(w: f64, x: f64, y: f64, z: f64) -> Quat {
        Quat { w, x, y, z }
    }

    /// The conjugate: the inverse rotation for a unit quaternion.
    pub fn conjugate(self) -> Quat {
        Quat::new(self.w, -self.x, -self.y, -self.z)
    }

    /// Length.
    pub fn norm(self) -> f64 {
        (self.w * self.w + self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    /// The same rotation scaled to unit length.
    pub fn normalized(self) -> Quat {
        let n = self.norm();
        Quat::new(self.w / n, self.x / n, self.y / n, self.z / n)
    }

    /// Rotates `v` by this unit quaternion: `q v q*`.
    pub fn rotate(self, v: Vec3) -> Vec3 {
        let p = self * Quat::new(0.0, v.x, v.y, v.z) * self.conjugate();
        Vec3::new(p.x, p.y, p.z)
    }

    fn scale(self, k: f64) -> Quat {
        Quat::new(self.w * k, self.x * k, self.y * k, self.z * k)
    }

    fn add(self, o: Quat) -> Quat {
        Quat::new(self.w + o.w, self.x + o.x, self.y + o.y, self.z + o.z)
    }

    /// `self + k·o`, used by the integrator.
    pub(crate) fn add_scaled(self, o: Quat, k: f64) -> Quat {
        self.add(o.scale(k))
    }

    /// Rate of change of this attitude for the body angular rates `rates`: `½ q ⊗ (0, ω)`.
    pub(crate) fn derivative(self, rates: Vec3) -> Quat {
        (self * Quat::new(0.0, rates.x, rates.y, rates.z)).scale(0.5)
    }
}

/// Hamilton product: `self` then `o` applied in the body frame.
impl Mul for Quat {
    type Output = Quat;
    fn mul(self, o: Quat) -> Quat {
        Quat::new(
            self.w * o.w - self.x * o.x - self.y * o.y - self.z * o.z,
            self.w * o.x + self.x * o.w + self.y * o.z - self.z * o.y,
            self.w * o.y - self.x * o.z + self.y * o.w + self.z * o.x,
            self.w * o.z + self.x * o.y - self.y * o.x + self.z * o.w,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f64 = 1e-15;

    fn close(a: Vec3, b: Vec3) -> bool {
        (a - b).norm() < EPS
    }

    #[test]
    fn vector_arithmetic() {
        let a = Vec3::new(1.0, 2.0, 3.0);
        let b = Vec3::new(-4.0, 0.5, 2.0);
        assert_eq!(a + b, Vec3::new(-3.0, 2.5, 5.0));
        assert_eq!(a - b, Vec3::new(5.0, 1.5, 1.0));
        assert_eq!(-a, Vec3::new(-1.0, -2.0, -3.0));
        assert_eq!(a * 2.0, Vec3::new(2.0, 4.0, 6.0));
        assert_eq!(a.dot(b), 3.0);
        assert_eq!(Vec3::new(3.0, 4.0, 0.0).norm(), 5.0);
        assert_eq!(Vec3::default(), Vec3::ZERO);
    }

    #[test]
    fn cross_product_follows_the_right_hand_rule() {
        let (x, y, z) = (
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        );
        assert_eq!(x.cross(y), z);
        assert_eq!(y.cross(z), x);
        assert_eq!(z.cross(x), y);
        assert_eq!(y.cross(x), -z);
    }

    #[test]
    fn quaternion_units_multiply_like_hamilton() {
        let (i, j, k) = (
            Quat::new(0.0, 1.0, 0.0, 0.0),
            Quat::new(0.0, 0.0, 1.0, 0.0),
            Quat::new(0.0, 0.0, 0.0, 1.0),
        );
        let minus_one = Quat::new(-1.0, 0.0, 0.0, 0.0);
        assert_eq!(i * i, minus_one);
        assert_eq!(i * j * k, minus_one);
        assert_eq!(i * j, k);
        assert_eq!(j * i, Quat::new(0.0, 0.0, 0.0, -1.0));
        assert_eq!(Quat::default(), Quat::IDENTITY);
        assert_eq!(Quat::IDENTITY * i, i);
    }

    #[test]
    fn a_quarter_turn_about_z_takes_x_to_y() {
        let h = 0.5_f64.sqrt();
        let q = Quat::new(h, 0.0, 0.0, h);
        assert!(close(
            q.rotate(Vec3::new(1.0, 0.0, 0.0)),
            Vec3::new(0.0, 1.0, 0.0)
        ));
        assert!(close(
            q.conjugate().rotate(Vec3::new(0.0, 1.0, 0.0)),
            Vec3::new(1.0, 0.0, 0.0)
        ));
        assert_eq!(
            Quat::IDENTITY.rotate(Vec3::new(1.0, 2.0, 3.0)),
            Vec3::new(1.0, 2.0, 3.0)
        );
    }

    #[test]
    fn normalizing_gives_unit_length() {
        let q = Quat::new(1.0, 2.0, 2.0, 4.0);
        assert_eq!(q.norm(), 5.0);
        let u = q.normalized();
        assert!((u.norm() - 1.0).abs() < EPS);
        assert_eq!(u, Quat::new(0.2, 0.4, 0.4, 0.8));
    }

    #[test]
    fn the_attitude_derivative_is_half_q_times_omega() {
        let d = Quat::IDENTITY.derivative(Vec3::new(0.0, 0.0, 2.0));
        assert_eq!(d, Quat::new(0.0, 0.0, 0.0, 1.0));
        assert_eq!(
            Quat::IDENTITY.add_scaled(d, 0.5),
            Quat::new(1.0, 0.0, 0.0, 0.5)
        );
    }
}
