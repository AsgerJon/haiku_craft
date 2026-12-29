//! SkyConstants: every figure of the look of the evening, of the weather and
//! of the rainbow, and the texts that the shaders share (R710;
//! docs/sky_design.md, 7 and 9).
//!
//! Each figure stands here once. The processor takes it from here by its
//! name, and `sky_shader` writes all of them under the same names before the
//! WGSL, so that the two ways of drawing cannot drift apart. What the rules
//! of the world share with the picture is in haiku_world (`cloud_layer.rs`),
//! the colours and the times of the twilight are in `twilight_keys.rs`, and
//! what the clouds of a clear day are made of stays in `cloud_map.rs`,
//! `cloud_puff.rs`, `cloud_rays.rs`, `cloud_sky.rs` and `cloud_veil.rs`.
//!
//! Heights of the sun and slopes are those of a unit direction, from -1 to
//! 1. All of the look is our own (APPROX, R710) where nothing else is said.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fmt::Write;

use haiku_world::{FALL_FROM, FALL_FULL, FALL_TOP, LEAN};

use crate::cloud_map::{
  CELL_BLOCKS, HAZE_BLOCKS, HAZE_CELLS, LUMP_CELLS, MAP_CELLS,
};
use crate::cloud_puff::{MOST_RISE, STRENGTH_FLOOR};
use crate::cloud_rays::{
  FAR_RAMP, HAZE_HALF, HAZE_LEVEL, HAZE_SLANT, INNER_BLOCKS, LEVEL_SLOPE,
  MOST_STEPS, NEAR_BLOCKS, RIM_BLOCKS, SHELTER_RAMP,
};
use crate::cloud_sky::{CLOUD_BASE, LEAST_RISE};
use crate::cloud_veil::HALF_SHARE;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// The open sky, the fog and the water (docs/sky_design.md, 7.2).

/// One over the slopes at which the three layers of the sky have halved on
/// the side of the sun, the highest first (APPROX, R710).
pub(crate) const SUN_LAYERS: [f64; 3] =
  [1.0 / 0.26, 1.0 / 0.10, 1.0 / 0.034];

/// The same opposite the sun (APPROX, R710).
pub(crate) const FAR_LAYERS: [f64; 3] = [1.0 / 0.34, 1.0 / 0.17, 1.0 / 0.05];

/// How narrow the wide glow about the sun is, as a power (APPROX, R710).
pub(crate) const HALO_POWER: f64 = 14.0;

/// How strong that glow is (APPROX, R710).
pub(crate) const HALO_SHARE: f64 = 0.75;

/// How narrow the inner glow is, as a power (APPROX, R710).
pub(crate) const GLARE_POWER: f64 = 90.0;

/// How strong the inner glow is (APPROX, R710).
pub(crate) const GLARE_SHARE: f64 = 0.6;

/// The blue of a texel of the sun, 0 to 1, at which its hot body begins
/// (APPROX, R710).
pub(crate) const SUN_CORE_START: f64 = 90.0 / 255.0;

/// The blue at which a texel is all body (APPROX, R710).
pub(crate) const SUN_CORE_END: f64 = 200.0 / 255.0;

/// The colour of the body of the low sun, FFFAE4, 0 to 1 (APPROX, R710).
pub(crate) const SUN_HOT: [f64; 3] = [1.0, 250.0 / 255.0, 228.0 / 255.0];

/// How much of the glow about the sun its rim takes (APPROX, R710).
pub(crate) const SUN_RIM: f64 = 0.55;

/// How much of the stars the glow of the sunset hides (APPROX, R710).
pub(crate) const STAR_GLOW: f64 = 0.9;

/// How fast that ends upward (APPROX, R710).
pub(crate) const STAR_SLOPE: f64 = 3.0;

/// The height of a look under which no star shows in rain (APPROX, R710).
pub(crate) const RAIN_STARS_START: f64 = 0.12;

/// The height of a look over which rain hides none (APPROX, R710).
pub(crate) const RAIN_STARS_END: f64 = 0.45;

/// How much violet air lies before far land in the evening (APPROX, R710).
pub(crate) const AIR_SHARE: f64 = 0.45;

/// The share of the render distance at which that air begins (APPROX, R710).
pub(crate) const AIR_START: f64 = 0.1;

/// How much of the sky the water shows, looked at from straight above
/// (APPROX, R710).
pub(crate) const WATER_LEAST: f64 = 0.12;

/// What a flat look adds to it (APPROX, R710).
pub(crate) const WATER_MORE: f64 = 0.68;

/// How fast that comes, as a power (APPROX, R710).
pub(crate) const WATER_POWER: f64 = 4.0;

/// How far the waves draw the sky in the water down (APPROX, R710).
pub(crate) const WATER_DRAW: f64 = 0.45;

/// How much more of a shut sky rain roughens the water to (APPROX, R710).
pub(crate) const WATER_RAIN: f64 = 0.3;

/// How dark the grey of a shut sky is in the water (APPROX, R710).
pub(crate) const WATER_GREY: f64 = 0.82;

// The light on the clouds, and the shafts (docs/sky_design.md, 7.3).

/// How many cells toward the sun the light on a cloud is asked for first
/// (APPROX, R710).
pub(crate) const AHEAD_1: i32 = 2;

/// How many cells toward the sun it is asked for next (APPROX, R710).
pub(crate) const AHEAD_2: i32 = 5;

/// How many cells toward the sun it is asked for last (APPROX, R710).
pub(crate) const AHEAD_3: i32 = 11;

/// What each block of cloud at these three places takes of the light, as
/// powers of a half (APPROX, R710).
pub(crate) const TAKES: [f64; 3] = [0.16, 0.11, 0.07];

/// The light of the low sun on a side that looks at it (APPROX, R710).
pub(crate) const SUNWARD_SIDE: f64 = 1.0;

/// The light on a side across (APPROX, R710).
pub(crate) const ACROSS_SIDE: f64 = 0.7;

/// The light on a side that looks away from it (APPROX, R710).
pub(crate) const LEE_SIDE: f64 = 0.45;

/// How much light a block of fall toward the sun adds to a slope of terraces
/// (APPROX, R710).
pub(crate) const SLOPE_GAIN: f64 = 0.075;

/// The least light of such a slope (APPROX, R710).
pub(crate) const SLOPE_LEAST: f64 = 0.12;

/// How much a top close by has of the light of its slope (APPROX, R710).
pub(crate) const SLOPE_TOP: f64 = 0.75;

