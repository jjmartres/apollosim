//! The lunar surface seen from the LM, in perspective (APS-52).
//!
//! [`TerrainView`] casts one ray per displayed pixel of a [`Pixels`] raster from the vehicle's
//! position, along its attitude, against the landing-site sphere: the horizon therefore dips with
//! altitude as it does on the Moon, `acos(R / (R + h))` below the local horizontal. Where a ray
//! meets the ground, the pixel is shaded from the terrain's slope there against the Sun (Lambert),
//! the slope coming from [`Terrain::surface`] prefiltered for the pixel's footprint, so craters and
//! boulders smaller than a pixel are left out instead of aliasing. Pixels the horizon crosses blend
//! sky and ground by the share of four sub-rays that hit.
//!
//! Simplifications: relief shades the ground but does not hide it nor cast shadows (the rays stop on
//! the sphere); the sky is empty (stars, Earth: APS-54); the window looks along the body +Z axis with
//! a placeholder field of view until APS-53 sets the window geometry.

use apollosim_sim::{
    math::{Quat, Vec3},
    moon::LANDING_SITE_RADIUS,
    terrain::{Sampler, Terrain},
};
use ratatui::style::Color;

use super::canvas::Pixels;
use crate::theme::{Theme, mix};

/// The window's horizontal field of view until APS-53, in radians: 70°.
pub const FIELD_OF_VIEW: f64 = 70.0 * std::f64::consts::PI / 180.0;

/// The brightness of slopes turned away from the Sun (light scattered from the sunlit ground).
const AMBIENT: f64 = 0.04;
/// The brightness of flat ground, the Sun at its elevation.
const FLAT: f64 = 0.6;
/// Grazing rays: the footprint stretches at most this much.
const MIN_INCIDENCE: f64 = 0.05;

/// The surface seen from the LM.
///
/// ```
/// use apollosim_sim::{math::{Quat, Vec3}, moon::{LANDING_SITE_RADIUS, sun}, terrain::Terrain};
/// use apollosim_tui::{theme::Theme, widgets::{Pixels, TerrainView}};
///
/// let terrain = Terrain::new(0x0A11_0011);
/// let mut pixels = Pixels::new();
/// pixels.resize(40, 12);
/// // 2 km up, 5 km uprange, looking along the ground track (body +Z downrange, +X up).
/// let position = Vec3::new(LANDING_SITE_RADIUS + 2_000.0, 0.0, -5_000.0);
/// TerrainView::new(&Theme::default(), &terrain, position, Quat::IDENTITY, sun()).paint(&mut pixels);
/// ```
#[derive(Clone, Copy, Debug)]
pub struct TerrainView<'a> {
    theme: &'a Theme,
    terrain: &'a Terrain,
    position: Vec3,
    attitude: Quat,
    sun: Vec3,
    heading: f64,
    elevation: f64,
    fov: f64,
}

/// A pinhole projection of body directions onto displayed pixels: the image's centre looks along
/// visual heading `heading` (radians, left positive, from the body +Z axis about +X) and elevation
/// `elevation` (radians above the body Y-Z plane), the image's up toward the body +X side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    /// The image centre's direction, body axes.
    pub forward: Vec3,
    /// The image's right, body axes.
    pub right: Vec3,
    /// The image's up, body axes.
    pub up: Vec3,
    /// The focal distance, in displayed pixels.
    pub focal: f64,
    /// The image's centre, in displayed pixels from the top-left corner.
    pub centre: (f64, f64),
}

impl Camera {
    /// The camera aimed at (`heading`, `elevation`) with a horizontal field of view `fov` (radians)
    /// over an image `w` × `h` displayed pixels.
    pub fn new(heading: f64, elevation: f64, fov: f64, w: usize, h: usize) -> Camera {
        let (sh, ch) = (heading.sin(), heading.cos());
        let (se, ce) = (elevation.sin(), elevation.cos());
        Camera {
            forward: Vec3::new(se, -ce * sh, ce * ch),
            right: Vec3::new(0.0, ch, sh),
            up: Vec3::new(ce, se * sh, -se * ch),
            focal: (w as f64 / 2.0) / (fov / 2.0).tan(),
            centre: (w as f64 / 2.0, h as f64 / 2.0),
        }
    }

    /// The body direction (not unit) through the image point (`x`, `y`).
    pub fn ray(&self, x: f64, y: f64) -> Vec3 {
        self.up * (self.centre.1 - y) + self.right * (x - self.centre.0) + self.forward * self.focal
    }

