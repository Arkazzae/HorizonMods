//! Tests of everything that needs no game. `tools/weatherfront test` builds this file alone, without the SDK.
#![allow(dead_code)]

#[path = "../../mods/weatherfront/mod/src/air/mod.rs"]
mod air;
#[path = "../../mods/weatherfront/mod/src/fronts.rs"]
mod fronts;
#[path = "../../mods/weatherfront/mod/src/exposure/body.rs"]
mod body;
#[path = "../../mods/weatherfront/mod/src/snow/depth.rs"]
mod depth;
#[path = "../../mods/weatherfront/mod/src/server/layers.rs"]
mod layers;
#[path = "../../mods/weatherfront/mod/src/snow/shape.rs"]
mod shape;
#[path = "../../mods/weatherfront/mod/src/warm/mod.rs"]
mod warm;
#[path = "../../mods/weatherfront/mod/src/weather.rs"]
mod weather;
