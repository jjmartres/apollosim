//! The commander's forward window, with the landing point designator (APS-53).
//!
//! [`CommanderWindow`] shows the [`TerrainView`] through the outline of the commander's window as
//! seen from his design eye ([`OUTLINE`], SRC-29 figure 25), the cabin around it, and the landing
//! point designator (LPD): a vertical scale of depression angles below the body Z axis, the angle
//! the computer displays in N64 [SRC-18 §6, Eq. (6.8)], and a horizontal line at the Z axis's
//! level; the designated site is marked where it is seen. Terrain, outline, scale and marker share
//! one [`Camera`], aimed at the outline's centre and fitted to the area.
//!
//! In the rendezvous (APS-103) the command module is drawn where it is seen: a bright dot far off,
//! a disc of its 11 m length's apparent size as it nears.
//!
//! Simplifications: the eye looks from the vehicle's origin, not from the design eye half a metre
//! away (parallax under 0.1° beyond 300 m); the two reticles of the real LPD, which the commander
//! lines up to register his eye, are one; the graduations every 5°, labelled every 10°, are a
//! placeholder until the etching is documented.

use apollosim_sim::{
    math::{Quat, Vec3},
    sky::Sky,
    terrain::Terrain,
};
use ratatui::{buffer::Buffer, layout::Rect, style::Color};

use super::{
    canvas::{Pixels, overlay},
    terrain_view::{Camera, TerrainView, direction},
};
use crate::theme::Theme;

/// The outline of the commander's window seen from his design eye, (visual heading, elevation) in
/// degrees, heading left positive [SRC-29 fig. 25]: 10° above the Z axis to 65° below (the LPD's
/// lower edge [SRC-18 §15]), 13° right to 82° left.
pub const OUTLINE: [(f64, f64); 21] = [
    (-9.5, 9.5),
    (-12.0, 7.0),
    (-13.0, 2.0),
    (-12.5, -10.0),
    (-11.0, -24.0),
    (-9.0, -40.0),
    (-7.0, -51.0),
    (-5.0, -59.0),
    (-2.5, -64.5),
    (2.0, -65.5),
    (19.0, -64.0),
    (43.0, -56.0),
    (63.0, -41.5),
    (77.0, -24.0),
    (82.5, -8.0),
    (81.0, 0.0),
    (76.0, 4.0),
    (67.0, 9.0),
    (50.0, 10.0),
    (20.0, 10.5),
    (0.0, 10.5),
];

/// The deepest graduation of the LPD scale, degrees below the Z axis: the window's lower edge.
pub const LPD_MAX: f64 = 65.0;
/// One graduation of the scale, degrees.
pub const GRADUATION: f64 = 5.0;

const DEG: f64 = std::f64::consts::PI / 180.0;
/// The command and service module's length, metres: its size in the window.
pub const CSM_LENGTH: f64 = 11.0;

/// The body direction seen at an LPD angle of `angle` degrees: in the X-Z plane, `angle` below Z.
pub fn lpd_direction(angle: f64) -> Vec3 {
    direction(0.0, -angle * DEG)
}

/// Whether the body direction `d` passes through the window.
pub fn through_window(d: Vec3) -> bool {
    let heading = (-d.y).atan2(d.z) / DEG;
    let elevation = (d.x / d.norm()).clamp(-1.0, 1.0).asin() / DEG;
    // Even-odd rule on the outline.
    let mut inside = false;
    for (i, &(xi, yi)) in OUTLINE.iter().enumerate() {
        let (xj, yj) = OUTLINE[(i + OUTLINE.len() - 1) % OUTLINE.len()];
        if (yi > elevation) != (yj > elevation)
            && heading < xi + (elevation - yi) * (xj - xi) / (yj - yi)
        {
            inside = !inside;
        }
    }
    inside && d.z > 0.0
}

/// The commander's view through his forward window.
#[derive(Clone, Copy, Debug)]
pub struct CommanderWindow<'a> {
    theme: &'a Theme,
    terrain: &'a Terrain,
    position: Vec3,
    attitude: Quat,
    sun: Vec3,
    site: Option<Vec3>,
    target: Option<Vec3>,
    sky: Option<Sky>,
    stars: &'a [Vec3],
    shadow: bool,
    dust: Option<(f64, f64)>,
}