/// How much a side close by has of it (APPROX, R710).
pub(crate) const SLOPE_SIDE: f64 = 0.4;

/// The distance in blocks from which on faces go over to it (APPROX, R710).
pub(crate) const SLOPE_START: f64 = 24.0;

/// The distance at which every face has all of it (APPROX, R710).
pub(crate) const SLOPE_END: f64 = 200.0;

/// Half the width of the edge of the night that comes over the clouds
/// (APPROX, R710).
pub(crate) const FRONT_HALF: f64 = 0.9;

/// The shade of a thin cloud, as a factor (APPROX, R710).
pub(crate) const THIN_SHADE: f64 = 1.06;

/// What the shade of a thick cloud has less (APPROX, R710).
pub(crate) const THICK_SHADE: f64 = 0.16;

/// How much thin cloud before the sun glows (APPROX, R710).
pub(crate) const RIM_SHARE: f64 = 0.8;

/// How near to the sun it has to be, as a power (APPROX, R710).
pub(crate) const RIM_POWER: f64 = 10.0;

/// The blocks of cloud that halve this glow (APPROX, R710).
pub(crate) const TWILIGHT_RIM: f64 = 4.0;

/// How much light the haze takes where the sun still reaches it (APPROX,
/// R710).
pub(crate) const MIST_LIGHT: f64 = 0.7;

/// How much the haze glows before the sun (APPROX, R710).
pub(crate) const MIST_GLOW: f64 = 0.5;

/// How many places between a pixel and the sun are asked for cloud (APPROX,
/// R710).
pub(crate) const SHAFT_STEPS: u32 = 12;

/// How strong the shafts of light are (APPROX, R710).
pub(crate) const SHAFT_SHARE: f64 = 0.62;

/// How near to the sun they are, as a power (APPROX, R710).
pub(crate) const SHAFT_POWER: f64 = 8.0;

/// The least share of them that is drawn (APPROX, R710).
pub(crate) const SHAFT_LEAST: f64 = 0.02;

/// The least height of the sun that they count with (APPROX, R710).
pub(crate) const SHAFT_SUN: f64 = 0.03;

/// How far toward the sun the places reach (APPROX, R710).
pub(crate) const SHAFT_REACH: f64 = 0.85;

/// How dark a way is that clouds shut, as a power of a half (APPROX, R710).
pub(crate) const SHAFT_DENSE: f64 = 5.0;

/// The blocks of cloud that shut a place (APPROX, R710).
pub(crate) const SHAFT_FULL: f64 = 8.0;

/// The slope over which the shafts are all there. At the horizon there is
/// none (APPROX, R710).
pub(crate) const SHAFT_FOOT: f64 = 0.03;

/// How many blocks under the clouds the eye is when they are all there
/// (APPROX, R710).
pub(crate) const SHAFT_UNDER: f64 = 24.0;

/// The nearness to the sun at which the shafts begin to spare its picture
/// (APPROX, R710).
pub(crate) const DISC_START: f64 = 0.965;

/// The nearness to the sun at which none lies before it (APPROX, R710).
pub(crate) const DISC_END: f64 = 0.988;

// The clouds in the weather (docs/sky_design.md, 7.4).

/// The share of the land under rain clouds at which the sky begins to shut
/// (APPROX, R710).
pub(crate) const CLOSED_START: f64 = 0.45;

/// The share at which it is shut (APPROX, R710).
pub(crate) const CLOSED_END: f64 = 1.0;

/// How many times as fast as they gather the clouds swell at first (APPROX,
/// R710).
pub(crate) const YOUNG: f64 = 4.0;

/// The depth in a shower from which on clouds swell (APPROX, R710).
pub(crate) const SWELL_START: f64 = -0.14;

/// The depth at which they have swollen (APPROX, R710).
pub(crate) const SWELL_END: f64 = 0.02;

/// How much stronger a swollen cell of the map is (APPROX, R710).
pub(crate) const SWELL: f64 = 0.75;

/// How many times its height a thick cloud grows by in rain (APPROX, R710).
pub(crate) const TALL_RAIN: f64 = 2.2;

/// How many times its height it grows by in a storm (APPROX, R710).
pub(crate) const TALL_STORM: f64 = 3.8;

/// The strength of a cell from which on a cloud grows (APPROX, R710).
pub(crate) const TALL_START: f64 = -0.45;

/// The strength at which it grows by all of that (APPROX, R710).
pub(crate) const TALL_END: f64 = 0.2;

/// The height of the highest cloud there is, in blocks (APPROX, R710).
pub(crate) const MOST_TALL: f64 = 96.0;

/// How many blocks one sees inside of a cloud that has gathered (APPROX,
/// R710).
pub(crate) const INNER_GATHERED: f64 = 32.0;

/// The light under a thin rain cloud (APPROX, R710).
pub(crate) const UNDER_THIN: f64 = 0.66;

/// The light under a thick one (APPROX, R710).
pub(crate) const UNDER_THICK: f64 = 0.36;

/// The strength at which a rain cloud counts as thin (APPROX, R710).
pub(crate) const UNDER_START: f64 = -0.6;

/// The strength at which it counts as thick (APPROX, R710).
pub(crate) const UNDER_END: f64 = 0.55;

/// What a storm leaves of the light under it (APPROX, R710).
pub(crate) const UNDER_STORM: f64 = 0.62;

/// How much of a rain cloud a cloud is that has just begun to gather
/// (APPROX, R710).
pub(crate) const UNDER_YOUNG: f64 = 0.45;

/// The colour of a dark cloud by day, as factors (APPROX, R710).
pub(crate) const COOL: [f64; 3] = [0.94, 0.99, 1.08];

/// The height in blocks at which the side of a rain cloud is white again
/// (APPROX, R710).
pub(crate) const SIDE_BLOCKS: f64 = 34.0;

/// What stays of the shade of a dark cloud in the evening (APPROX, R710).
pub(crate) const SHADE_LEAST: f64 = 0.35;

/// How much more of the sky the haze hides under clouds that have gathered
/// (APPROX, R710).
pub(crate) const RAIN_SHEET: f64 = 0.22;

/// The light of the haze in rain, as a factor (APPROX, R710).
pub(crate) const MIST_RAIN: f64 = 0.62;

/// The light of the haze in a storm, as a factor (APPROX, R710).
pub(crate) const MIST_STORM: f64 = 0.38;

/// How much of the lilac of the night the weather leaves out of the light on
/// the land. 0 is the light of L246 as it is (APPROX, R710).
pub(crate) const LESS_LILAC: f64 = 0.65;