    /// Where the body direction `d` appears in the image, if it lies ahead of the camera.
    pub fn project(&self, d: Vec3) -> Option<(f64, f64)> {
        let z = d.dot(self.forward);
        (z > 0.0).then(|| {
            let k = self.focal / z;
            (
                self.centre.0 + k * d.dot(self.right),
                self.centre.1 - k * d.dot(self.up),
            )
        })
    }
}

/// The body direction of visual heading `heading` (left positive) and elevation `elevation`, in
/// radians.
pub fn direction(heading: f64, elevation: f64) -> Vec3 {
    let ce = elevation.cos();
    Vec3::new(elevation.sin(), -ce * heading.sin(), ce * heading.cos())
}

impl<'a> TerrainView<'a> {
    /// The view from `position`, oriented by `attitude` (body to simulation frame), lit by the unit
    /// vector toward the Sun `sun`.
    pub fn new(
        theme: &'a Theme,
        terrain: &'a Terrain,
        position: Vec3,
        attitude: Quat,
        sun: Vec3,
    ) -> Self {
        TerrainView {
            theme,
            terrain,
            position,
            attitude,
            sun,
            heading: 0.0,
            elevation: 0.0,
            fov: FIELD_OF_VIEW,
        }
    }

    /// Aims the image's centre at visual heading `heading` (left positive) and elevation
    /// `elevation`, in radians; straight ahead (+Z) by default.
    pub fn aim(mut self, heading: f64, elevation: f64) -> Self {
        self.heading = heading;
        self.elevation = elevation;
        self
    }

    /// Sets the horizontal field of view, in radians.
    pub fn fov(mut self, fov: f64) -> Self {
        self.fov = fov;
        self
    }

    /// Paints the view into every displayed pixel of `pixels`.
    pub fn paint(&self, pixels: &mut Pixels) {
        let (w, h) = (pixels.width() / 2, pixels.height() / 2);
        if w == 0 || h == 0 {
            return;
        }
        let sky = rgb(self.theme.void());
        let camera = Camera::new(self.heading, self.elevation, self.fov, w, h);
        // The camera in the simulation frame.
        let world = Camera {
            forward: self.attitude.rotate(camera.forward),
            right: self.attitude.rotate(camera.right),
            up: self.attitude.rotate(camera.up),
            ..camera
        };
        // One displayed pixel's angle.
        let angle = self.fov / w as f64;
        let p = self.position;
        let c = p.dot(p) - LANDING_SITE_RADIUS * LANDING_SITE_RADIUS;
        if c <= 0.0 {
            // At or below the sphere: the ground at the vehicle fills the window.
            let ground = self.shade(&mut Sampler::new(self.terrain), p, p, angle, 0.0);
            for py in 0..h {
                for px in 0..w {
                    pixels.set_pixel(px, py, ground);
                }
            }
            return;
        }
        let ray = |x: f64, y: f64| {
            let d = world.ray(x, y);
            d * d.norm().recip()
        };
        // The distance along unit `d` to the sphere, if it is met ahead.
        let hit = |d: Vec3| {
            let b = p.dot(d);
            let disc = b * b - c;
            // Ahead only (b < 0); the stable root, without cancellation.
            (b < 0.0 && disc >= 0.0).then(|| c / (-b + disc.sqrt()))
        };
        // Neighbouring pixels share their terrain cells: read once per frame.
        let mut sampler = Sampler::new(self.terrain);
        for py in 0..h {
            for px in 0..w {
                let (x, y) = (px as f64, py as f64);
                let centre = ray(x + 0.5, y + 0.5);
                let subs = [
                    ray(x + 0.25, y + 0.25),
                    ray(x + 0.75, y + 0.25),
                    ray(x + 0.25, y + 0.75),
                    ray(x + 0.75, y + 0.75),
                ];
                let hits = subs.map(|d| hit(d).map(|t| (d, t)));
                let covered = hits.iter().flatten().count();
                let colour = if covered == 0 {
                    sky
                } else {
                    // Shaded where the centre lands, or a sub-ray that does.
                    let (d, t) = hit(centre)
                        .map(|t| (centre, t))
                        .or_else(|| hits.into_iter().flatten().next())
                        .unwrap_or((centre, 0.0));
                    let ground = self.shade(&mut sampler, p + d * t, d, angle, t);
                    if covered == 4 {
                        ground
                    } else {
                        blend(sky, ground, covered as f64 / 4.0)
                    }
                };
                pixels.set_pixel(px, py, colour);
            }
        }
    }

