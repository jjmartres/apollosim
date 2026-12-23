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
//! The sky (APS-54), given one with [`TerrainView::sky`]: the Earth as a disc of its apparent size,
//! lit on the Sun's side, its edge blended by the same sub-rays; the navigation stars as single
//! points, only when no ground is in view: the eye adapted to the sunlit surface sees none.
//!
//! Near the ground (APS-55), given [`TerrainView::shadow`], ground the LM hides from the Sun gets the
//! ambient light only ([`apollosim_sim::shape`], the view's position taken as the LM's gimbal
//! pivot); given [`TerrainView::dust`], below 100 ft the descent engine's blast veils the ground in
//! a sheet of dust moving radially outward, denser lower down and with more thrust [SRC-08 §4.10,
//! §11.2.1].
//!
//! Simplifications: relief shades the ground but does not hide it nor cast shadows (the rays stop on
//! the sphere); the Sun itself is not drawn; the Earth's night side is uniformly dark (no
//! earthshine, no clouds).

use apollosim_sim::{
    math::{Quat, Vec3},
    moon::LANDING_SITE_RADIUS,
    shape,
    sky::Sky,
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
/// The Earth's night side: this share of its day colour over the sky.
const NIGHT: f64 = 0.08;
/// Dust appears below 100 ft above the ground [SRC-08 §4.10], in metres.
pub const DUST_ONSET: f64 = 100.0 * 0.3048;
/// The dust's opacity at full thrust on the ground: the ground stays visible through it [SRC-06,
/// Armstrong's debrief] (placeholder).
const DUST_MAX: f64 = 0.6;
/// The radius, in metres, where the sheet's opacity halves (placeholder).
const DUST_REACH: f64 = 60.0;
/// The streaks: sectors around the blast, cells along them, in metres, moving outward in m/s
/// (placeholders).
const DUST_SECTORS: f64 = 96.0;
const DUST_CELL: f64 = 4.0;
const DUST_SPEED: f64 = 15.0;
/// The brightness of the sunlit dust.
const DUST_GLOW: f64 = 0.7;
/// A sphere holding the LM, body axes: its shadow test starts with it.
const LM_BOUND: (Vec3, f64) = (Vec3::new(1.5, 0.0, 0.0), 6.2);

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
    sky: Option<Sky>,
    stars: &'a [Vec3],
    shadow: bool,
    dust: Option<(f64, f64)>,
}