// The falling rain (docs/sky_design.md, 7.5).

/// How many blocks of the hardest rain hide what is behind them, in a shower
/// (APPROX, R710).
pub(crate) const RAIN_SHOWER: f64 = 105.0;

/// How many blocks do so under a shut sky (APPROX, R710).
pub(crate) const RAIN_CLOSED: f64 = 270.0;

/// How many blocks do so in a storm (APPROX, R710).
pub(crate) const RAIN_STORM: f64 = 220.0;

/// The height at which rain ends: that of the sea, since water writes no
/// depth (APPROX, R710).
pub(crate) const RAIN_FLOOR: f64 = 63.0;

/// The height at which it ends past the last land (APPROX, R710).
pub(crate) const RAIN_DEEP: f64 = 0.0;

/// The rings about the eye on which the map is asked for rain (APPROX,
/// R710).
pub(crate) const RAIN_STEPS: f64 = 24.0;

/// How the rings spread with the distance, as a power (APPROX, R710).
pub(crate) const RAIN_POWER: f64 = 1.5;

/// How much of the sunlight along the look rain takes (APPROX, R710).
pub(crate) const SUN_THROUGH: f64 = 0.7;

/// The height of the sun under which it shines in under all clouds, as that
/// of a unit direction (APPROX, R710).
pub(crate) const SUN_UNDER_LOW: f64 = 0.09;

/// The height over which it does not (APPROX, R710).
pub(crate) const SUN_UNDER_HIGH: f64 = 0.26;

/// The distance in blocks from which on an eye in the dark begins to see the
/// rain outside (APPROX, R710).
pub(crate) const RAIN_SHELTER_START: f64 = 16.0;

/// The distance at which it sees all of it (APPROX, R710).
pub(crate) const RAIN_SHELTER_END: f64 = 200.0;

/// How dense the rain about the eye is, or one would see nothing inside of a
/// shower (APPROX, R710).
pub(crate) const NEAR_RAIN: f64 = 0.4;

/// The distance in blocks up to which that holds (APPROX, R710).
pub(crate) const NEAR_START: f64 = 60.0;

/// The distance from which on the rain is as dense as it is (APPROX, R710).
pub(crate) const NEAR_END: f64 = 320.0;

/// The height of the eye over the underside of the clouds, in blocks, from
/// which on it looks from above (APPROX, R710).
pub(crate) const OVER_START: f64 = -16.0;

/// The height at which it does altogether (APPROX, R710).
pub(crate) const OVER_END: f64 = 24.0;

/// The share of the render distance from which on a veil that is seen from
/// above has no foot (APPROX, R710).
pub(crate) const FOOT_START: f64 = 0.7;

/// The share at which it has none at all (APPROX, R710).
pub(crate) const FOOT_END: f64 = 1.0;

/// The height under which nothing is left of such a veil (APPROX, R710).
pub(crate) const FOOT_LOW: f64 = 50.0;

/// The height over which all of it is (APPROX, R710).
pub(crate) const FOOT_HIGH: f64 = 150.0;

/// How far a far veil goes toward the sky behind it, seen from above
/// (APPROX, R710).
pub(crate) const PALE_SHARE: f64 = 0.55;

/// The distance in blocks at which that begins (APPROX, R710).
pub(crate) const PALE_START: f64 = 200.0;

/// The distance at which it is done (APPROX, R710).
pub(crate) const PALE_END: f64 = 1_400.0;

/// How much rain falls out of the thin clouds of the map (APPROX, R710).
pub(crate) const SHAFT_THIN: f64 = 0.45;

/// How much falls out of the thick ones (APPROX, R710).
pub(crate) const SHAFT_THICK: f64 = 2.1;

/// The strength of a cell that counts as thin here (APPROX, R710).
pub(crate) const SHAFT_START: f64 = -0.45;

/// The strength that counts as thick here (APPROX, R710).
pub(crate) const SHAFT_END: f64 = 0.35;

/// The height at which rain over dry land has dried up (APPROX, R710).
pub(crate) const DRY_LOW: f64 = 118.0;

/// The height at which it begins to (APPROX, R710).
pub(crate) const DRY_HIGH: f64 = 180.0;

/// How deep the folds in a curtain of rain are (APPROX, R710).
pub(crate) const CURTAIN_SHARE: f64 = 0.6;

/// The distance in blocks at which the folds begin (APPROX, R710).
pub(crate) const CURTAIN_NEAR: f64 = 80.0;

/// The distance at which they are all there (APPROX, R710).
pub(crate) const CURTAIN_FAR: f64 = 420.0;

/// The distance at which they begin in a storm (APPROX, R710).
pub(crate) const CURTAIN_NEAR_STORM: f64 = 30.0;

/// The distance at which they are all there in a storm (APPROX, R710).
pub(crate) const CURTAIN_FAR_STORM: f64 = 240.0;

/// The slope upward from which on the folds go (APPROX, R710).
pub(crate) const CURTAIN_UP_START: f64 = 0.3;

/// The slope upward at which there is none (APPROX, R710).
pub(crate) const CURTAIN_UP_END: f64 = 0.75;

/// The slope downward at which there is none (APPROX, R710).
pub(crate) const CURTAIN_DOWN_START: f64 = -0.2;

/// The slope downward from which on they go (APPROX, R710).
pub(crate) const CURTAIN_DOWN_END: f64 = -0.04;

// The colour of the rain, and the lightning (docs/sky_design.md, 7.6).

/// The shade of a veil of rain against the horizon behind it (APPROX, R710).
pub(crate) const VEIL_SHOWER: f64 = 0.6;

/// That shade under a shut sky (APPROX, R710).
pub(crate) const VEIL_CLOSED: f64 = 0.97;

/// The colour of a veil in the sun against that horizon (APPROX, R710).
pub(crate) const VEIL_SUN: f64 = 0.98;

/// How much darker a veil is right under its cloud (APPROX, R710).
pub(crate) const VEIL_TOP: f64 = 0.82;

/// How much darker it is for a look upward under a shut sky (APPROX, R710).
pub(crate) const VEIL_STEEP: f64 = 0.86;

/// How much darker that is in a storm (APPROX, R710).
pub(crate) const VEIL_STEEP_STORM: f64 = 0.55;

/// How much darker a veil is in a storm (APPROX, R710).
pub(crate) const VEIL_STORM: f64 = 0.95;

