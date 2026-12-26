//! Vapour, cloud and snow in each cube.

use super::{AREA, CELLS, CUBE, DT, Field, LEVELS, WARMTH};
const AIR_FREEZING: f32 = 0.003;
const AIR_CATCHING: f32 = 0.006;
const AIR_DRYING: f32 = 0.004;
const AIR_CLOUD_HOLDS: f32 = 0.12;
const AIR_SNOW_FALLS: f32 = 1.6;

/// Kelvins a kilogram of air gains when a gram of vapour condenses in it.
pub const LATENT: f32 = 2.49;
/// Rising air cools by this much per block.
const COOLING: f32 = 0.0098;

/// Degrees Celsius at a level, where the potential temperature is `warm`.
pub fn celsius(warm: f32, level: usize) -> f32 {
    WARMTH - 273.15 + warm - COOLING * middle(level)
}

/// Height of the middle of a level above the sea.
pub fn middle(level: usize) -> f32 {
    (level as f32 + 0.5) * CUBE
}

/// The most vapour that air can hold, in grams per kilogram (Magnus' formula, with Bolton's numbers of 1980).
#[inline(always)]
pub fn most(celsius: f32, level: usize) -> f32 {
    let pressure = 1000.0 - 0.125 * middle(level);
    // e^x as (e^(x/8))^8, exact to 0.2% in the cold we have, and the same on every computer.
    let x = 17.67 * celsius / (celsius + 243.5) / 8.0;
    let e = 1.0 + x * (1.0 + x * (0.5 + x / 6.0));
    let e = e * e;
    let e = e * e;
    622.0 * 6.112 / pressure * (e * e)
}

pub fn condense(warm: &mut Field, vapour: &mut Field, cloud: &mut Field, snow: &mut Field) {
    for level in 0..LEVELS {
        for i in level * AREA..(level + 1) * AREA {
            let (mut v, mut c, mut s) = (vapour[i].max(0.0), cloud[i].max(0.0), snow[i].max(0.0));
            let celsius = celsius(warm[i], level);
            let most = most(celsius, level);
            let away = celsius + 243.5;
            // How the limit moves as condensing water warms the air.
            let slope = most * 17.67 * 243.5 / (away * away);
            let mut new = ((v - most) / (1.0 + LATENT * slope)).max(-c);
            // Snow gathers what is left over a threshold, and faster where it already falls.
            c += new;
            let gathers =
                (AIR_FREEZING * (c - AIR_CLOUD_HOLDS).max(0.0) + AIR_CATCHING * c * s) * DT;
            let gathers = gathers.min(0.5 * c);
            c -= gathers;
            s += gathers;
            // Below the clouds it dries up.
            v -= new;
            let dry = (1.0 - v / most).max(0.0);
            let lost = (AIR_DRYING * dry * s * DT).min(s);
            s -= lost;
            v += lost;
            new -= lost;
            warm[i] += LATENT * new;
            (vapour[i], cloud[i], snow[i]) = (v, c, s);
        }
    }
}

/// Snow sinks by its own weight. What passes the lowest level lies on the ground.
pub fn fall(snow: &mut Field, fallen: &mut [f32]) {
    const SHARE: f32 = AIR_SNOW_FALLS * DT / CUBE;
    for i in 0..CELLS {
        let falls = SHARE * snow[i];
        snow[i] -= falls;
        if i < AREA {
            fallen[i] = falls;
        } else {
            snow[i - AREA] += falls;
        }
    }
}
