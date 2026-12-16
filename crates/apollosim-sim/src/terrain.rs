//! The lunar surface around the landing site: a sphere through the site, roughened by craters.
//!
//! Heights are given above the landing-site sphere (radius
//! [`LANDING_SITE_RADIUS`](crate::moon::LANDING_SITE_RADIUS)) as a function of tangent-plane
//! coordinates around the site: `down = R·z/x` downrange and `cross = R·y/x` cross-range, for a
//! point `(x, y, z)` of the simulation frame. Distances are distorted by a few percent at the range
//! of powered descent initiation, which does not matter as every part of the simulator uses the
//! same function.
//!
//! Two crater populations are generated, each from a generator seeded by the terrain seed, the
//! population and the cell indices: small craters (radius 10–250 m, up to ten per 1 km cell) and
//! rare large ones (radius 0.5–3 km, one 10 km cell in four). Small radii are favoured: the radius
//! is r_min + (r_max − r_min)·u² for a uniform u. The height is a pure function of the
//! point and the seed, built from exactly rounded operations only, so it is bit-identical on every
//! platform and can be shared with the window renderer.
//!
//! Simplification: the terrain is procedural, not the real Apollo 11 site; the LROC terrain model
//! [SRC-24] is the later fidelity upgrade.

use crate::{math::Vec3, moon::LANDING_SITE_RADIUS, rng::Rng};

/// The radius of the disc around the landing site kept exactly flat, in metres, so a nominal
/// landing stays possible.
pub const CLEAR_RADIUS: f64 = 200.0;

/// A crater population: generated per square cell.
struct Layer {
    /// Stream constant mixed into the cell seed.
    stream: u64,
    /// Cell side, in metres.
    cell: f64,
    /// The chance that a cell has craters is one in `sparse`; then 1 to `max` of them. With
    /// `sparse` 1, 0 to `max`.
    sparse: u64,
    max: u64,
    /// Radius range, in metres. The rim reaches 1.5 × `r_max`, which must stay below `cell`.
    r_min: f64,
    r_max: f64,
}

const SMALL: Layer = Layer {
    stream: 0x5a11,
    cell: 1_000.0,
    sparse: 1,
    max: 10,
    r_min: 10.0,
    r_max: 250.0,
};

const LARGE: Layer = Layer {
    stream: 0x1a26e,
    cell: 10_000.0,
    sparse: 4,
    max: 1,
    r_min: 500.0,
    r_max: 3_000.0,
};

/// Boulders: at most one per square cell of this side, in metres.
const BOULDER_CELL: f64 = 25.0;
/// One cell in this many has a boulder.
const BOULDER_SPARSE: u64 = 3;
/// Boulder heights, in metres: 0.2 + 1.3·u² for a uniform u.
const BOULDER_MIN: f64 = 0.2;
const BOULDER_MAX: f64 = 1.5;
/// Stream constant of the boulder population.
const BOULDER_STREAM: u64 = 0xb01d;

/// West crater: 180 m across and 30 m deep [SRC-08 §11.1], 400 m uprange (east) of the landing
/// site on the ground track, as it lay from Apollo 11's landing point, the LM approaching westward
/// [SRC-06, landing commentary]. Its shape is the crater profile shared by the whole field
/// (36 m from rim to floor at this size).
pub const WEST_CRATER: (f64, f64) = (-400.0, 0.0);
/// West crater's radius, in metres.
pub const WEST_RADIUS: f64 = 90.0;
/// Its boulder field reaches this far beyond the rim, in metres: blocks up to 5 m across, 100 to
/// 200 m from the rim [SRC-08 §11.1].
const WEST_FIELD: f64 = 200.0;
/// The field's boulders: one per 10 m cell in two, 0.3 to 2.5 m high.
const WEST_CELL: f64 = 10.0;
const WEST_SPARSE: u64 = 2;
const WEST_BOULDER_MIN: f64 = 0.3;
const WEST_BOULDER_MAX: f64 = 2.5;
const WEST_STREAM: u64 = 0x3e57;

