// Adapted from Horizon a397cae, native_shaders.rs and gfx/native_entity.rs,
// LGPL-3.0-or-later. Preserve the complete run and material tables for rays,
// shadows and both the CPU and GPU posed vertex streams.
fn shader_runs(game: &Game<'_>, run: std::ops::Range<usize>, posed: u32, kind: EntityKind) {
    fn append(runs: &mut EntityRuns, range: std::ops::Range<usize>, kind: EntityKind) {
        let (start, end) = (range.start as u32, range.end as u32);
        let seen = runs.2;
        // A cut-back, a discarded model or a mark before this run can
        // invalidate earlier material IDs. Let Horizon reconcile those.
        if runs.0.last().is_some_and(|(prev, _)| prev.end > start)
            || (seen > 0 && runs.1[seen - 1].0 >= start)
            || runs.1.get(seen).is_some_and(|&(at, _)| at < start)
        {
            runs.push(range, kind);
            return;
        }
        // Both stock partition points are exactly 'seen'. Any new marks
        // are already sorted and belong to this model.
        if start < end {
            if let Some((prev, tag)) = runs.0.last_mut()
                && prev.end == start
                && *tag == kind
            {
                prev.end = end;
            } else {
                runs.0.push((start..end, kind));
            }
            if seen == runs.1.len() {
                runs.1.push((start, 0));
            } else if runs.1[seen].0 != start {
                runs.1.insert(seen, (start, 0));
            }
        }
        runs.2 = runs.1.len();
    }

    let Some(renderer) = game.renderer.as_ref().filter(|r| r.names_entity_runs()) else {
        return;
    };
    let posed = posed as usize..game.skin_frame.borrow().vertices as usize;
    let shaders = &game.native_shaders;
    if pulse::integration::SHADER_RUNS.load(std::sync::atomic::Ordering::Relaxed)
        && pulse::integration::Pack::active(renderer.native_pack_name()).is_some()
    {
        append(&mut shaders.entity_runs.borrow_mut(), run, kind);
        append(&mut shaders.posed_runs.borrow_mut(), posed, kind);
    } else {
        shaders.entity_runs.borrow_mut().push(run, kind);
        shaders.posed_runs.borrow_mut().push(posed, kind);
    }
}