/// How much paler than the sky behind it a veil is at night (APPROX, R710).
pub(crate) const VEIL_NIGHT: f64 = 1.45;

/// The shade of falling snow (APPROX, R710).
pub(crate) const VEIL_SNOW: f64 = 0.8;

/// How far a veil goes toward grey (APPROX, R710).
pub(crate) const VEIL_GREY: f64 = 0.45;

/// How much of the sunlight a veil shows by day: everywhere, away from the
/// sun, before it, and more of a low one (APPROX, R710).
pub(crate) const VEIL_GAIN: [f64; 4] = [0.3, 0.45, 0.35, 0.3];

/// The colour of a veil by day, as factors (APPROX, R710).
pub(crate) const COOL_VEIL: [f64; 3] = [0.97, 0.99, 1.04];

/// The height of the sun over which it is not low. This ramp runs down
/// (APPROX, R710).
pub(crate) const LOW_START: f64 = 0.3;

/// The height under which it is low (APPROX, R710).
pub(crate) const LOW_END: f64 = 0.1;

/// The height of the sun at which its low light on the clouds is gone
/// (APPROX, R710).
pub(crate) const LOW_GONE_START: f64 = -0.25;

/// The height from which on that light goes (APPROX, R710).
pub(crate) const LOW_GONE_END: f64 = -0.08;

/// The height of the sun under which none of it comes over the horizon
/// (APPROX, R710).
pub(crate) const SUN_LAST_START: f64 = -0.1;

/// The height over which all of it does (APPROX, R710).
pub(crate) const SUN_LAST_END: f64 = 0.0;

/// How much of the horizon behind it the shade of a veil has in the evening
/// (APPROX, R710).
pub(crate) const DUSK_BEHIND: f64 = 0.35;

/// How dark that shade is (APPROX, R710).
pub(crate) const DUSK_SHADE: f64 = 0.92;

/// How much of the middle of the sky the light of a veil has before the sun
/// (APPROX, R710).
pub(crate) const DUSK_MID: f64 = 0.45;

/// How much of the glow about the sun it has (APPROX, R710).
pub(crate) const DUSK_HALO: f64 = 0.7;

/// How near to the sun that is, as a power (APPROX, R710).
pub(crate) const DUSK_POWER: f64 = 10.0;

/// How much of the light a veil shows in the evening: everywhere, toward the
/// sun, away from it, and close to it (APPROX, R710).
pub(crate) const DUSK_GAIN: [f64; 4] = [0.35, 0.35, 0.5, 0.3];

/// The colour of the light of a lightning, E2E8FF, 0 to 1 (APPROX, R710).
pub(crate) const FLASH_TONE: [f64; 3] = [226.0 / 255.0, 232.0 / 255.0, 1.0];

/// How far that light reaches on clouds, in blocks (APPROX, R710).
pub(crate) const FLASH_BLOCKS: f64 = 130.0;

/// How far it reaches on rain (APPROX, R710).
pub(crate) const FLASH_RAIN_BLOCKS: f64 = 200.0;

/// How much of it a veil of rain takes (APPROX, R710).
pub(crate) const FLASH_VEIL: f64 = 0.6;

/// How much brighter it makes the light of the sky on the land (APPROX,
/// R710).
pub(crate) const FLASH_LAND: f64 = 0.3;

/// How far it reaches there (APPROX, R710).
pub(crate) const FLASH_LAND_BLOCKS: f64 = 500.0;

// The rainbow (docs/sky_design.md, 7.7).

/// The cosine of the angle at which the first bow is red outside: 42.9
/// degrees. By optics it is 42.4, and the sun smears it (APPROX, R710).
pub(crate) const FIRST_RED: f64 = 0.732_542_898_787_378_8;

/// The cosine of the angle at which it is violet inside: 39.7 degrees, by
/// optics 40.5 (APPROX, R710).
pub(crate) const FIRST_VIOLET: f64 = 0.769_399_555_046_895_1;

/// The cosine of the angle at which the second bow is red inside: 49.7
/// degrees, by optics 50.4 (APPROX, R710).
pub(crate) const SECOND_RED: f64 = 0.646_789_779_510_459_5;

/// The cosine of the angle at which it is violet outside: 54.3 degrees, by
/// optics 53.7 (APPROX, R710).
pub(crate) const SECOND_VIOLET: f64 = 0.583_541_211_356_117_6;

/// Where in a bow red, green and blue are the strongest, from violet, 0, to
/// red, 1 (APPROX, R710).
pub(crate) const BOW_PLACE: [f64; 3] = [0.74, 0.47, 0.22];

/// How far each of them reaches from there (APPROX, R710).
pub(crate) const BOW_REACH: [f64; 3] = [0.34, 0.3, 0.3];

/// How much red there is again in the violet (APPROX, R710).
pub(crate) const VIOLET_RED: f64 = 0.22;

/// How much of the strongest of the three the other two get (APPROX, R710).
pub(crate) const WHITEN: f64 = 0.16;

/// How bright the first bow is (APPROX, R710).
pub(crate) const FIRST_SHARE: f64 = 0.46;

/// How bright the second bow is (APPROX, R710).
pub(crate) const SECOND_SHARE: f64 = 0.1;

/// How much lighter the sky inside of the first bow is (APPROX, R710).
pub(crate) const INNER_SHARE: f64 = 0.13;

/// The nearness to the middle of the bow, as a cosine, from which on that
/// light goes (APPROX, R710).
pub(crate) const INNER_START: f64 = 0.8;

/// The nearness at which it is gone: the cosine of 8 degrees (APPROX, R710).
pub(crate) const INNER_END: f64 = 0.990_268_068_741_570_4;

/// How much darker the sky between the two bows is (APPROX, R710).
pub(crate) const DARK_SHARE: f64 = 0.06;

/// How much the colours of a bow hide of what is behind them (APPROX, R710).
pub(crate) const BOW_COVER: f64 = 0.55;

/// The share of sunlit rain that gives a whole bow (APPROX, R710).
pub(crate) const FULL_RAIN: f64 = 0.3;

/// How much of a bow is left before land close by (APPROX, R710).
pub(crate) const BOW_NEAR: f64 = 0.1;

/// The distance of the land in blocks up to which that holds (APPROX, R710).
pub(crate) const BOW_START: f64 = 60.0;

/// The distance from which on the bow is whole (APPROX, R710).
pub(crate) const BOW_END: f64 = 450.0;

/// The height of the sun at which there is no bow: the sine of 1 degree
/// under the horizon (APPROX, R710).
pub(crate) const BOW_SUN_START: f64 = -0.017_452_406_437_283_51;