/// The ground at a point, at some resolution: [`Terrain::surface`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Surface {
    /// Height above the landing-site sphere, in metres.
    pub height: f64,
    /// Slope: the height's rate of change downrange and cross-range.
    pub slope: (f64, f64),
}

/// Rim-to-floor depth over radius (depth/diameter 0.2), and rim height over radius.
const DEPTH: f64 = 0.4;
const RIM: f64 = 0.08;
/// The rim reaches this many radii from the centre.
const REACH: f64 = 1.5;

/// The terrain of one run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Terrain {
    seed: u64,
    craters: bool,
    /// Whether the boulder fields are there (APS-72's difficulty option).
    boulders: bool,
}

impl Terrain {
    /// The terrain drawn from `seed`.
    pub fn new(seed: u64) -> Self {
        Terrain {
            seed,
            craters: true,
            boulders: true,
        }
    }

    /// A smooth sphere through the landing site, without craters: for tests and calibration.
    pub fn flat() -> Self {
        Terrain {
            seed: 0,
            craters: false,
            boulders: false,
        }
    }

    /// The same terrain with (`true`) or without its boulder fields, the scattered blocks and
    /// West crater's; the craters stay.
    pub fn boulders(self, boulders: bool) -> Self {
        Terrain { boulders, ..self }
    }

    /// Whether the boulder fields are there.
    pub fn has_boulders(&self) -> bool {
        self.boulders
    }

    /// Its seed.
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// The tangent-plane coordinates (downrange, cross-range) of the point below `p`, in metres;
    /// `None` on the far hemisphere (x ≤ 0).
    pub fn coordinates(p: Vec3) -> Option<(f64, f64)> {
        if p.x > 0.0 {
            let k = LANDING_SITE_RADIUS / p.x;
            Some((p.z * k, p.y * k))
        } else {
            None
        }
    }

    /// The height of the surface above the landing-site sphere, in metres, at the given
    /// tangent-plane coordinates. Exactly zero within [`CLEAR_RADIUS`] of the site.
    pub fn height(&self, down: f64, cross: f64) -> f64 {
        if !self.craters || down * down + cross * cross < CLEAR_RADIUS * CLEAR_RADIUS {
            return 0.0;
        }
        let h = self.layer(&LARGE, down, cross) + self.layer(&SMALL, down, cross);
        let (dx, dy) = (down - WEST_CRATER.0, cross - WEST_CRATER.1);
        let dist2 = dx * dx + dy * dy;
        let reach = REACH * WEST_RADIUS;
        if dist2 < reach * reach {
            h + profile(dist2.sqrt() / WEST_RADIUS, WEST_RADIUS)
        } else {
            h
        }
    }

    /// The height and slope of the ground, boulders included, as seen at a resolution of
    /// `footprint` metres: craters and boulders smaller than the footprint are left out (they would
    /// only alias), so far ground keeps its large shapes. At zero footprint the height is
    /// [`Terrain::height`] plus [`Terrain::boulder`].
    pub fn surface(&self, down: f64, cross: f64, footprint: f64) -> Surface {
        self.surface_from(down, cross, footprint, &mut |population, jx, jy, visit| {
            self.block(population, jx, jy, visit)
        })
    }

    /// The height of `p` above the surface directly below it, in metres. On the far hemisphere the
    /// surface is the landing-site sphere.
    pub fn altitude(&self, p: Vec3) -> f64 {
        let ground = Terrain::coordinates(p).map_or(0.0, |(d, c)| self.height(d, c));
        p.norm() - (LANDING_SITE_RADIUS + ground)
    }