    /// The colour of the ground at `q` on the sphere, seen along `d` from `t` metres by a pixel
    /// `angle` radians wide.
    fn shade(&self, sampler: &mut Sampler, q: Vec3, d: Vec3, angle: f64, t: f64) -> [u8; 3] {
        let n0 = q * q.norm().recip();
        let incidence = (-d.dot(n0)).max(MIN_INCIDENCE);
        let footprint = t * angle / incidence;
        let slope = Terrain::coordinates(q)
            .map(|(down, cross)| sampler.surface(down, cross, footprint).slope)
            .unwrap_or((0.0, 0.0));
        // The local downrange and cross-range directions in the tangent plane.
        let tangent = |a: Vec3| {
            let v = a - n0 * a.dot(n0);
            v * v.norm().recip()
        };
        let down = tangent(Vec3::new(0.0, 0.0, 1.0));
        let cross = tangent(Vec3::new(0.0, 1.0, 0.0));
        let n = n0 - down * slope.0 - cross * slope.1;
        let n = n * n.norm().recip();
        let sun_height = self.sun.dot(n0).max(MIN_INCIDENCE);
        let light = n.dot(self.sun).max(0.0) / sun_height;
        rgb(self
            .theme
            .shade((AMBIENT + (FLAT - AMBIENT) * light).min(1.0)))
    }
}

fn rgb(c: Color) -> [u8; 3] {
    match c {
        Color::Rgb(r, g, b) => [r, g, b],
        _ => [0, 0, 0],
    }
}

fn blend(a: [u8; 3], b: [u8; 3], t: f64) -> [u8; 3] {
    let [r, g, bl] = b;
    rgb(mix(Color::Rgb(a[0], a[1], a[2]), Color::Rgb(r, g, bl), t))
}

#[cfg(test)]
mod tests {
    use apollosim_sim::{moon::sun, terrain::WEST_CRATER};

    use super::*;

    const W: u16 = 100;
    const H: u16 = 36;

    fn view(terrain: &Terrain, position: Vec3, attitude: Quat) -> Pixels {
        let mut p = Pixels::new();
        p.resize(W, H);
        TerrainView::new(&Theme::default(), terrain, position, attitude, sun()).paint(&mut p);
        p
    }

    fn pixel(p: &Pixels, px: usize, py: usize) -> [u8; 3] {
        p.get(2 * px, 2 * py).unwrap()
    }

    fn sky() -> [u8; 3] {
        rgb(Theme::default().void())
    }

    /// A rotation of `angle` radians about the body +Y axis (right): positive pitches the nose
    /// (+Z) toward +X (up).
    fn pitch(angle: f64) -> Quat {
        let h = angle / 2.0;
        Quat::new(h.cos(), 0.0, h.sin(), 0.0)
    }

    #[test]
    fn the_horizon_dips_with_altitude() {
        let flat = Terrain::flat();
        let rows = usize::from(H) * 2;
        let focal = (f64::from(W) / 2.0) / (FIELD_OF_VIEW / 2.0).tan();
        for altitude in [100.0, 2_000.0, 15_000.0] {
            let r = LANDING_SITE_RADIUS;
            // Level, at the site's vertical: the horizon lies acos(R/(R+h)) below the centre line.
            let p = view(&flat, Vec3::new(r + altitude, 0.0, 0.0), Quat::IDENTITY);
            let dip = (r / (r + altitude)).acos();
            let expected = rows as f64 / 2.0 + focal * dip.tan();
            // The first row, in the middle column, that is not pure sky.
            let row = (0..rows).find(|&y| pixel(&p, 50, y) != sky()).unwrap();
            assert!(
                (row as f64 - expected).abs() <= 1.0,
                "{altitude}: {row} vs {expected}"
            );
        }
    }

    #[test]
    fn the_horizon_edge_blends_sky_and_ground() {
        let p = view(
            &Terrain::flat(),
            Vec3::new(LANDING_SITE_RADIUS + 2_000.0, 0.0, 0.0),
            pitch(0.05),
        );
        let rows = usize::from(H) * 2;
        let column: Vec<_> = (0..rows).map(|y| pixel(&p, 30, y)).collect();
        let first = column.iter().position(|&c| c != sky()).unwrap();
        let ground = column[rows - 1];
        // Sky above, ground below, a blended row between (or the edge on a pixel boundary).
        assert!(column[..first].iter().all(|&c| c == sky()));
        assert_ne!(ground, sky());
        assert!(column[first][0] <= ground[0].max(column[first + 1][0]));
    }