/// The height from which on there is one: the sine of 1.5 degrees (APPROX,
/// R710).
pub(crate) const BOW_SUN_END: f64 = 0.026_176_948_307_873_153;

/// The share of the land under the last thin rain, which only holds a bow
/// (APPROX, R710).
pub(crate) const TRACE_COVER: f64 = 1.2;

// The drops, the flakes and the splashes (docs/sky_design.md, 7.8).

/// The width in blocks of the box about the eye in which drops fall (APPROX,
/// R710).
pub(crate) const BOX_WIDE: f64 = 36.0;

/// The height of that box (APPROX, R710).
pub(crate) const BOX_HIGH: f64 = 24.0;

/// How many drops there are in the hardest rain (APPROX, R710).
pub(crate) const DROPS: u32 = 9_000;

/// How many flakes there are (APPROX, R710).
pub(crate) const FLAKES: u32 = 7_000;

/// How many splashes there are (APPROX, R710).
pub(crate) const SPLASHES: u32 = 900;

/// The share of the drops that falls when there is no storm (APPROX, R710).
pub(crate) const FAIR_DROPS: f64 = 0.65;

/// How fast rain falls, in blocks a second (APPROX, R710).
pub(crate) const RAIN_SPEED: f64 = 11.0;

/// How fast snow falls, in blocks a second (APPROX, R710).
pub(crate) const SNOW_SPEED: f64 = 1.5;

/// How fast the slowest drop falls, as a factor (APPROX, R710).
pub(crate) const PACE_LEAST: f64 = 0.85;

/// How fast the fastest one does (APPROX, R710).
pub(crate) const PACE_MOST: f64 = 1.15;

/// How far a flake sways to the side, in blocks (APPROX, R710).
pub(crate) const SNOW_SWAY: f64 = 0.35;

/// The time in seconds in which a drop draws its streak (APPROX, R710).
pub(crate) const SHUTTER: f64 = 0.045;

/// The longest streak in blocks, for an eye in full flight (APPROX, R710).
pub(crate) const MOST_STREAK: f64 = 1.6;

/// The width of a drop in blocks (APPROX, R710).
pub(crate) const DROP_WIDE: f64 = 0.017;

/// The side of the smallest flake in blocks (APPROX, R710).
pub(crate) const FLAKE_LEAST: f64 = 0.045;

/// The side of the largest one (APPROX, R710).
pub(crate) const FLAKE_MOST: f64 = 0.085;

/// How much a drop hides of what is behind it (APPROX, R710).
pub(crate) const DROP_SHARE: f64 = 0.42;

/// How much a flake does (APPROX, R710).
pub(crate) const FLAKE_SHARE: f64 = 0.92;

/// The distance in blocks at which what falls is not seen yet (APPROX,
/// R710).
pub(crate) const CLOSE_START: f64 = 1.2;

/// The distance from which on it is (APPROX, R710).
pub(crate) const CLOSE_END: f64 = 3.5;

/// The distance from which on it thins out (APPROX, R710).
pub(crate) const EDGE_START: f64 = 9.0;

/// The distance at which it is gone (APPROX, R710).
pub(crate) const EDGE_END: f64 = 18.0;

/// How long a splash lasts, in seconds (APPROX, R710).
pub(crate) const SPLASH_SECONDS: f64 = 0.28;

/// How far from the eye splashes are, in blocks (APPROX, R710).
pub(crate) const SPLASH_REACH: f64 = 14.0;

// The lightning (docs/sky_design.md, 3.6 and 7.8).

/// The height at which a bolt begins (APPROX, R710).
pub(crate) const BOLT_TOP: f64 = 196.0;

/// How often its way is cut in halves (APPROX, R710).
pub(crate) const BOLT_HALVINGS: u32 = 5;

/// How far the middle of a piece moves aside, as a share of its length
/// (APPROX, R710).
pub(crate) const BOLT_ASIDE: f64 = 0.17;

/// How many of the pieces of all but the last cut have a branch (APPROX,
/// R710).
pub(crate) const BOLT_BRANCHES: f64 = 0.42;

/// The widths in blocks in which a bolt is drawn, one over the other, each
/// with its strength (APPROX, R710).
pub(crate) const BOLT_WIDTHS: [(f64, f64); 3] =
  [(0.5, 1.0), (2.2, 0.35), (9.0, 0.10)];

/// The side in blocks of the squares of the map in which clouds light up
/// (APPROX, R710).
pub(crate) const FLASH_SQUARE: f64 = 512.0;

/// The ticks of a beat, in which a square lights up once at the most
/// (APPROX, R710).
pub(crate) const FLASH_BEAT: u64 = 50;

/// The share of the beats in which a square does (APPROX, R710).
pub(crate) const FLASH_ODDS: f64 = 0.06;

/// How deep in a shower the place has to be (APPROX, R710).
pub(crate) const FLASH_DEPTH: f64 = 0.10;

/// How far the clouds have to have grown to thunderclouds (APPROX, R710).
pub(crate) const FLASH_TOWER: f32 = 0.5;

/// How bright a lightning is in each tick of it (APPROX, R710).
pub(crate) const FLASH_FADE: [f32; 8] =
  [1.0, 0.35, 0.85, 0.5, 0.3, 0.18, 0.1, 0.05];

// What follows from the ones above, and the lists for the shaders.

/// The rings of `RAIN_STEPS` as a whole number, for the count of a loop.
pub(crate) const RAIN_RINGS: u32 = RAIN_STEPS as u32;

/// The depth at which the last thin rain is at its most, which lies over all
/// of the land (R710).
pub(crate) const TRACE_FULL: f64 = FALL_FULL.0 + FALL_FULL.1;

/// The whole numbers that the shaders have, each with its type there.
const WHOLE: [(&str, &str, u32); 12] = [
  ("MAP_CELLS", "i32", MAP_CELLS as u32),
  ("LUMP_CELLS", "i32", LUMP_CELLS as u32),
  ("HAZE_CELLS", "i32", HAZE_CELLS as u32),
  ("MOST_STEPS", "u32", MOST_STEPS),
  ("RAIN_RINGS", "u32", RAIN_RINGS),
  ("AHEAD_1", "i32", AHEAD_1 as u32),
  ("AHEAD_2", "i32", AHEAD_2 as u32),
  ("AHEAD_3", "i32", AHEAD_3 as u32),
  ("SHAFT_STEPS", "u32", SHAFT_STEPS),
  ("DROPS", "u32", DROPS),
  ("FLAKES", "u32", FLAKES),
  ("SPLASHES", "u32", SPLASHES),
];