    /// The height of the boulder at the given tangent-plane coordinates, in metres, zero between
    /// boulders. A boulder is a dome as wide as it is high, at most one per
    /// 25-metre cell; none reaches the clear disc around the site.
    ///
    /// Boulders are felt by the footpads and the probes only: they are not part of
    /// [`Terrain::height`], so the landing radar, whose beam averages them out, does not see them.
    pub fn boulder(&self, down: f64, cross: f64) -> f64 {
        let mut h: f64 = 0.0;
        self.boulders_near(down, cross, |cx, cy, r| {
            let (dx, dy) = (down - cx, cross - cy);
            let d2 = dx * dx + dy * dy;
            if d2 < r * r {
                h = h.max((r * r - d2).sqrt());
            }
        });
        h
    }

    /// Calls `visit` with the centre and radius (its height) of every boulder that may cover the
    /// point, in a fixed order: the scattered population, then West crater's field.
    fn boulders_near(&self, down: f64, cross: f64, mut visit: impl FnMut(f64, f64, f64)) {
        if !self.craters {
            return;
        }
        for (_, field) in &FIELDS {
            if field.around_west && !near_west(down, cross) {
                continue;
            }
            let (ix, iy) = (cell_index(down, field.cell), cell_index(cross, field.cell));
            for jx in ix - 1..=ix + 1 {
                for jy in iy - 1..=iy + 1 {
                    self.boulder_cell(field, jx, jy, &mut visit);
                }
            }
        }
    }

    /// The height of the ground below `p` above the landing-site sphere, boulders included, in
    /// metres; the sphere itself on the far hemisphere.
    pub fn ground(&self, p: Vec3) -> f64 {
        Terrain::coordinates(p).map_or(0.0, |(d, c)| self.height(d, c) + self.boulder(d, c))
    }

    /// The contribution of one crater population at a point.
    fn layer(&self, layer: &Layer, down: f64, cross: f64) -> f64 {
        let mut h = 0.0;
        self.craters_near(layer, down, cross, |cx, cy, r| {
            let reach = REACH * r;
            let (dx, dy) = (down - cx, cross - cy);
            let dist2 = dx * dx + dy * dy;
            if dist2 < reach * reach {
                h += profile(dist2.sqrt() / r, r);
            }
        });
        h
    }

    /// Calls `visit` with the centre and radius of every crater of `layer` that may reach the point
    /// (those of the 3×3 cells around it), in a fixed order; craters touching the clear disc are
    /// not there.
    fn craters_near(
        &self,
        layer: &Layer,
        down: f64,
        cross: f64,
        mut visit: impl FnMut(f64, f64, f64),
    ) {
        let (ix, iy) = (cell_index(down, layer.cell), cell_index(cross, layer.cell));
        for jx in ix - 1..=ix + 1 {
            for jy in iy - 1..=iy + 1 {
                self.crater_cell(layer, jx, jy, &mut visit);
            }
        }
    }

    /// Calls `visit` with the craters of one cell of `layer`, in their drawing order.
    fn crater_cell(&self, layer: &Layer, jx: i64, jy: i64, visit: &mut impl FnMut(f64, f64, f64)) {
        let mut rng = Rng::seeded(cell_seed(self.seed, layer.stream, jx, jy));
        let n = if layer.sparse > 1 {
            if rng.next_u64().is_multiple_of(layer.sparse) {
                1 + rng.next_u64() % layer.max
            } else {
                0
            }
        } else {
            rng.next_u64() % (layer.max + 1)
        };
        for _ in 0..n {
            let cx = (jx as f64 + rng.next_f64()) * layer.cell;
            let cy = (jy as f64 + rng.next_f64()) * layer.cell;
            // Small radii favoured, without powers.
            let u = rng.next_f64();
            let r = layer.r_min + (layer.r_max - layer.r_min) * u * u;
            let reach = REACH * r;
            // A crater touching the clear disc is not there.
            let to_site = (cx * cx + cy * cy).sqrt();
            if to_site < CLEAR_RADIUS + reach {
                continue;
            }
            visit(cx, cy, r);
        }
    }