/// What the ground's shading needs near the ground, fixed for a frame.
struct Low {
    /// The LM's bounding sphere's centre, simulation frame, and the Sun in body axes.
    shadow: Option<(Vec3, Vec3)>,
    /// The point under the LM, the local cross-range and downrange axes, the opacity before the
    /// falloff and streaks, and the streaks' outward shift in cells.
    dust: Option<(Vec3, Vec3, Vec3, f64, f64)>,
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
    /// The height of a displayed pixel over its width (APS-116): 1.0 from [`Camera::new`].
    pub aspect: f64,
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
            aspect: 1.0,
        }
    }

    /// The same camera for displayed pixels `aspect` times taller than wide, so that the image
    /// keeps its proportions on screen (see [`Theme::pixel_aspect`](crate::theme::Theme)).
    pub fn with_aspect(self, aspect: f64) -> Camera {
        Camera { aspect, ..self }
    }

    /// The body direction (not unit) through the image point (`x`, `y`).
    pub fn ray(&self, x: f64, y: f64) -> Vec3 {
        self.up * ((self.centre.1 - y) * self.aspect)
            + self.right * (x - self.centre.0)
            + self.forward * self.focal
    }

    /// Where the body direction `d` appears in the image, if it lies ahead of the camera.
    pub fn project(&self, d: Vec3) -> Option<(f64, f64)> {
        let z = d.dot(self.forward);
        (z > 0.0).then(|| {
            let k = self.focal / z;
            (
                self.centre.0 + k * d.dot(self.right),
                self.centre.1 - k * d.dot(self.up) / self.aspect,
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
            sky: None,
            stars: &[],
            shadow: false,
            dust: None,
        }
    }

    /// Casts the LM's shadow, the view's position taken as its gimbal pivot.
    pub fn shadow(mut self) -> Self {
        self.shadow = true;
        self
    }

    /// Raises the descent engine's dust at `thrust` (fraction of the rated thrust, 0–1), `time`
    /// seconds into the run.
    pub fn dust(mut self, thrust: f64, time: f64) -> Self {
        self.dust = Some((thrust.clamp(0.0, 1.0), time));
        self
    }

    /// The frame's near-ground state.
    fn low(&self) -> Low {
        let p = self.position;
        let shadow = self.shadow.then(|| {
            let inverse = self.attitude.conjugate();
            (
                p + self.attitude.rotate(LM_BOUND.0),
                inverse.rotate(self.sun),
            )
        });
        let dust = self.dust.and_then(|(thrust, time)| {
            let height = self.terrain.altitude(p);
            let ramp = (1.0 - height / DUST_ONSET).clamp(0.0, 1.0);
            let strength = DUST_MAX * thrust * ramp;
            (strength > 0.0).then(|| {
                let up = p * p.norm().recip();
                let under = up * LANDING_SITE_RADIUS;
                let tangent = |a: Vec3| {
                    let v = a - up * a.dot(up);
                    v * v.norm().recip()
                };
                (
                    under,
                    tangent(Vec3::new(0.0, 1.0, 0.0)),
                    tangent(Vec3::new(0.0, 0.0, 1.0)),
                    strength,
                    DUST_SPEED * time / DUST_CELL,
                )
            })
        });
        Low { shadow, dust }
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

    /// Adds the sky: the Earth of `sky` and the `stars` (unit vectors, simulation frame).
    pub fn sky(mut self, sky: Sky, stars: &'a [Vec3]) -> Self {
        self.sky = Some(sky);
        self.stars = stars;
        self
    }

    /// Paints the view into every displayed pixel of `pixels`.
    pub fn paint(&self, pixels: &mut Pixels) {
        self.paint_through(pixels, None);
    }

    /// Paints the view into the displayed pixels of `pixels` that `inside` marks (row-major, one
    /// flag per displayed pixel), or all of them; only those decide whether ground is in view.
    pub fn paint_through(&self, pixels: &mut Pixels, inside: Option<&[bool]>) {
        let (w, h) = (pixels.width() / 2, pixels.height() / 2);
        if w == 0 || h == 0 {
            return;
        }
        let shown = |px: usize, py: usize| inside.is_none_or(|m| m[py * w + px]);
        let sky = rgb(self.theme.void());
        let camera = Camera::new(self.heading, self.elevation, self.fov, w, h)
            .with_aspect(self.theme.pixel_aspect());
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
            let low = self.low();
            let ground = self.shade(&low, &mut Sampler::new(self.terrain), p, p, angle, 0.0);
            for py in 0..h {
                for px in 0..w {
                    pixels.set_pixel(px, py, ground);
                }
            }
            return;
        }
        // The Earth: its direction, the sine of its angular radius, the cosine of the cone where a
        // pixel may touch it, and its colours.
        let day = rgb(self.theme.blue);
        let night = blend(sky, day, NIGHT);
        let earth = self.sky.map(|s| {
            let near = (s.earth_radius + 2.0 * angle).cos();
            (s.earth, s.earth_radius.sin(), near, s.sun)
        });
        // The sky's colour along unit `d`: the Earth's sphere, lit by Lambert, or deep space.
        let background = |d: Vec3| {
            if let Some((e, r, _, sun)) = earth {
                let b = d.dot(e);
                let disc = b * b - 1.0 + r * r;
                if b > 0.0 && disc >= 0.0 {
                    let n = (d * (b - disc.sqrt()) - e) * r.recip();
                    return blend(night, day, n.dot(sun).max(0.0));
                }
            }
            sky
        };
        let near_earth = |d: Vec3| earth.is_some_and(|(e, _, near, _)| d.dot(e) > near);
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
        let low = self.low();
        let mut ground_seen = false;
        for py in 0..h {
            for px in 0..w {
                if !shown(px, py) {
                    continue;
                }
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
                ground_seen |= covered > 0;
                // The sky behind: the mean of the sub-rays that miss the ground, near the Earth.
                let behind = if near_earth(centre) && covered < 4 {
                    let mut sum = [0.0; 3];
                    for (d, _) in subs.iter().zip(&hits).filter(|(_, h)| h.is_none()) {
                        let c = background(*d);
                        for k in 0..3 {
                            sum[k] += f64::from(c[k]);
                        }
                    }
                    let n = (4 - covered) as f64;
                    sum.map(|v| (v / n).round() as u8)
                } else {
                    sky
                };
                let colour = if covered == 0 {
                    behind
                } else {
                    // Shaded where the centre lands, or a sub-ray that does.
                    let (d, t) = hit(centre)
                        .map(|t| (centre, t))
                        .or_else(|| hits.into_iter().flatten().next())
                        .unwrap_or((centre, 0.0));
                    let ground = self.shade(&low, &mut sampler, p + d * t, d, angle, t);
                    if covered == 4 {
                        ground
                    } else {
                        blend(behind, ground, covered as f64 / 4.0)
                    }
                };
                pixels.set_pixel(px, py, colour);
            }
        }
        if ground_seen {
            return;
        }
        // Only sky in view: the stars, where the Earth does not hide them.
        let star = rgb(self.theme.glow());
        for &s in self.stars {
            if near_earth(s) {
                continue;
            }
            if let Some((x, y)) = world.project(s) {
                let (px, py) = (x.floor(), y.floor());
                if px >= 0.0 && py >= 0.0 && (px as usize) < w && (py as usize) < h {
                    let (px, py) = (px as usize, py as usize);
                    if shown(px, py) {
                        pixels.set_pixel(px, py, star);
                    }
                }
            }
        }
    }

    /// The colour of the ground at `q` on the sphere, seen along `d` from `t` metres by a pixel
    /// `angle` radians wide.
    fn shade(
        &self,
        low: &Low,
        sampler: &mut Sampler,
        q: Vec3,
        d: Vec3,
        angle: f64,
        t: f64,
    ) -> [u8; 3] {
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
        let light = if self.shaded(low, q) { 0.0 } else { light };
        let ground = rgb(self
            .theme
            .shade((AMBIENT + (FLAT - AMBIENT) * light).min(1.0)));
        match low.dust {
            Some(dust) => blend(
                ground,
                rgb(self.theme.shade(DUST_GLOW)),
                haze(dust, q, footprint),
            ),
            None => ground,
        }
    }

    /// Whether the LM hides the Sun from the ground at `q`.
    fn shaded(&self, low: &Low, q: Vec3) -> bool {
        let Some((centre, sun)) = low.shadow else {
            return false;
        };
        // The bounding sphere first: most of the ground is far from the shadow.
        let w = centre - q;
        let along = w.dot(self.sun);
        if along <= 0.0 || w.dot(w) - along * along > LM_BOUND.1 * LM_BOUND.1 {
            return false;
        }
        let origin = self.attitude.conjugate().rotate(q - self.position);
        shape::occludes(origin, sun)
    }
}

/// The dust's opacity over the ground at `q`, seen by a pixel of `footprint` metres: the sheet
/// thins with the distance from under the LM, and its streaks, moving outward, fade where they are
/// smaller than the pixel.
fn haze(
    (under, cross, down, strength, shift): (Vec3, Vec3, Vec3, f64, f64),
    q: Vec3,
    footprint: f64,
) -> f64 {
    let v = q - under;
    let r = v.norm();
    let falloff = 1.0 / (1.0 + (r / DUST_REACH) * (r / DUST_REACH));
    let turn = v.dot(cross).atan2(v.dot(down)) / std::f64::consts::TAU + 0.5;
    let sector = (turn * DUST_SECTORS).floor() as i64;
    let x = r / DUST_CELL - shift;
    let cell = x.floor();
    let f = x - cell;
    let (a, b) = (noise(sector, cell as i64), noise(sector, cell as i64 + 1));
    let n = a + (b - a) * f;
    let sharp = (1.0 - footprint / DUST_CELL).clamp(0.0, 1.0);
    let streak = 0.5 + sharp * (n - 0.5);
    (strength * falloff * (0.4 + 1.2 * streak)).min(0.95)
}

/// A value in [0, 1) for a streak cell (SplitMix64).
fn noise(sector: i64, cell: i64) -> f64 {
    let mut z = (sector as u64)
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(cell as u64)
        .wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64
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
    use apollosim_sim::{
        moon::sun,
        sky::{TOUCHDOWN, sky as sky_at, stars},
        terrain::WEST_CRATER,
    };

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
    fn a_camera_for_tall_pixels_keeps_angles_square_on_screen() {
        let square = Camera::new(0.0, 0.0, 1.0, 100, 72);
        let tall = square.with_aspect(1.285);
        // Its rays project back.
        for (x, y) in [(3.0, 5.0), (50.0, 36.0), (90.0, 60.0)] {
            let (px, py) = tall.project(tall.ray(x, y) * 2.0).unwrap();
            assert!((px - x).abs() < 1e-9 && (py - y).abs() < 1e-9);
        }
        // Five degrees left and five degrees up: as many pixel widths on screen.
        let five = 5.0_f64.to_radians();
        let (lx, _) = tall.project(direction(five, 0.0)).unwrap();
        let (_, uy) = tall.project(direction(0.0, five)).unwrap();
        let (across, down) = (50.0 - lx, (36.0 - uy) * 1.285);
        assert!((across - down).abs() < 1e-6, "{across} {down}");
        // The rows shrink by the aspect; the columns do not change.
        let (sx, sy) = square.project(direction(five, five)).unwrap();
        let (tx, ty) = tall.project(direction(five, five)).unwrap();
        assert!((sx - tx).abs() < 1e-9);
        assert!(((36.0 - sy) / (36.0 - ty) - 1.285).abs() < 1e-9);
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

    /// The view 1 km above the site, aimed at simulation-frame direction `d`, `fov` wide.
    fn looking_at(d: Vec3, fov: f64) -> TerrainView<'static> {
        static THEME: std::sync::LazyLock<Theme> = std::sync::LazyLock::new(Theme::default);
        static TERRAIN: std::sync::LazyLock<Terrain> =
            std::sync::LazyLock::new(|| Terrain::new(0x0A11_0011));
        let position = Vec3::new(LANDING_SITE_RADIUS + 1_000.0, 0.0, 0.0);
        TerrainView::new(&THEME, &TERRAIN, position, Quat::IDENTITY, sun())
            .aim((-d.y).atan2(d.z), d.x.asin())
            .fov(fov)
    }

    fn painted(view: &TerrainView) -> Pixels {
        let mut p = Pixels::new();
        p.resize(W, H);
        view.paint(&mut p);
        p
    }

    #[test]
    fn the_earth_is_lit_on_the_suns_side() {
        let sky = sky_at(TOUCHDOWN);
        let e = sky.earth;
        // 8° across: the Earth, 1.9°, about 24 displayed pixels wide.
        let view = looking_at(e, 8.0 * std::f64::consts::PI / 180.0).sky(sky, &[]);
        let pixels = painted(&view);
        let world = |d: Vec3| {
            let c = Camera::new((-e.y).atan2(e.z), e.x.asin(), view.fov, 100, 72);
            let (x, y) = c.project(d).unwrap();
            pixels.get(2 * x as usize, 2 * y as usize).unwrap()
        };
        // Toward the Sun across the disc, and away from it, at 0.7 of its radius.
        let across = sky.sun - e * sky.sun.dot(e);
        let across = across * across.norm().recip();
        let r = sky.earth_radius;
        let toward = world(e + across * (0.7 * r));
        let away = world(e - across * (0.7 * r));
        let space = rgb(Theme::default().void());
        let brightness = |c: [u8; 3]| c.iter().map(|&v| u32::from(v)).sum::<u32>();
        assert!(
            brightness(toward) > brightness(away) + 60,
            "{toward:?} {away:?}"
        );
        assert_ne!(away, space);
        assert_eq!(world(e + across * (3.0 * r)), space);
    }

    #[test]
    fn stars_show_only_when_no_ground_is_in_view() {
        let catalogue = stars(TOUCHDOWN);
        // The highest star, overhead: sky only, the star drawn.
        let top = catalogue
            .iter()
            .copied()
            .fold(
                Vec3::new(-1.0, 0.0, 0.0),
                |a, b| if b.x > a.x { b } else { a },
            );
        let view = looking_at(top, FIELD_OF_VIEW);
        let with = painted(&view.sky(sky_at(TOUCHDOWN), &catalogue));
        let star = rgb(Theme::default().glow());
        assert_eq!(with.get(100, 72), Some(star));
        assert_ne!(painted(&view).get(100, 72), Some(star));
        // At the horizon, ground in view: the same image with or without stars.
        let level = Vec3::new(0.0, top.y, top.z);
        let view = looking_at(level * level.norm().recip(), FIELD_OF_VIEW);
        assert_eq!(
            painted(&view.sky(sky_at(TOUCHDOWN), &catalogue)),
            painted(&view)
        );
    }

    /// The view from `height` metres over the site, upright, aimed `depression` radians below the
    /// horizontal downrange-ish along `heading`.
    fn low(height: f64, heading: f64, depression: f64, fov: f64) -> TerrainView<'static> {
        static THEME: std::sync::LazyLock<Theme> = std::sync::LazyLock::new(Theme::default);
        static TERRAIN: std::sync::LazyLock<Terrain> =
            std::sync::LazyLock::new(|| Terrain::new(0x0A11_0011));
        let position = Vec3::new(LANDING_SITE_RADIUS + height, 0.0, 0.0);
        TerrainView::new(&THEME, &TERRAIN, position, Quat::IDENTITY, sun())
            .aim(heading, -depression)
            .fov(fov)
    }

    /// The summed absolute difference of two images.
    fn difference(a: &Pixels, b: &Pixels) -> u64 {
        let mut sum = 0;
        for y in 0..a.height() {
            for x in 0..a.width() {
                let (p, q) = (a.get(x, y).unwrap(), b.get(x, y).unwrap());
                for k in 0..3 {
                    sum += u64::from(p[k].abs_diff(q[k]));
                }
            }
        }
        sum
    }

    #[test]
    fn dust_rises_below_100_ft_with_the_thrust() {
        let down = 30.0 * std::f64::consts::PI / 180.0;
        // Above 100 ft: nothing.
        let high = low(DUST_ONSET + 5.0, 0.0, down, FIELD_OF_VIEW);
        assert_eq!(painted(&high.dust(1.0, 0.0)), painted(&high));
        // Below: more veil with more thrust, none without.
        let view = low(10.0, 0.0, down, FIELD_OF_VIEW);
        let clear = painted(&view);
        let weak = difference(&painted(&view.dust(0.3, 0.0)), &clear);
        let strong = difference(&painted(&view.dust(0.9, 0.0)), &clear);
        assert_eq!(painted(&view.dust(0.0, 0.0)), clear);
        assert!(weak > 0 && strong > weak, "{weak} {strong}");
        // The ground stays visible: the veiled image still varies.
        let veiled = painted(&view.dust(1.0, 0.0));
        let first = veiled.get(0, veiled.height() - 1);
        assert!((0..veiled.width()).any(|x| veiled.get(x, veiled.height() - 1) != first));
        // The streaks move outward with time.
        assert_ne!(painted(&view.dust(0.6, 0.5)), painted(&view.dust(0.6, 0.0)));
    }

    #[test]
    fn the_shadow_falls_away_from_the_sun() {
        // 20 m up: the shadow lies 10.9° below the horizontal, opposite the Sun.
        let away = -sun();
        let heading = (-away.y).atan2(away.z);
        let view = low(
            20.0,
            heading,
            -away.x.asin(),
            20.0 * std::f64::consts::PI / 180.0,
        );
        let lit = painted(&view);
        let dark = painted(&view.shadow());
        let centre = |p: &Pixels| {
            p.get(100, 72)
                .unwrap()
                .iter()
                .map(|&v| u32::from(v))
                .sum::<u32>()
        };
        assert!(centre(&dark) < centre(&lit));
        // Looking toward the Sun's side instead: no shadow there.
        let view = low(
            20.0,
            heading + 1.0,
            -away.x.asin(),
            20.0 * std::f64::consts::PI / 180.0,
        );
        assert_eq!(painted(&view.shadow()), painted(&view));
    }
}