/// The single figures that the shaders have, each an f32 there.
const FIGURES: [(&str, f64); 199] = [
  ("MOST_RISE", MOST_RISE),
  ("LEAST_RISE", LEAST_RISE),
  ("STRENGTH_FLOOR", STRENGTH_FLOOR),
  ("CLOUD_BASE", CLOUD_BASE),
  ("CELL_BLOCKS", CELL_BLOCKS),
  ("HAZE_BLOCKS", HAZE_BLOCKS),
  ("FAR_START", FAR_RAMP.0),
  ("FAR_END", FAR_RAMP.1),
  ("NEAR_BLOCKS", NEAR_BLOCKS),
  ("INNER_BLOCKS", INNER_BLOCKS),
  ("RIM_BLOCKS", RIM_BLOCKS),
  ("HAZE_HALF", HAZE_HALF),
  ("HAZE_SLANT", HAZE_SLANT),
  ("LEVEL_SLOPE", LEVEL_SLOPE),
  ("HAZE_LEVEL", HAZE_LEVEL),
  ("SHELTER_START", SHELTER_RAMP.0),
  ("SHELTER_END", SHELTER_RAMP.1),
  ("HALF_SHARE", HALF_SHARE),
  ("FALL_FROM", FALL_FROM),
  ("FALL_TOP", FALL_TOP as f64),
  ("LEAN", LEAN),
  ("TRACE_FULL", TRACE_FULL),
  ("HALO_POWER", HALO_POWER),
  ("HALO_SHARE", HALO_SHARE),
  ("GLARE_POWER", GLARE_POWER),
  ("GLARE_SHARE", GLARE_SHARE),
  ("SUN_CORE_START", SUN_CORE_START),
  ("SUN_CORE_END", SUN_CORE_END),
  ("SUN_RIM", SUN_RIM),
  ("STAR_GLOW", STAR_GLOW),
  ("STAR_SLOPE", STAR_SLOPE),
  ("RAIN_STARS_START", RAIN_STARS_START),
  ("RAIN_STARS_END", RAIN_STARS_END),
  ("AIR_SHARE", AIR_SHARE),
  ("AIR_START", AIR_START),
  ("WATER_LEAST", WATER_LEAST),
  ("WATER_MORE", WATER_MORE),
  ("WATER_POWER", WATER_POWER),
  ("WATER_DRAW", WATER_DRAW),
  ("WATER_RAIN", WATER_RAIN),
  ("WATER_GREY", WATER_GREY),
  ("SUNWARD_SIDE", SUNWARD_SIDE),
  ("ACROSS_SIDE", ACROSS_SIDE),
  ("LEE_SIDE", LEE_SIDE),
  ("SLOPE_GAIN", SLOPE_GAIN),
  ("SLOPE_LEAST", SLOPE_LEAST),
  ("SLOPE_TOP", SLOPE_TOP),
  ("SLOPE_SIDE", SLOPE_SIDE),
  ("SLOPE_START", SLOPE_START),
  ("SLOPE_END", SLOPE_END),
  ("FRONT_HALF", FRONT_HALF),
  ("THIN_SHADE", THIN_SHADE),
  ("THICK_SHADE", THICK_SHADE),
  ("RIM_SHARE", RIM_SHARE),
  ("RIM_POWER", RIM_POWER),
  ("TWILIGHT_RIM", TWILIGHT_RIM),
  ("MIST_LIGHT", MIST_LIGHT),
  ("MIST_GLOW", MIST_GLOW),
  ("SHAFT_SHARE", SHAFT_SHARE),
  ("SHAFT_POWER", SHAFT_POWER),
  ("SHAFT_LEAST", SHAFT_LEAST),
  ("SHAFT_SUN", SHAFT_SUN),
  ("SHAFT_REACH", SHAFT_REACH),
  ("SHAFT_DENSE", SHAFT_DENSE),
  ("SHAFT_FULL", SHAFT_FULL),
  ("SHAFT_FOOT", SHAFT_FOOT),
  ("SHAFT_UNDER", SHAFT_UNDER),
  ("DISC_START", DISC_START),
  ("DISC_END", DISC_END),
  ("CLOSED_START", CLOSED_START),
  ("CLOSED_END", CLOSED_END),
  ("YOUNG", YOUNG),
  ("SWELL_START", SWELL_START),
  ("SWELL_END", SWELL_END),
  ("SWELL", SWELL),
  ("TALL_RAIN", TALL_RAIN),
  ("TALL_STORM", TALL_STORM),
  ("TALL_START", TALL_START),
  ("TALL_END", TALL_END),
  ("MOST_TALL", MOST_TALL),
  ("INNER_GATHERED", INNER_GATHERED),
  ("UNDER_THIN", UNDER_THIN),
  ("UNDER_THICK", UNDER_THICK),
  ("UNDER_START", UNDER_START),
  ("UNDER_END", UNDER_END),
  ("UNDER_STORM", UNDER_STORM),
  ("UNDER_YOUNG", UNDER_YOUNG),
  ("SIDE_BLOCKS", SIDE_BLOCKS),
  ("SHADE_LEAST", SHADE_LEAST),
  ("RAIN_SHEET", RAIN_SHEET),
  ("MIST_RAIN", MIST_RAIN),
  ("MIST_STORM", MIST_STORM),
  ("LESS_LILAC", LESS_LILAC),
  ("RAIN_SHOWER", RAIN_SHOWER),
  ("RAIN_CLOSED", RAIN_CLOSED),
  ("RAIN_STORM", RAIN_STORM),
  ("RAIN_FLOOR", RAIN_FLOOR),
  ("RAIN_DEEP", RAIN_DEEP),
  ("RAIN_STEPS", RAIN_STEPS),
  ("RAIN_POWER", RAIN_POWER),
  ("SUN_THROUGH", SUN_THROUGH),
  ("SUN_UNDER_LOW", SUN_UNDER_LOW),
  ("SUN_UNDER_HIGH", SUN_UNDER_HIGH),
  ("RAIN_SHELTER_START", RAIN_SHELTER_START),
  ("RAIN_SHELTER_END", RAIN_SHELTER_END),
  ("NEAR_RAIN", NEAR_RAIN),
  ("NEAR_START", NEAR_START),
  ("NEAR_END", NEAR_END),
  ("OVER_START", OVER_START),
  ("OVER_END", OVER_END),
  ("FOOT_START", FOOT_START),
  ("FOOT_END", FOOT_END),
  ("FOOT_LOW", FOOT_LOW),
  ("FOOT_HIGH", FOOT_HIGH),
  ("PALE_SHARE", PALE_SHARE),
  ("PALE_START", PALE_START),
  ("PALE_END", PALE_END),
  ("SHAFT_THIN", SHAFT_THIN),
  ("SHAFT_THICK", SHAFT_THICK),
  ("SHAFT_START", SHAFT_START),
  ("SHAFT_END", SHAFT_END),
  ("DRY_LOW", DRY_LOW),
  ("DRY_HIGH", DRY_HIGH),
  ("CURTAIN_SHARE", CURTAIN_SHARE),
  ("CURTAIN_NEAR", CURTAIN_NEAR),
  ("CURTAIN_FAR", CURTAIN_FAR),
  ("CURTAIN_NEAR_STORM", CURTAIN_NEAR_STORM),
  ("CURTAIN_FAR_STORM", CURTAIN_FAR_STORM),
  ("CURTAIN_UP_START", CURTAIN_UP_START),
  ("CURTAIN_UP_END", CURTAIN_UP_END),
  ("CURTAIN_DOWN_START", CURTAIN_DOWN_START),
  ("CURTAIN_DOWN_END", CURTAIN_DOWN_END),
  ("VEIL_SHOWER", VEIL_SHOWER),
  ("VEIL_CLOSED", VEIL_CLOSED),
  ("VEIL_SUN", VEIL_SUN),
  ("VEIL_TOP", VEIL_TOP),
  ("VEIL_STEEP", VEIL_STEEP),
  ("VEIL_STEEP_STORM", VEIL_STEEP_STORM),
  ("VEIL_STORM", VEIL_STORM),
  ("VEIL_NIGHT", VEIL_NIGHT),
  ("VEIL_SNOW", VEIL_SNOW),
  ("VEIL_GREY", VEIL_GREY),
  ("LOW_START", LOW_START),
  ("LOW_END", LOW_END),
  ("LOW_GONE_START", LOW_GONE_START),
  ("LOW_GONE_END", LOW_GONE_END),
  ("SUN_LAST_START", SUN_LAST_START),
  ("SUN_LAST_END", SUN_LAST_END),
  ("DUSK_BEHIND", DUSK_BEHIND),
  ("DUSK_SHADE", DUSK_SHADE),
  ("DUSK_MID", DUSK_MID),
  ("DUSK_HALO", DUSK_HALO),
  ("DUSK_POWER", DUSK_POWER),
  ("FLASH_BLOCKS", FLASH_BLOCKS),
  ("FLASH_RAIN_BLOCKS", FLASH_RAIN_BLOCKS),
  ("FLASH_VEIL", FLASH_VEIL),
  ("FLASH_LAND", FLASH_LAND),
  ("FLASH_LAND_BLOCKS", FLASH_LAND_BLOCKS),
  ("FIRST_RED", FIRST_RED),
  ("FIRST_VIOLET", FIRST_VIOLET),
  ("SECOND_RED", SECOND_RED),
  ("SECOND_VIOLET", SECOND_VIOLET),
  ("VIOLET_RED", VIOLET_RED),
  ("WHITEN", WHITEN),
  ("FIRST_SHARE", FIRST_SHARE),
  ("SECOND_SHARE", SECOND_SHARE),
  ("INNER_SHARE", INNER_SHARE),
  ("INNER_START", INNER_START),
  ("INNER_END", INNER_END),
  ("DARK_SHARE", DARK_SHARE),
  ("BOW_COVER", BOW_COVER),
  ("FULL_RAIN", FULL_RAIN),
  ("BOW_NEAR", BOW_NEAR),
  ("BOW_START", BOW_START),
  ("BOW_END", BOW_END),
  ("BOW_SUN_START", BOW_SUN_START),
  ("BOW_SUN_END", BOW_SUN_END),
  ("TRACE_COVER", TRACE_COVER),
  ("BOX_WIDE", BOX_WIDE),
  ("BOX_HIGH", BOX_HIGH),
  ("FAIR_DROPS", FAIR_DROPS),
  ("RAIN_SPEED", RAIN_SPEED),
  ("SNOW_SPEED", SNOW_SPEED),
  ("PACE_LEAST", PACE_LEAST),
  ("PACE_MOST", PACE_MOST),
  ("SNOW_SWAY", SNOW_SWAY),
  ("SHUTTER", SHUTTER),
  ("MOST_STREAK", MOST_STREAK),
  ("DROP_WIDE", DROP_WIDE),
  ("FLAKE_LEAST", FLAKE_LEAST),
  ("FLAKE_MOST", FLAKE_MOST),
  ("DROP_SHARE", DROP_SHARE),
  ("FLAKE_SHARE", FLAKE_SHARE),
  ("CLOSE_START", CLOSE_START),
  ("CLOSE_END", CLOSE_END),
  ("EDGE_START", EDGE_START),
  ("EDGE_END", EDGE_END),
  ("SPLASH_SECONDS", SPLASH_SECONDS),
  ("SPLASH_REACH", SPLASH_REACH),
];