    /// Calls `visit` with the boulder of one cell of `field`, if it has one.
    fn boulder_cell(&self, field: &Field, jx: i64, jy: i64, visit: &mut impl FnMut(f64, f64, f64)) {
        if !self.boulders {
            return;
        }
        let mut rng = Rng::seeded(cell_seed(self.seed, field.stream, jx, jy));
        if !rng.next_u64().is_multiple_of(field.sparse) {
            return;
        }
        let cx = (jx as f64 + rng.next_f64()) * field.cell;
        let cy = (jy as f64 + rng.next_f64()) * field.cell;
        let u = rng.next_f64();
        let r = field.min + (field.max - field.min) * u * u;
        if (cx * cx + cy * cy).sqrt() < CLEAR_RADIUS + r {
            return;
        }
        if field.around_west {
            // West crater's field: from its rim to 200 m beyond.
            let (wx, wy) = (cx - WEST_CRATER.0, cy - WEST_CRATER.1);
            let from_west = (wx * wx + wy * wy).sqrt();
            if !(WEST_RADIUS..=WEST_RADIUS + WEST_FIELD).contains(&from_west) {
                return;
            }
        }
        visit(cx, cy, r);
    }

    /// The craters and boulders a point may see, read through `block`, which calls its visitor with
    /// the contents of the 3×3 cells of a population around cell (`ix`, `iy`), in drawing order.
    fn surface_from(
        &self,
        down: f64,
        cross: f64,
        footprint: f64,
        block: &mut impl FnMut(Population, i64, i64, &mut dyn FnMut(f64, f64, f64)),
    ) -> Surface {
        let mut s = Surface::default();
        let mut near = |population: Population, cell: f64, visit: &mut dyn FnMut(f64, f64, f64)| {
            block(
                population,
                cell_index(down, cell),
                cell_index(cross, cell),
                visit,
            );
        };
        if self.craters && down * down + cross * cross >= CLEAR_RADIUS * CLEAR_RADIUS {
            let mut add = |cx: f64, cy: f64, r: f64| {
                if r < footprint {
                    return;
                }
                let (dx, dy) = (down - cx, cross - cy);
                let dist2 = dx * dx + dy * dy;
                let reach = REACH * r;
                if dist2 < reach * reach {
                    let dist = dist2.sqrt();
                    s.height += profile(dist / r, r);
                    let k = slope(dist, r);
                    s.slope.0 += k * dx;
                    s.slope.1 += k * dy;
                }
            };
            near(Population::Large, LARGE.cell, &mut add);
            // Whole populations finer than the footprint are not even visited.
            if footprint <= SMALL.r_max {
                near(Population::Small, SMALL.cell, &mut add);
            }
            add(WEST_CRATER.0, WEST_CRATER.1, WEST_RADIUS);
        }
        if !self.craters || footprint > WEST_BOULDER_MAX {
            return s;
        }
        // The highest boulder at the point, its dome's slope.
        let mut top: f64 = 0.0;
        let mut grad = (0.0, 0.0);
        let mut dome = |cx: f64, cy: f64, r: f64| {
            if r < footprint {
                return;
            }
            let (dx, dy) = (down - cx, cross - cy);
            let d2 = dx * dx + dy * dy;
            if d2 < r * r {
                let h = (r * r - d2).sqrt();
                if h > top {
                    top = h;
                    // Steep at the foot: kept finite.
                    let k = -1.0 / h.max(0.05 * r);
                    grad = (k * dx, k * dy);
                }
            }
        };
        for (population, field) in FIELDS {
            if field.around_west && !near_west(down, cross) {
                continue;
            }
            near(population, field.cell, &mut dome);
        }
        s.height += top;
        s.slope.0 += grad.0;
        s.slope.1 += grad.1;
        s
    }

    /// The contents of the 3×3 cells of `population` around cell (`ix`, `iy`), in drawing order.
    fn block(
        &self,
        population: Population,
        ix: i64,
        iy: i64,
        visit: &mut dyn FnMut(f64, f64, f64),
    ) {
        let mut visit = |x, y, r| visit(x, y, r);
        for jx in ix - 1..=ix + 1 {
            for jy in iy - 1..=iy + 1 {
                match population {
                    Population::Large => self.crater_cell(&LARGE, jx, jy, &mut visit),
                    Population::Small => self.crater_cell(&SMALL, jx, jy, &mut visit),
                    Population::Boulders => self.boulder_cell(&FIELDS[0].1, jx, jy, &mut visit),
                    Population::West => self.boulder_cell(&FIELDS[1].1, jx, jy, &mut visit),
                }
            }
        }
    }
}