    #[test]
    fn looking_up_shows_only_sky_and_below_the_ground_only_ground() {
        let up = view(
            &Terrain::flat(),
            Vec3::new(LANDING_SITE_RADIUS + 150.0, 0.0, 0.0),
            pitch(1.2),
        );
        assert!((0..72).all(|y| (0..100).all(|x| pixel(&up, x, y) == sky())));
        let under = view(
            &Terrain::flat(),
            Vec3::new(LANDING_SITE_RADIUS - 1.0, 0.0, 0.0),
            Quat::IDENTITY,
        );
        let c = pixel(&under, 0, 0);
        assert_ne!(c, sky());
        assert!((0..72).all(|y| (0..100).all(|x| pixel(&under, x, y) == c)));
        // An empty raster: nothing to do.
        let mut empty = Pixels::new();
        TerrainView::new(
            &Theme::default(),
            &Terrain::flat(),
            Vec3::ZERO,
            Quat::IDENTITY,
            sun(),
        )
        .fov(1.0)
        .paint(&mut empty);
    }

    #[test]
    fn the_camera_projects_its_rays_back() {
        let c = Camera::new(0.6, -0.5, 1.7, 100, 72);
        for (x, y) in [(0.0, 0.0), (50.0, 36.0), (99.5, 3.0), (12.25, 70.0)] {
            let (px, py) = c.project(c.ray(x, y) * 3.0).unwrap();
            assert!((px - x).abs() < 1e-9 && (py - y).abs() < 1e-9);
        }
        // The centre looks along the aim; behind the camera, nothing.
        let d = direction(0.6, -0.5);
        assert!((c.forward - d).norm() < 1e-15);
        assert_eq!(c.project(d), Some((50.0, 36.0)));
        assert_eq!(c.project(d * -1.0), None);
        // Heading left positive: a direction to the left of the aim is left in the image.
        assert!(c.project(direction(0.7, -0.5)).unwrap().0 < 50.0);
        assert!(c.project(direction(0.6, -0.4)).unwrap().1 < 36.0);
    }

    #[test]
    fn an_aimed_view_looks_where_it_is_aimed() {
        // Aimed 90° down from a level LM: the same as the LM pitched 90° down.
        let terrain = Terrain::new(0x0A11_0011);
        let above = Vec3::new(LANDING_SITE_RADIUS + 600.0, 0.0, -400.0);
        let pitched = view(&terrain, above, pitch(-std::f64::consts::FRAC_PI_2));
        let mut aimed = Pixels::new();
        aimed.resize(W, H);
        TerrainView::new(&Theme::default(), &terrain, above, Quat::IDENTITY, sun())
            .aim(0.0, -std::f64::consts::FRAC_PI_2)
            .paint(&mut aimed);
        let same = (0..72)
            .flat_map(|y| (0..100).map(move |x| (x, y)))
            .filter(|&(x, y)| pixel(&pitched, x, y) == pixel(&aimed, x, y))
            .count();
        assert!(same > 7_000, "{same}");
    }

    #[test]
    fn flat_ground_is_mid_grey() {
        let p = view(
            &Terrain::flat(),
            Vec3::new(LANDING_SITE_RADIUS + 500.0, 0.0, 0.0),
            pitch(-1.2),
        );
        let t = Theme::default();
        assert_eq!(pixel(&p, 50, 36), rgb(t.shade(FLAT)));
    }

    #[test]
    fn a_crater_wall_facing_the_sun_is_brighter() {
        // Straight down over West crater from 600 m: body +Z (the image's top) points down… so
        // pitch the nose 90° down; the image's top is then downrange (west), its bottom uprange.
        let terrain = Terrain::new(0x0A11_0011);
        let above = Vec3::new(LANDING_SITE_RADIUS + 600.0, WEST_CRATER.1, WEST_CRATER.0);
        let p = view(&terrain, above, pitch(-std::f64::consts::FRAC_PI_2));
        // The crater spans ±90 m, ±0.15 rad at 600 m: about ±10 pixels from the centre (36).
        let west_wall = pixel(&p, 50, 36 - 5);
        let east_wall = pixel(&p, 50, 36 + 5);
        // Lit from the east, the western inner wall faces the Sun.
        assert!(west_wall[0] > east_wall[0], "{west_wall:?} {east_wall:?}");
    }

    #[test]
    fn the_view_is_a_pure_function_of_its_inputs() {
        let terrain = Terrain::new(0x0A11_0011);
        let at = Vec3::new(LANDING_SITE_RADIUS + 2_000.0, 0.0, -8_000.0);
        let a = view(&terrain, at, pitch(-0.8));
        let b = view(&terrain, at, pitch(-0.8));
        assert!((0..72).all(|y| (0..100).all(|x| pixel(&a, x, y) == pixel(&b, x, y))));
        // Craters show: not every ground pixel has the same shade.
        let shades: std::collections::BTreeSet<_> = (40..72)
            .flat_map(|y| (0..100).map(move |x| (x, y)))
            .map(|(x, y)| pixel(&a, x, y))
            .collect();
        assert!(shades.len() > 5, "{}", shades.len());
    }
}