/// The figures of three lanes that the shaders have, each a vec3 of f32.
const TRIPLES: [(&str, [f64; 3]); 9] = [
  ("SUN_LAYERS", SUN_LAYERS),
  ("FAR_LAYERS", FAR_LAYERS),
  ("SUN_HOT", SUN_HOT),
  ("TAKES", TAKES),
  ("COOL", COOL),
  ("COOL_VEIL", COOL_VEIL),
  ("FLASH_TONE", FLASH_TONE),
  ("BOW_PLACE", BOW_PLACE),
  ("BOW_REACH", BOW_REACH),
];

/// The figures of four lanes that the shaders have, each a vec4 of f32.
const FOURS: [(&str, [f64; 4]); 2] =
  [("VEIL_GAIN", VEIL_GAIN), ("DUSK_GAIN", DUSK_GAIN)];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A text of WGSL that more than one shader has before its own (R710;
/// docs/sky_design.md, 9).
///
/// WGSL looks up every name, also in functions that nobody calls, so a
/// shader that takes a text has to have all that the text names. Each
/// declares the uniforms and the tables itself, at a place of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SkyText {
  /// The evening sky, the fog and the water (`twilight.wgsl`). Names
  /// `twilight`.
  Twilight,
  /// How deep in a shower a cell lies (`shower.wgsl`). Names `shower`.
  Shower,
  /// What reads the map of the clouds (`cloud_base.wgsl`). Names `cloud`,
  /// `strengths` and `lumps`, and needs `Shower`.
  CloudBase,
  /// The light on the clouds (`cloud_light.wgsl`). Needs `Twilight`,
  /// `Shower` and `CloudBase`.
  CloudLight,
  /// The falling rain and the bow (`rain.wgsl`). Names `climate_at`, and
  /// needs `Twilight`, `Shower` and `CloudBase`.
  Rain,
  /// What the land and the drops ask of the clouds over a place
  /// (`overhead.wgsl`). Names `frame` and `strengths`, and needs `Shower`.
  Overhead,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SkyText {
  /// The WGSL of the text.
  pub(crate) fn source(self) -> &'static str {
    match self {
      SkyText::Twilight => include_str!("shaders/twilight.wgsl"),
      SkyText::Shower => include_str!("shaders/shower.wgsl"),
      SkyText::CloudBase => include_str!("shaders/cloud_base.wgsl"),
      SkyText::CloudLight => include_str!("shaders/cloud_light.wgsl"),
      SkyText::Rain => include_str!("shaders/rain.wgsl"),
      SkyText::Overhead => include_str!("shaders/overhead.wgsl"),
    }
  }
}