impl<'a> CommanderWindow<'a> {
    /// The window of the LM at `position` with `attitude` (body to simulation frame), lit by the
    /// unit vector toward the Sun `sun`.
    pub fn new(
        theme: &'a Theme,
        terrain: &'a Terrain,
        position: Vec3,
        attitude: Quat,
        sun: Vec3,
    ) -> Self {
        CommanderWindow {
            theme,
            terrain,
            position,
            attitude,
            sun,
            site: None,
            target: None,
            sky: None,
            stars: &[],
            shadow: false,
            dust: None,
        }
    }

    /// Casts the LM's shadow (see [`TerrainView::shadow`]).
    pub fn shadow(mut self) -> Self {
        self.shadow = true;
        self
    }

    /// Raises the descent engine's dust (see [`TerrainView::dust`]).
    pub fn dust(mut self, thrust: f64, time: f64) -> Self {
        self.dust = Some((thrust, time));
        self
    }

    /// Adds the sky: the Earth of `sky` and the `stars` (unit vectors, simulation frame), seen
    /// through the window only.
    pub fn sky(mut self, sky: Sky, stars: &'a [Vec3]) -> Self {
        self.sky = Some(sky);
        self.stars = stars;
        self
    }

    /// Marks the designated landing site, in the simulation frame.
    pub fn site(mut self, site: Vec3) -> Self {
        self.site = Some(site);
        self
    }

    /// Shows the command module at `position` (simulation frame), if it is seen (APS-103).
    pub fn target(mut self, position: Vec3) -> Self {
        self.target = Some(position);
        self
    }

    /// Where the command module appears in an image of `w` × `h` displayed pixels, and its
    /// apparent radius in pixels (half a pixel at least), if it is seen through the window.
    pub fn target_marker(&self, w: usize, h: usize) -> Option<(f64, f64, f64)> {
        let d = self
            .attitude
            .conjugate()
            .rotate(self.target? - self.position);
        if !through_window(d) {
            return None;
        }
        let camera = self.camera_here(w, h);
        let (x, y) = camera.project(d)?;
        let radius = (CSM_LENGTH / 2.0 / d.norm().max(1.0) * camera.focal).max(0.5);
        Some((x, y, radius))
    }

    /// The camera for an image of `w` × `h` displayed pixels: aimed at the outline's centre, the
    /// whole outline inside; square pixels.
    pub fn camera(w: usize, h: usize) -> Camera {
        Self::camera_for(w, h, 1.0)
    }

    /// The camera of this window's theme, whose pixels are [`Theme::pixel_aspect`] times taller
    /// than wide (APS-116).
    fn camera_here(&self, w: usize, h: usize) -> Camera {
        Self::camera_for(w, h, self.theme.pixel_aspect())
    }

    /// As [`CommanderWindow::camera`], for displayed pixels `aspect` times taller than wide.
    pub fn camera_for(w: usize, h: usize, aspect: f64) -> Camera {
        let (mut left, mut right, mut top, mut bottom) = (f64::MIN, f64::MAX, f64::MIN, f64::MAX);
        for &(hd, el) in &OUTLINE {
            left = left.max(hd);
            right = right.min(hd);
            top = top.max(el);
            bottom = bottom.min(el);
        }
        let (heading, elevation) = ((left + right) / 2.0 * DEG, (top + bottom) / 2.0 * DEG);
        // The outline's extent at unit focal distance, its edges sampled.
        let unit = Camera::new(heading, elevation, 2.0 * 0.5_f64.atan(), 1, 1);
        let (mut x, mut y) = (0.0_f64, 0.0_f64);
        for i in 0..OUTLINE.len() {
            let (a, b) = (OUTLINE[i], OUTLINE[(i + 1) % OUTLINE.len()]);
            for k in 0..=8 {
                let t = f64::from(k) / 8.0;
                let d = direction((a.0 + (b.0 - a.0) * t) * DEG, (a.1 + (b.1 - a.1) * t) * DEG);
                if let Some((px, py)) = unit.project(d) {
                    x = x.max((px - 0.5).abs());
                    y = y.max((py - 0.5).abs());
                }
            }
        }
        // One pixel of margin all round.
        let focal = ((w as f64 / 2.0 - 1.0) / x)
            .min((h as f64 / 2.0 - 1.0) * aspect / y)
            .max(0.1);
        let fov = 2.0 * ((w as f64 / 2.0) / focal).atan();
        Camera::new(heading, elevation, fov, w, h).with_aspect(aspect)
    }

