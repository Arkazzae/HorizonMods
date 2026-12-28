"""Compile the measured parts of the pinned SDK and Pulse together, off-screen."""
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parent
mod = root.parent / 'mod'
sdk = Path(sys.argv[1]).resolve()
rev = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=sdk, text=True).strip()
if f'horizon = "{rev}"' not in (mod / 'horizon-mod.toml').read_text():
    sys.exit('Pass the Horizon source checkout matching horizon-mod.toml.')


def extract(path, start, end):
    source = path.read_text()
    i = source.index(start)
    return source[i:source.index(end, i)]


with tempfile.TemporaryDirectory() as work:
    tmp = Path(work)
    file = Path('crates/horizon-client-render/src/mesher.rs')
    (tmp / file.parent).mkdir(parents=True)
    shutil.copyfile(sdk / file, tmp / file)
    subprocess.run(['git', 'apply', str(root / 'visibility.patch')], cwd=tmp, check=True)
    for name, folder in [('original', sdk), ('patched', tmp)]:
        code = extract(folder / file, 'fn fill_row(', '#[cfg(test)]\nmod mod_geometry_tests;')
        (tmp / (name + '.rs')).write_text(code.replace('fn visibility_rows(', 'pub fn visibility_rows('))
    game = sdk / 'crates/horizon-client/src/game'
    light = extract(game / 'network/remote_chunks.rs', 'fn uniform_nibble_layer(', '#[inline]')
    # Measure only the three retain operations. Use the same hash builder as the game.
    filters = extract(game / 'blocks/block_ticks.rs', 'fn retain_removed_chunk_machines(', '\nimpl Game')
    for ty, stand_in in [('BlockPos', 'Pos'), ('super::machines::HopperState', 'i32'),
                         ('horizon_world::level::MovingPiston', 'i32')]:
        filters = filters.replace(ty, stand_in)
    optimized = (mod / 'src/native/unload.rs').read_text().split('game.world.inhabited.remove(&pos);', 1)[1].split('}', 1)[1]
    (tmp / 'filters.rs').write_text(filters + '''
fn baseline(game: &mut Tables, removed: &[Key]) {
    let ticks = &mut game.block_ticks;
    retain_removed_chunk_machines(removed, &mut ticks.comparator_outputs, &mut game.hoppers, &mut ticks.moving_pistons);
}
fn optimized(game: &mut Tables, removed: &[Key]) {
    let ticks = &mut game.block_ticks;
''' + optimized)
    (tmp / 'light.rs').write_text(light + (mod / 'src/native/light.rs').read_text())
    shutil.copyfile(sdk / 'crates/horizon-core/src/fast_hash.rs', tmp / 'fast_hash.rs')
    render = sdk / 'crates/horizon-client-render/src'
    shutil.copyfile(render / 'section_mask.rs', tmp / 'section_mask.rs')
    # Run both versions with the SDK's real material marks and run merger.
    entity = render / 'gfx/native_entity.rs'
    native = game / 'modding/native_shaders.rs'
    (tmp / 'runs.rs').write_text(
        extract(entity, '#[derive(Clone, Copy, Debug, PartialEq, Eq)]', '/// The bits of a quad') +
        extract(entity, '#[derive(Default, Debug, PartialEq, Eq)]\npub struct EntityRuns', '    pub(super) fn is_empty(') +
        "}\nimpl Game {\n" + extract(native, '    fn lit_run(', '    /// The entity vertices') + "}\n" +
        (mod / 'src/native/shader_runs.rs').read_text().replace("Game<'_>", "Game"))
    shutil.copyfile(root / 'entities.rs', tmp / 'entities.rs')
    # Keep the SDK heap, index and slot code intact. The harness supplies
    # a grid of resident columns and mesh buffers without a graphics device.
    queue = extract(render / 'streaming.rs', 'fn section_distance_sq(', '/// The chunks `wanted`')
    worker = (mod / 'src/native/worker.rs').read_text()
    queue += worker[worker.index('pub fn reprioritize('):]
    for name, path in [('stock', game / 'world/world_update.rs'), ('pulse', mod / 'src/native/vertical.rs')]:
        body = extract(path, 'while !pending.is_empty() {', 'drop(upload_span);')
        queue += f"""
fn {name}(pending: &mut PendingUploads, limit: usize, budget: u64) -> Uploads {{
    let mut spent = Vec::new();
    let (mut count, mut bytes) = (0, 0u64);
    let auto: Option<std::time::Duration> = None;
    let started = std::time::Instant::now();
    {body.replace('renderer.upload(key, &mesh);', '')}
    spent
}}
"""
    (tmp / 'queue.rs').write_text(queue)
    shutil.copyfile(root / 'uploads.rs', tmp / 'uploads.rs')
    # Use the pinned SIMD paths and packed light variants for packet replay.
    shutil.copyfile(render / 'chunk/light_rows.rs', tmp / 'light_rows.rs')
    (tmp / 'packet_sdk.rs').write_text(
        extract(render / 'chunk.rs', '#[derive(Clone, Hash)]\npub enum Light {', '/// Most writes a packet map') +
        extract(render / 'light.rs', 'fn nibble(layer:', '/// Whether `Section::compact`') +
        extract(render / 'light.rs', 'pub fn update_light_layers', '/// Resident chunks'))
    shutil.copyfile(mod / 'src/columns.rs', tmp / 'columns.rs')
    shutil.copyfile(mod / 'src/rendering.rs', tmp / 'rendering.rs')
    shutil.copyfile(root / 'packets.rs', tmp / 'packets.rs')
    (tmp / 'packets').mkdir()
    shutil.copyfile(mod / 'src/native/packed.rs', tmp / 'packets/pulse_packed.rs')
    dirty = extract(render / 'world.rs', '#[derive(Clone, Debug, Default)]\npub struct DirtySections', '/// The most writes')
    original = extract(render / 'streaming.rs', 'pub fn light_updated(', '/// Give back meshes')
    pulse = extract(mod / 'src/native/relight.rs', '    let height = game.world.layout()', '    game.ask_updated_light_emission')
    pulse = pulse.replace('game.world', 'world').replace('&changed', 'changed').replace('p.x', 'x').replace('p.z', 'z')
    (tmp / 'dirty.rs').write_text(dirty + original + '''
fn combined(world: &mut World, x: i32, z: i32, changed: &[usize]) {
''' + pulse + '}')
    # Replay full-detail coverage on complete and partial columns.
    store = render / 'gfx/section_store.rs'
    code = "impl Renderer {\n" + extract(store, 'fn complete_column(', '    /// Changes whenever `lod_detail_columns`') + "}\n"
    for name, path in [('stock', game / 'world/world_update.rs'), ('pulse', mod / 'src/native/vertical.rs')]:
        start = '"lod_covered_set", || {'
        body = extract(path, start, "// Far terrain's finest tiles")[len(start):].rsplit('})', 2)[0]
        arg = '_lod' if name == 'stock' else 'lod'
        code += f"fn {name}(renderer: &Renderer, {arg}: &Coverage, at: View) -> FxHashSet<Key> {{{body}}}\n"
    (tmp / 'covered.rs').write_text(code)
    shutil.copyfile(root / 'coverage.rs', tmp / 'coverage.rs')
    # Exercise both real LOD edit paths against identical pending sets.
    edits = (game / 'world/far_terrain_edits.rs').read_text()
    edits = edits[edits.index('impl Game'):].replace("Game<'_>", "Game")
    edits += (mod / 'src/native/lod_edits.rs').read_text().replace("Game<'_>", "Game")
    (tmp / 'edits.rs').write_text(edits)
    (tmp / 'distance.rs').write_text(extract(render / 'streaming.rs',
                                             'pub fn in_view_distance(', '/// How long a view'))
    shutil.copyfile(mod / 'src/visibility.rs', tmp / 'visibility.rs')
    shutil.copyfile(mod / 'src/integration.rs', tmp / 'integration.rs')
    (tmp / 'metrics.rs').write_text(extract(mod / 'src/metrics.rs', 'pub fn p95_ms(', 'pub fn server_p95('))
    shutil.copyfile(root / 'compare.rs', tmp / 'main.rs')
    rustc = ['rustc', '+1.99.1', '--edition=2024', '-O']
    subprocess.run([*rustc, '--crate-name=horizon_simd', '--crate-type=rlib',
                    sdk / 'crates/horizon-simd/src/lib.rs'], cwd=tmp, check=True)
    subprocess.run([*rustc, '--extern', 'horizon_simd=libhorizon_simd.rlib', 'main.rs'],
                   cwd=tmp, check=True)
    subprocess.run([tmp / 'main'], cwd=tmp, check=True)