/// The source of a shader: every figure of the look, then `texts`, then the
/// shader's `own` text (R710).
///
/// All figures are written whatever the texts are, so a shader may name any
/// of them, and none may define one of its own under the same name.
pub(crate) fn sky_shader(texts: &[SkyText], own: &str) -> String {
  let mut source = figures();
  for text in texts {
    source.push_str(text.source());
    source.push('\n');
  }
  source.push_str(own);
  source
}

/// Every figure of the look as a constant of WGSL, a line each.
fn figures() -> String {
  let mut out = String::new();
  let mut line = |name: &str, kind: &str, value: &str| {
    writeln!(out, "const {name}: {kind} = {value};")
      .expect("a String takes all that is written to it");
  };
  for (name, kind, value) in WHOLE {
    let mark = if kind == "u32" { "u" } else { "" };
    line(name, kind, &format!("{value}{mark}"));
  }
  // The debug form of a float always has a point or an exponent, which makes
  // it a float in WGSL too.
  for (name, value) in FIGURES {
    line(name, "f32", &format!("{value:?}"));
  }
  for (name, [a, b, c]) in TRIPLES {
    line(name, "vec3<f32>", &format!("vec3<f32>({a:?}, {b:?}, {c:?})"));
  }
  for (name, [a, b, c, d]) in FOURS {
    let lanes = format!("vec4<f32>({a:?}, {b:?}, {c:?}, {d:?})");
    line(name, "vec4<f32>", &lanes);
  }
  out
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r710_the_shaders_have_every_figure_once_under_its_name() {
    let source = figures();
    for line in [
      "const MAP_CELLS: i32 = 1024;",
      "const LUMP_CELLS: i32 = 8;",
      "const HAZE_CELLS: i32 = 256;",
      "const AHEAD_3: i32 = 11;",
      "const SHAFT_STEPS: u32 = 12u;",
      "const RAIN_RINGS: u32 = 24u;",
      "const RAIN_STEPS: f32 = 24.0;",
      "const CLOUD_BASE: f32 = 192.0;",
      "const STRENGTH_FLOOR: f32 = -0.7;",
      "const FALL_FROM: f32 = 0.02;",
      "const FALL_TOP: f32 = 216.0;",
      "const LEAN: f32 = 0.28;",
      "const PALE_END: f32 = 1400.0;",
      "const TAKES: vec3<f32> = vec3<f32>(0.16, 0.11, 0.07);",
      "const DUSK_GAIN: vec4<f32> = vec4<f32>(0.35, 0.35, 0.5, 0.3);",
    ] {
      assert_eq!(source.matches(line).count(), 1, "{line}");
    }
    // Each constant of this file is among them, but for those that no shader
    // asks for, which are not of a type that a shader could have.
    let own = include_str!("sky_constants.rs");
    let head = "pub(crate) const ";
    let named = own.lines().filter_map(|line| line.strip_prefix(head));
    let mut found = 0;
    for rest in named {
      let (name, kind) = rest.split_once(": ").expect("it has a type");
      let kind = kind.split(" =").next().expect("the type comes first");
      if name.starts_with("BOLT_") || is_rust_alone(name) {
        continue;
      }
      let defined = format!("const {name}: ");
      let count = source.matches(&defined).count();
      assert_eq!(count, 1, "{name}, a {kind}");
      found += 1;
    }
    assert!(found > 180, "only {found} constants are looked at");
  }

  /// Whether the constant `name` is for the processor alone: what finds the
  /// lightning inside of the clouds.
  fn is_rust_alone(name: &str) -> bool {
    let names = [
      "FLASH_SQUARE",
      "FLASH_BEAT",
      "FLASH_ODDS",
      "FLASH_DEPTH",
      "FLASH_TOWER",
      "FLASH_FADE",
    ];
    names.contains(&name)
  }

  #[test]
  fn r710_the_angles_of_the_bow_are_those_of_the_table() {
    let near = |a: f64, b: f64| (a - b).abs() < 1e-12;
    let cosine = |degrees: f64| degrees.to_radians().cos();
    assert!(near(FIRST_RED, cosine(42.9)));
    assert!(near(FIRST_VIOLET, cosine(39.7)));
    assert!(near(SECOND_RED, cosine(49.7)));
    assert!(near(SECOND_VIOLET, cosine(54.3)));
    assert!(near(INNER_END, cosine(8.0)));
    assert!(near(BOW_SUN_START, (-1.0_f64).to_radians().sin()));
    assert!(near(BOW_SUN_END, 1.5_f64.to_radians().sin()));
    assert!(near(TRACE_FULL, 0.45));
  }

  #[test]
  fn r710_a_shader_has_the_figures_then_the_texts_then_its_own() {
    let own = "// The end.";
    let source = sky_shader(&[SkyText::Shower, SkyText::Twilight], own);
    let figure = source.find("const SWELL: ").expect("the figures");
    let first = source.find("struct Shower {").expect("the first text");
    let second = source.find("struct Twilight {").expect("the second");
    assert!(figure < first && first < second);
    assert!(source.ends_with(own));
    assert!(!source.contains("struct CloudFrame {"), "not asked for");
  }
}