    /// Where the designated site appears in an image of `w` × `h` displayed pixels, if it is seen
    /// through the window.
    pub fn marker(&self, w: usize, h: usize) -> Option<(f64, f64)> {
        let d = self.attitude.conjugate().rotate(self.site? - self.position);
        through_window(d)
            .then(|| self.camera_here(w, h).project(d))
            .flatten()
    }

    /// Renders the window into `area` of `buf`, through the caller's raster `pixels` (resized to
    /// the area, reused frame after frame).
    pub fn render(&self, area: Rect, buf: &mut Buffer, pixels: &mut Pixels) {
        let area = area.intersection(buf.area);
        pixels.resize(area.width, area.height);
        let (w, h) = (pixels.width() / 2, pixels.height() / 2);
        if w == 0 || h == 0 {
            return;
        }
        let camera = self.camera_here(w, h);
        let fov = 2.0 * ((w as f64 / 2.0) / camera.focal).atan();
        let heading = (-camera.forward.y).atan2(camera.forward.z);
        let elevation = camera.forward.x.asin();
        let mut inside = vec![false; w * h];
        for py in 0..h {
            for px in 0..w {
                inside[py * w + px] = through_window(camera.ray(px as f64 + 0.5, py as f64 + 0.5));
            }
        }
        let mut view = TerrainView::new(
            self.theme,
            self.terrain,
            self.position,
            self.attitude,
            self.sun,
        )
        .aim(heading, elevation)
        .fov(fov);
        if let Some(sky) = self.sky {
            view = view.sky(sky, self.stars);
        }
        if self.shadow {
            view = view.shadow();
        }
        if let Some((thrust, time)) = self.dust {
            view = view.dust(thrust, time);
        }
        view.paint_through(pixels, Some(&inside));
        // The cabin around the window.
        let cabin = rgb(self.theme.surface0);
        for py in 0..h {
            for px in 0..w {
                if !inside[py * w + px] {
                    pixels.set_pixel(px, py, cabin);
                }
            }
        }
        let dot = |x: f64, y: f64, c: [u8; 3], pixels: &mut Pixels| {
            let (px, py) = (x.floor(), y.floor());
            if px >= 0.0 && py >= 0.0 && (px as usize) < w && (py as usize) < h {
                let (px, py) = (px as usize, py as usize);
                if inside[py * w + px] {
                    pixels.set_pixel(px, py, c);
                }
            }
        };
        // The LPD scale: the vertical line, graduations every 5°, longer every 10°.
        let reticle = rgb(self.theme.peach);
        let mut labels = Vec::new();
        let steps = (LPD_MAX * 4.0) as usize;
        for k in 0..=steps {
            if let Some((x, y)) = camera.project(lpd_direction(k as f64 / 4.0)) {
                dot(x, y, reticle, pixels);
            }
        }
        for k in 0..=(LPD_MAX / GRADUATION) as usize {
            let angle = k as f64 * GRADUATION;
            if let Some((x, y)) = camera.project(lpd_direction(angle)) {
                let major = k % 2 == 0;
                let half = if major { 2.0 } else { 1.0 };
                let mut t = -half;
                while t <= half {
                    dot(x + t, y, reticle, pixels);
                    t += 1.0;
                }
                if major && k > 0 {
                    labels.push((x + half + 1.0, y, format!("{angle:.0}")));
                }
            }
        }
        // The horizontal line at the Z axis's level, graduated every 5° of heading.
        for k in -60..=340 {
            let heading = f64::from(k) / 4.0;
            if let Some((x, y)) = camera.project(direction(heading * DEG, 0.0)) {
                dot(x, y, reticle, pixels);
                if k % 20 == 0 {
                    dot(x, y + 1.0, reticle, pixels);
                }
            }
        }
        // The designated site.
        let site = self.marker(w, h);
        if let Some((x, y)) = site {
            let mark = rgb(self.theme.green);
            for (dx, dy) in [(0.0, 0.0), (-2.0, 0.0), (2.0, 0.0), (0.0, -2.0), (0.0, 2.0)] {
                dot(x + dx, y + dy, mark, pixels);
            }
        }
        // The command module.
        if let Some((x, y, r)) = self.target_marker(w, h) {
            let bright = rgb(self.theme.text);
            let reach = r.ceil() as i32;
            let aspect = camera.aspect;
            for dy in -reach..=reach {
                for dx in -reach..=reach {
                    let (cx, cy) = (x.floor() + f64::from(dx), y.floor() + f64::from(dy));
                    let up = f64::from(dy) * aspect;
                    if (f64::from(dx).powi(2) + up.powi(2)).sqrt() <= r.max(0.5) {
                        dot(cx, cy, bright, pixels);
                    }
                }
            }
        }
        pixels.draw(buf, area.x, area.y);
        // The scale's labels, where they fit inside the window.
        let text = self.theme.peach;
        for (x, y, label) in labels {
            let (cx, cy) = (x.ceil() as usize, (y / 2.0).floor() as usize);
            let fits = (0..label.len()).all(|i| {
                let px = cx + i;
                px < w && 2 * cy + 1 < h && inside[2 * cy * w + px] && inside[(2 * cy + 1) * w + px]
            });
            if fits {
                overlay(
                    buf,
                    area.x + cx as u16,
                    area.y + cy as u16,
                    &label,
                    text,
                    false,
                );
            }
        }
    }
}