/// A reader of [`Terrain::surface`] that remembers, for each population, the craters or boulders
/// of the last 3×3 cells it read: neighbouring points almost always share them, so rendering a
/// view through one is several times faster, with bit-identical results. Its memory is reused, so
/// it allocates only while its blocks grow.
#[derive(Debug)]
pub struct Sampler<'a> {
    terrain: &'a Terrain,
    /// Per population: the block held.
    blocks: [Block; 4],
}

/// The centre cell of a block of 3×3 cells, if one is held, and the centres and radii of what lies
/// in it.
type Block = (Option<(i64, i64)>, Vec<[f64; 3]>);

impl<'a> Sampler<'a> {
    /// A sampler of `terrain`, remembering nothing yet.
    pub fn new(terrain: &'a Terrain) -> Self {
        Sampler {
            terrain,
            blocks: Default::default(),
        }
    }

    /// [`Terrain::surface`], bit for bit.
    pub fn surface(&mut self, down: f64, cross: f64, footprint: f64) -> Surface {
        let terrain = self.terrain;
        let blocks = &mut self.blocks;
        terrain.surface_from(down, cross, footprint, &mut |population, ix, iy, visit| {
            let (held, contents) = &mut blocks[population as usize];
            if *held != Some((ix, iy)) {
                contents.clear();
                terrain.block(population, ix, iy, &mut |x, y, r| contents.push([x, y, r]));
                *held = Some((ix, iy));
            }
            for &[x, y, r] in contents.iter() {
                visit(x, y, r);
            }
        })
    }
}

/// The populations of the terrain, cell by cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Population {
    Large,
    Small,
    Boulders,
    West,
}

/// A boulder population: at most one boulder per cell.
struct Field {
    cell: f64,
    sparse: u64,
    min: f64,
    max: f64,
    stream: u64,
    /// Only around West crater.
    around_west: bool,
}

/// The boulder populations, in drawing order: the scattered one, then West crater's field.
const FIELDS: [(Population, Field); 2] = [
    (
        Population::Boulders,
        Field {
            cell: BOULDER_CELL,
            sparse: BOULDER_SPARSE,
            min: BOULDER_MIN,
            max: BOULDER_MAX,
            stream: BOULDER_STREAM,
            around_west: false,
        },
    ),
    (
        Population::West,
        Field {
            cell: WEST_CELL,
            sparse: WEST_SPARSE,
            min: WEST_BOULDER_MIN,
            max: WEST_BOULDER_MAX,
            stream: WEST_STREAM,
            around_west: true,
        },
    ),
];

/// Whether a point may lie on a boulder of West crater's field (its 3×3 cells may hold one).
fn near_west(down: f64, cross: f64) -> bool {
    let (dx, dy) = (down - WEST_CRATER.0, cross - WEST_CRATER.1);
    let reach = WEST_RADIUS + WEST_FIELD + 2.0 * WEST_CELL;
    dx * dx + dy * dy < reach * reach
}

/// The cell holding coordinate `x` for a cell side `cell`.
fn cell_index(x: f64, cell: f64) -> i64 {
    // `as` saturates far away, where the terrain no longer matters.
    (x / cell).floor() as i64
}

/// The seed of one cell of one population.
fn cell_seed(seed: u64, stream: u64, ix: i64, iy: i64) -> u64 {
    seed ^ stream.wrapping_mul(0x9e37_79b9_7f4a_7c15)
        ^ (ix as u64).wrapping_mul(0xbf58_476d_1ce4_e5b9)
        ^ (iy as u64)
            .wrapping_mul(0x94d0_49bb_1331_11eb)
            .rotate_left(32)
}

