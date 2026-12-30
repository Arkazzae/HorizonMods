// Visible emitters supply positions for directional lighting, wet reflections
// and halos. The room grid tracks light on nearby surfaces.
// Each 4-block cell keeps weak and strong lights apart. A soul lantern
// and a normal lantern can share the cell without moving a single source
// between them as each comes into view. Each layer has colour and level
// above the position and confidence.

// The light of a lantern, as in the table of lights in horizon-shaders.toml, and of every lamp nobody has looked at yet.
const FLAME: vec3<f32> = vec3<f32>(1.0, 0.64, 0.28);

const GRID: i32 = 32;
const GRID_CELL: f32 = 4.0;