fn rgb(c: Color) -> [u8; 3] {
    match c {
        Color::Rgb(r, g, b) => [r, g, b],
        _ => [0, 0, 0],
    }
}

#[cfg(test)]
mod tests {
    use apollosim_agc::simplified::lpd_angle;
    use apollosim_sim::{
        moon::{LANDING_SITE_RADIUS, sun},
        sky::{TOUCHDOWN, sky, stars},
    };

    use super::*;
    use crate::widgets::test_support::stays_inside;

    const W: u16 = 100;
    const H: u16 = 36;

    /// The LM 2 km up and 5 km uprange, pitched back as in P64: its thrust axis (X) leans `lean`
    /// radians uprange, its nose (Z) as much above the horizontal. The site, 21.8° below the
    /// horizontal, is then seen 21.8° + `lean` below Z.
    fn approach(lean: f64) -> (Vec3, Quat) {
        let position = Vec3::new(LANDING_SITE_RADIUS + 2_000.0, 0.0, -5_000.0);
        // A rotation about the body Y axis: the nose (+Z) toward +X (up).
        let h = lean / 2.0;
        (position, Quat::new(h.cos(), 0.0, h.sin(), 0.0))
    }

    fn site() -> Vec3 {
        Vec3::new(LANDING_SITE_RADIUS, 0.0, 0.0)
    }

    fn render(window: &CommanderWindow) -> (Buffer, Pixels) {
        let area = Rect::new(0, 0, W, H);
        let mut buf = Buffer::empty(area);
        let mut pixels = Pixels::new();
        window.render(area, &mut buf, &mut pixels);
        (buf, pixels)
    }

    #[test]
    fn the_outline_follows_figure_25() {
        // Straight ahead, the LPD's lower edge, far left: inside; above, below, far right: not.
        assert!(through_window(direction(0.0, -DEG)));
        assert!(through_window(lpd_direction(64.0)));
        assert!(through_window(direction(75.0 * DEG, -10.0 * DEG)));
        assert!(!through_window(direction(0.0, 15.0 * DEG)));
        assert!(!through_window(lpd_direction(67.0)));
        assert!(!through_window(direction(-20.0 * DEG, -10.0 * DEG)));
        assert!(!through_window(direction(std::f64::consts::PI, 0.0)));
    }

    #[test]
    fn the_window_keeps_its_shape_on_tall_pixels() {
        // The outline's height over its width on screen, at a pixel aspect.
        let shape = |aspect: f64| {
            let camera = CommanderWindow::camera_for(100, 72, aspect);
            let (mut rows, mut columns) = (0, 0);
            for py in 0..72 {
                let row = (0..100)
                    .filter(|&px| through_window(camera.ray(px as f64 + 0.5, py as f64 + 0.5)))
                    .count();
                columns = columns.max(row);
                rows += usize::from(row > 0);
            }
            rows as f64 * aspect / columns as f64
        };
        let (square, tall) = (shape(1.0), shape(1.285));
        assert!((tall / square - 1.0).abs() < 0.06, "{square} {tall}");
    }