/// The height of a crater of radius `r` at `d` radii from its centre: a bowl inside, a rim
/// fading out to [`REACH`] radii.
fn profile(d: f64, r: f64) -> f64 {
    let rim = RIM * r;
    if d < 1.0 {
        DEPTH * r * (d * d - 1.0) + rim
    } else {
        let t = (d - 1.0) / (REACH - 1.0);
        rim * (1.0 - t) * (1.0 - t)
    }
}

/// The radial slope of a crater of radius `r` at `dist` metres from its centre, divided by that
/// distance (so the gradient is this times the offset from the centre).
fn slope(dist: f64, r: f64) -> f64 {
    if dist < r {
        2.0 * DEPTH / r
    } else {
        let t = (dist / r - 1.0) / (REACH - 1.0);
        -2.0 * RIM * (1.0 - t) / ((REACH - 1.0) * dist)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Samples every 50 m along 400 km of ground track, from 50 km behind the site to 350 km
    /// beyond (the descent comes from uprange: negative downrange).
    fn track(t: &Terrain) -> Vec<f64> {
        (0..8_000)
            .map(|i| t.height(-350_000.0 + f64::from(i) * 50.0, 120.0))
            .collect()
    }

    #[test]
    fn the_same_seed_gives_the_same_terrain() {
        let (a, b) = (Terrain::new(1), Terrain::new(1));
        let bits = |t: &Terrain| track(t).iter().map(|h| h.to_bits()).collect::<Vec<_>>();
        assert_eq!(bits(&a), bits(&b));
        assert_ne!(bits(&a), bits(&Terrain::new(2)));
        assert_eq!(a.seed(), 1);
        let flat = Terrain::flat();
        assert!(track(&flat).iter().all(|&h| h == 0.0));
    }

    #[test]
    fn the_landing_site_is_clear() {
        let t = Terrain::new(0x0A11_0011);
        for i in 0..400 {
            let a = f64::from(i) * 0.5;
            let (d, c) = (a * 0.6, a * 0.8 - 0.01);
            assert_eq!(t.height(d, c), 0.0);
            assert_eq!(t.height(-c, d), 0.0);
        }
    }

    #[test]
    fn heights_stay_moderate_and_craters_dig_in() {
        let h = track(&Terrain::new(0x0A11_0011));
        let (lo, hi) = h
            .iter()
            .fold((f64::MAX, f64::MIN), |(lo, hi), &x| (lo.min(x), hi.max(x)));
        assert!(lo > -1_000.0 && hi < 1_000.0, "{lo} .. {hi}");
        let inside = h.iter().filter(|&&x| x < 0.0).count();
        assert!(inside > 100, "{inside} samples inside craters");
        assert!(h.iter().filter(|&&x| x > 0.0).count() > 100);
    }

    #[test]
    fn boulders_can_be_removed_and_the_craters_stay() {
        let with = Terrain::new(7);
        let without = Terrain::new(7).boulders(false);
        let (mut blocks, mut same) = (0, true);
        for i in -200..200 {
            for j in -50..50 {
                let (d, c) = (f64::from(i) * 3.1 - 400.0, f64::from(j) * 2.9);
                blocks += usize::from(with.boulder(d, c) > 0.0);
                assert_eq!(without.boulder(d, c), 0.0);
                same &= with.height(d, c) == without.height(d, c);
                let s = without.surface(d, c, 0.5);
                assert_eq!(s.height, without.height(d, c), "{d} {c}");
            }
        }
        assert!(blocks > 100, "{blocks}");
        assert!(same, "the craters do not move");
        assert_eq!(Terrain::new(7).boulders(true), with);
    }

    #[test]
    fn boulders_lie_outside_the_clear_disc() {
        let t = Terrain::new(0x0A11_0011);
        let mut rocks = 0;
        let mut highest: f64 = 0.0;
        // A 1 km square around the site, every metre and a half.
        for i in -333..=333 {
            for j in -333..=333 {
                let (d, c) = (f64::from(i) * 1.5, f64::from(j) * 1.5);
                let b = t.boulder(d, c);
                if d * d + c * c < CLEAR_RADIUS * CLEAR_RADIUS {
                    assert_eq!(b, 0.0, "{d} {c}");
                }
                if b > 0.0 {
                    rocks += 1;
                }
                highest = highest.max(b);
            }
        }
        assert!(rocks > 200, "{rocks}");
        assert!(highest > 0.5 && highest <= WEST_BOULDER_MAX, "{highest}");
        // Pure function of seed and place; none on the flat terrain; not in the height.
        assert_eq!(
            t.boulder(321.0, -456.0).to_bits(),
            Terrain::new(0x0A11_0011).boulder(321.0, -456.0).to_bits()
        );
        assert_eq!(Terrain::flat().boulder(321.0, -456.0), 0.0);
        let p = Vec3::new(LANDING_SITE_RADIUS, 300.0, 400.0);
        let (d, c) = Terrain::coordinates(p).unwrap();
        assert_eq!(t.ground(p), t.height(d, c) + t.boulder(d, c));
        assert_eq!(t.ground(Vec3::new(-1.0, 0.0, 0.0)), 0.0);
    }

    #[test]
    fn west_crater_lies_uprange_with_its_boulder_field() {
        let t = Terrain::new(0x0A11_0011);
        let flat = Terrain::flat();
        // Its floor is the profile's: 0.4 × 90 m below its rim.
        let floor = t.height(WEST_CRATER.0, WEST_CRATER.1);
        assert!(floor < -25.0, "{floor}");
        // Boulders between the rim and 200 m beyond, the tallest up to 2.5 m; none farther.
        let (mut near, mut far, mut tallest) = (0, 0, 0.0_f64);
        for i in -60..=60 {
            for j in -60..=60 {
                let (d, c) = (WEST_CRATER.0 + f64::from(i) * 5.0, f64::from(j) * 5.0);
                let from = ((d - WEST_CRATER.0).powi(2) + c * c).sqrt();
                let b = t.boulder(d, c);
                if d * d + c * c < CLEAR_RADIUS * CLEAR_RADIUS {
                    assert_eq!(b, 0.0);
                }
                tallest = tallest.max(b);
                if b > BOULDER_MAX {
                    if from > WEST_RADIUS - 3.0 && from < WEST_RADIUS + WEST_FIELD + 3.0 {
                        near += 1;
                    } else {
                        far += 1;
                    }
                }
            }
        }
        assert!(near > 20 && far == 0, "{near} {far}");
        assert!(tallest > 2.0 && tallest <= WEST_BOULDER_MAX, "{tallest}");
        assert_eq!(flat.height(WEST_CRATER.0, WEST_CRATER.1), 0.0);
    }

    #[test]
    fn the_surface_is_the_ground_prefiltered_by_the_footprint() {
        let t = Terrain::new(0x0A11_0011);
        let mut checked = 0;
        for i in 0..400 {
            let (d, c) = (
                -30_000.0 + f64::from(i) * 157.3,
                900.0 - f64::from(i) * 41.7,
            );
            let full = t.surface(d, c, 0.0);
            assert!((full.height - (t.height(d, c) + t.boulder(d, c))).abs() < 1e-9);
            // Wider than every small crater: only the large ones remain.
            let coarse = t.surface(d, c, 300.0);
            let large = t.layer(&LARGE, d, c);
            if d * d + c * c >= CLEAR_RADIUS * CLEAR_RADIUS {
                assert!((coarse.height - large).abs() < 1e-9, "{d} {c}");
                checked += 1;
            }
            // The slope is the height's: a centred difference agrees.
            let e = 0.01;
            let fd =
                (t.surface(d + e, c, 0.0).height - t.surface(d - e, c, 0.0).height) / (2.0 * e);
            let fc =
                (t.surface(d, c + e, 0.0).height - t.surface(d, c - e, 0.0).height) / (2.0 * e);
            if t.boulder(d, c) == 0.0 {
                assert!((full.slope.0 - fd).abs() < 1e-4 && (full.slope.1 - fc).abs() < 1e-4);
            }
        }
        assert!(checked > 300);
        // A sampler gives the same, bit for bit, at every footprint, West crater's field included.
        let mut sampler = Sampler::new(&t);
        for i in 0..3_000 {
            let (d, c) = (-700.0 + f64::from(i) * 0.37, 150.0 - f64::from(i) * 0.11);
            for footprint in [0.0, 1.0, 20.0, 400.0] {
                assert_eq!(sampler.surface(d, c, footprint), t.surface(d, c, footprint));
            }
        }
        // A boulder's dome: its slope points away from the top.
        let (d, c) = (WEST_CRATER.0 + 120.0, 0.0);
        let rock = (0..2_000)
            .map(|k| (d + f64::from(k) * 0.05, c))
            .find(|&(x, y)| t.boulder(x, y) > 1.0)
            .unwrap();
        let s = t.surface(rock.0, rock.1, 0.0);
        assert!(s.height > 1.0 && s.slope.0.is_finite());
        // In the clear disc, flat.
        assert_eq!(t.surface(10.0, -20.0, 0.0), Surface::default());
        assert_eq!(
            Terrain::flat().surface(5_000.0, 0.0, 0.0),
            Surface::default()
        );
    }

    #[test]
    fn the_crater_profile_is_continuous() {
        let r = 100.0;
        assert_eq!(profile(0.0, r), -DEPTH * r + RIM * r);
        let inner = profile(1.0 - 1e-12, r);
        let outer = profile(1.0, r);
        assert!((inner - outer).abs() < 1e-6);
        assert!(profile(REACH - 1e-9, r).abs() < 1e-9);
    }

    #[test]
    fn heights_are_pinned() {
        // SC-002: the same bits on every platform.
        let t = Terrain::new(0x0A11_0011);
        let points = [
            (-350_000.0, 120.0),
            (-348_150.0, 120.0),
            (-346_300.0, 120.0),
            (-324_100.0, 120.0),
            (-322_250.0, 120.0),
        ];
        let bits: Vec<u64> = points
            .iter()
            .map(|&(d, c)| t.height(d, c).to_bits())
            .collect();
        assert_eq!(bits, PINNED, "{:?}", points.map(|(d, c)| t.height(d, c)));
    }

    const PINNED: [u64; 5] = [
        0x402feee7f4c8ebe6,
        0xc03b24e26c09593c,
        0xc02ca4fa87ed8e96,
        0x4030553f405491e6,
        0xc048de3608fe1b4b,
    ];

    #[test]
    fn coordinates_and_altitude() {
        let r = LANDING_SITE_RADIUS;
        assert_eq!(
            Terrain::coordinates(Vec3::new(r, 0.0, 0.0)),
            Some((0.0, 0.0))
        );
        let (d, c) = Terrain::coordinates(Vec3::new(2.0 * r, 3.0, 10.0)).unwrap();
        assert_eq!((d, c), (5.0, 1.5));
        assert_eq!(Terrain::coordinates(Vec3::new(0.0, r, 0.0)), None);
        assert_eq!(Terrain::coordinates(Vec3::new(-r, 0.0, 0.0)), None);
        let t = Terrain::new(3);
        assert!((t.altitude(Vec3::new(r + 1_500.0, 0.0, 0.0)) - 1_500.0).abs() < 1e-9);
        assert!((t.altitude(Vec3::new(-r - 10.0, 0.0, 0.0)) - 10.0).abs() < 1e-9);
        // Above a crater, the altitude is above its floor.
        let p = Vec3::new(r + 1_000.0, 0.0, -40_000.0);
        let (d, c) = Terrain::coordinates(p).unwrap();
        assert_eq!(t.altitude(p), p.norm() - (r + t.height(d, c)));
    }
}