    #[test]
    fn the_cabin_surrounds_the_window() {
        let t = Theme::default();
        let terrain = Terrain::flat();
        let (position, attitude) = approach(0.4);
        let window = CommanderWindow::new(&t, &terrain, position, attitude, sun());
        let (_, pixels) = render(&window);
        let camera = CommanderWindow::camera(100, 72);
        let cabin = rgb(t.surface0);
        let mut views = 0;
        for py in 0..72 {
            for px in 0..100 {
                let d = camera.ray(px as f64 + 0.5, py as f64 + 0.5);
                let c = pixels.get(2 * px, 2 * py).unwrap();
                if through_window(d) {
                    assert_ne!(c, cabin);
                    views += 1;
                } else {
                    assert_eq!(c, cabin);
                }
            }
        }
        // The window fills most of the area; every corner of the outline is inside it.
        assert!(views > 3_000, "{views}");
        for &(hd, el) in &OUTLINE {
            let (x, y) = camera.project(direction(hd * DEG, el * DEG)).unwrap();
            assert!((0.0..=100.0).contains(&x) && (0.0..=72.0).contains(&y));
        }
    }

    #[test]
    fn the_marker_sits_at_the_computers_lpd_angle() {
        let t = Theme::default();
        let terrain = Terrain::flat();
        for lean in [0.2, 0.4, 0.6] {
            let (position, attitude) = approach(lean);
            let window = CommanderWindow::new(&t, &terrain, position, attitude, sun()).site(site());
            // The computer's LPD angle for the same state.
            let xnb = attitude.rotate(Vec3::new(1.0, 0.0, 0.0));
            let angle = lpd_angle(
                [site().x, site().y, site().z],
                [position.x, position.y, position.z],
                [xnb.x, xnb.y, xnb.z],
            );
            assert!(angle > 5.0 && angle < LPD_MAX, "{angle}");
            let camera = CommanderWindow::camera(100, 72);
            let (mx, my) = window.marker(100, 72).unwrap();
            let (sx, sy) = camera.project(lpd_direction(angle)).unwrap();
            assert!((mx - sx).abs() < 1.0 && (my - sy).abs() < 1.0, "{lean}");
            // Drawn: the marker's colour at its pixel.
            let (_, pixels) = render(&window);
            assert_eq!(
                pixels.get(2 * mx as usize, 2 * my as usize),
                Some(rgb(t.green))
            );
        }
    }

    #[test]
    fn columbia_is_a_dot_far_off_and_grows_as_it_nears() {
        let t = Theme::default();
        let terrain = Terrain::flat();
        // In orbit, the nose (+Z) on the command module straight ahead.
        let position = Vec3::new(LANDING_SITE_RADIUS + 15_000.0, 0.0, 0.0);
        let attitude = Quat::new(1.0, 0.0, 0.0, 0.0);
        let window = CommanderWindow::new(&t, &terrain, position, attitude, sun());
        assert_eq!(window.target_marker(100, 72), None);
        let ahead = |range: f64| position + Vec3::new(0.0, 0.0, range);
        let (x, y, far) = window
            .target(ahead(100_000.0))
            .target_marker(100, 72)
            .unwrap();
        let camera = CommanderWindow::camera(100, 72);
        let (cx, cy) = camera.project(Vec3::new(0.0, 0.0, 1.0)).unwrap();
        assert!((x - cx).abs() < 1e-9 && (y - cy).abs() < 1e-9);
        assert_eq!(far, 0.5, "a dot");
        let (_, _, near) = window.target(ahead(30.0)).target_marker(100, 72).unwrap();
        assert!(near > 3.0, "{near}");
        let (_, pixels) = render(&window.target(ahead(100_000.0)));
        assert_eq!(
            pixels.get(2 * x as usize, 2 * y as usize),
            Some(rgb(t.text))
        );
        // Behind: not seen.
        let behind = position + Vec3::new(0.0, 0.0, -1_000.0);
        assert_eq!(window.target(behind).target_marker(100, 72), None);
    }

    #[test]
    fn no_marker_behind_or_outside_the_window() {
        let t = Theme::default();
        let terrain = Terrain::flat();
        let (position, attitude) = approach(0.4);
        let window = CommanderWindow::new(&t, &terrain, position, attitude, sun());
        assert_eq!(window.marker(100, 72), None);
        // Behind the LM.
        let behind = Vec3::new(LANDING_SITE_RADIUS, 0.0, -20_000.0);
        assert_eq!(window.site(behind).marker(100, 72), None);
        // Far to the right, outside the outline.
        let right = Vec3::new(LANDING_SITE_RADIUS, 5_000.0, -4_000.0);
        assert_eq!(window.site(right).marker(100, 72), None);
    }

    #[test]
    fn the_scale_is_drawn_and_labelled() {
        let t = Theme::default();
        let terrain = Terrain::flat();
        let (position, attitude) = approach(0.4);
        let window = CommanderWindow::new(&t, &terrain, position, attitude, sun());
        let (buf, pixels) = render(&window);
        let camera = CommanderWindow::camera(100, 72);
        let (x, y) = camera.project(lpd_direction(30.0)).unwrap();
        assert_eq!(
            pixels.get(2 * x as usize, 2 * y as usize),
            Some(rgb(t.peach))
        );
        let text: String = (0..H)
            .flat_map(|y| (0..W).map(move |x| (x, y)))
            .map(|(x, y)| buf[(x, y)].symbol().to_string())
            .collect();
        for label in ["10", "30", "50"] {
            assert!(text.contains(label), "{label}");
        }
    }

    #[test]
    fn stays_inside_its_area() {
        let terrain = Terrain::flat();
        let (position, attitude) = approach(0.4);
        stays_inside(|t, area, buf| {
            CommanderWindow::new(t, &terrain, position, attitude, sun())
                .site(site())
                .render(area, buf, &mut Pixels::new());
        });
    }

    #[test]
    fn the_earth_is_out_the_front_window_windows_up() {
        // Braking windows-up: the thrust axis (X) uprange, the nose (Z) 80° above the horizontal.
        let (position, attitude) = approach(80.0 * DEG);
        let sky = sky(TOUCHDOWN);
        // In body axes, the Earth lies inside the outline [SRC-06: "right out our front window"].
        let body = attitude.conjugate().rotate(sky.earth);
        assert!(through_window(body), "{body:?}");
        let terrain = Terrain::new(0x0A11_0011);
        let theme = Theme::default();
        let base = CommanderWindow::new(&theme, &terrain, position, attitude, sun());
        let (_, without) = render(&base);
        let (_, with) = render(&base.sky(sky, &[]));
        let camera = CommanderWindow::camera(usize::from(W), usize::from(H) * 2);
        let (x, y) = camera.project(body).unwrap();
        let (px, py) = (x as usize, y as usize);
        assert_ne!(with.get(2 * px, 2 * py), without.get(2 * px, 2 * py));
    }

    #[test]
    fn stars_show_through_the_window_only_with_no_ground_in_it() {
        let terrain = Terrain::new(0x0A11_0011);
        let theme = Theme::default();
        let catalogue = stars(TOUCHDOWN);
        let count = |p: &Pixels| {
            let star = rgb(theme.glow());
            let mut n = 0;
            for y in 0..p.height() {
                for x in 0..p.width() {
                    n += usize::from(p.get(x, y) == Some(star));
                }
            }
            n
        };
        // Ground in the window: no stars.
        let (position, attitude) = approach(0.4);
        let view = CommanderWindow::new(&theme, &terrain, position, attitude, sun());
        assert_eq!(
            render(&view.sky(sky(TOUCHDOWN), &catalogue)).1,
            render(&view).1
        );
        // The nose straight up: only sky, some stars.
        let (position, attitude) = approach(std::f64::consts::FRAC_PI_2);
        let view = CommanderWindow::new(&theme, &terrain, position, attitude, sun())
            .sky(sky(TOUCHDOWN), &catalogue);
        let (_, pixels) = render(&view);
        assert!(count(&pixels) > 0);
    }

    #[test]
    fn the_shadow_lies_downrange_in_the_window() {
        // P66: upright 20 m over the site, the window facing downrange.
        let position = Vec3::new(LANDING_SITE_RADIUS + 20.0, 0.0, 0.0);
        let terrain = Terrain::new(0x0A11_0011);
        let theme = Theme::default();
        let away = -sun();
        assert!(through_window(away));
        let base = CommanderWindow::new(&theme, &terrain, position, Quat::IDENTITY, sun());
        let (_, lit) = render(&base);
        let (_, dark) = render(&base.shadow());
        let camera = CommanderWindow::camera(usize::from(W), usize::from(H) * 2);
        let (x, y) = camera.project(away).unwrap();
        let (px, py) = (2 * x as usize, 2 * y as usize);
        let brightness = |p: &Pixels| {
            p.get(px, py)
                .unwrap()
                .iter()
                .map(|&v| u32::from(v))
                .sum::<u32>()
        };
        assert!(
            brightness(&dark) < brightness(&lit),
            "{:?} {:?}",
            dark.get(px, py),
            lit.get(px, py)
        );
        // And the dust veils the window too.
        let (_, dusty) = render(&base.dust(1.0, 0.0));
        assert_ne!(dusty, lit);
    }
}
