// Adapted from Horizon a397cae, game/world/world_update.rs, LGPL-3.0-or-later.
fn vertical(game: &mut Game<'_>, uploads: Uploads, unloaded: &[Arc<horizon_client::chunk::Chunk>]) {
    if game.renderer.is_some()
        && let Some(p) = &game.player
    {
        crate::game::world_update::pulse_worker::lead(
            &game.streaming,
            game.world.layout().sections(),
            p.position.y - f64::from(game.world.bottom_y()),
            p.velocity.y,
        );
        crate::game::world_update::pulse_worker::masks(&game.streaming);
    }
    // Terrain still on its way from the server (single player's integrated one
    // too): the view's outermost columns not all in, or its events not all handled.
    let radius = match &game.remote {
        // As far as the server fills it: its view distance and one.
        Some(r) => game.streaming.radius.min(r.view_distance + 1),
        None => game.streaming.radius,
    };
    let view = (game.streaming.center, radius);
    let has = |column: (i32, i32)| game.world.chunks.contains_key(&column);
    let now = Instant::now();
    let release_due = game.release_settled_now(now);
    let view_arriving = {
        let _span = horizon_client::spans::guard("view_arrival");
        game.view_arrival.arriving(view, now, has)
    };
    game.view_arriving = view_arriving;
    let arriving = view_arriving || game.remote_backlog_delays_frame();
    // Whether a smaller view has settled in this call.
    let mut settled = false;
    // MerryChristmasCraft temporarily holds the island LOD while it calls
    // this function. Its own planner reads the final distance and zoom
    // afterwards. Do not query both mods twice, or query a headless server.
    let far = if game.renderer.is_some() && game.lod.is_some() {
        game.player.as_ref().map(|p| {
            let camera = [p.position.x, p.position.y, p.position.z];
            let choice =
                horizon_client::spans::time("far_terrain_choice", || game.far_terrain_choice());
            (camera, choice, game.lod_aim(camera))
        })
    } else {
        None
    };
    if let Some(renderer) = game.renderer.as_mut() {
        let g = &game.settings.horizon;
        let budgeted = g.chunk_updates > 0 || g.upload_budget_kib > 0;
        // The meshes, once copied, are freed by a worker (`Streaming::free`).
        if !budgeted && game.pending_uploads.is_empty() && uploads.len() <= AUTO_UPLOADS_AT_ONCE {
            horizon_client::spans::time("upload", || {
                for (key, mesh) in &uploads {
                    renderer.upload(*key, mesh);
                }
            });
            game.streaming.free(uploads);
        } else {
            // Horizon's chunk-update and upload budgets: the nearest
            // sections go first, the rest wait for later frames; a newer
            // mesh of a waiting section replaces it, and sections of
            // chunks no longer loaded are dropped.
            let pending = &mut game.pending_uploads;
            let chunks = &game.world.chunks;
            let mut spent = Vec::new();
            let centre = game.streaming.center;
            // Section keys count from the world's bottom (`origin`'s min_y + y * 16).
            let bottom = f64::from(game.world.bottom_y());
            let cam_y = game
                .player
                .as_ref()
                .map_or(4, |p| ((p.position.y - bottom) / 16.0).floor() as i32);
            // Move only the queue's center of priority. Keep the same view and budgets.
            let origin = game.player.as_ref().map_or(cam_y, |p| {
                pulse::rendering::priority_y(
                    game.world.layout().sections(),
                    p.position.y - bottom,
                    p.velocity.y,
                    cam_y,
                )
            });
            let origin = (centre, origin);
            if game.world.layout().sections() > 32 {
                crate::game::world_update::pulse_worker::reprioritize(
                    pending,
                    origin,
                    chunks.membership_revision(),
                    uploads.len(),
                );
            }
            pending.push_batch_for_chunks(uploads, chunks, origin, &mut spent);
            let (limit, budget) = if budgeted {
                (
                    g.chunk_updates as usize,
                    u64::from(g.upload_budget_kib) * 1024,
                )
            } else {
                (0, 0)
            };
            let (mut count, mut bytes) = (0, 0u64);
            // Without the player's budgets, uploads stop once they took this
            // frame's share (`UploadPace::budget`: a quarter of the recent frame
            // time, more with a backlog, at most 2 ms; at least one goes): a burst
            // of finished meshes spreads over frames, nearest first.
            let auto = (!budgeted).then(|| {
                pulse::integration::near_budget(
                    game.upload_pace.budget(pending.len(), arriving),
                    pulse::integration::Pack::active(renderer.native_pack_name()),
                    renderer.lod_pending.is_some(),
                    arriving,
                    pending.len(),
                    renderer.last_encode,
                )
            });
            let started = Instant::now();
            let upload_span = horizon_client::spans::guard("upload_queue");
            while !pending.is_empty() {
                if (limit > 0 && count >= limit)
                    || auto.is_some_and(|time| !spent.is_empty() && started.elapsed() >= time)
                {
                    break;
                }
                // Only a byte limit requires inspecting a mesh before removal.
                let size = if budget == 0 {
                    0
                } else {
                    let Some((_, mesh)) = pending.peek_nearest() else {
                        break;
                    };
                    let size = horizon_client::streaming::upload_mesh_bytes(mesh);
                    if bytes > 0 && bytes + size > budget {
                        break;
                    }
                    size
                };
                let Some((key, mesh)) = pending.pop_nearest() else {
                    break;
                };
                renderer.upload(key, &mesh);
                // A deferred section uploads nothing: not a chunk update.
                count += usize::from(!mesh.deferred);
                spent.push((key, mesh));
                bytes += size;
            }
            drop(upload_span);
            game.streaming.free(spent);
        }
        renderer.remove_columns(unloaded.iter().map(|c| (c.x, c.z)));
        // Sections whose mesh the arena refused: meshed again, as an edit's section
        // is, once their retry comes due. The mesh is dropped with the uploads above,
        // so this is the only way back for them.
        renderer.queue_upload_retries(&mut game.world.dirty_sections, now);
        // Meshes in the works are the view's terrain while it is new, then edits'.
        let meshing = game.streaming.busy() || !game.pending_uploads.is_empty();
        let sampling = game.lod.as_ref().is_some_and(|lod| lod.sampling());
        let lod_removals_pending = game
            .lod
            .as_ref()
            .is_some_and(|lod| lod.has_pending_removals());
        renderer.set_terrain_loading(
            arriving || (meshing && game.view_arrival.recent(now)) || sampling,
        );
        // The smaller view a render distance drop asked for has settled:
        // give the peak's memory back once more, now the freed sections
        // and meshes have left every thread's heap (#19332).
        // Far-tile removals wait in `Lod::removed_pending` for replacement
        // meshes, then upload and fade out in `Renderer` (`lod_batch_pending`),
        // so none of those states are settled yet.
        if release_due
            && !arriving
            && !meshing
            && !sampling
            && !lod_removals_pending
            && !renderer.lod_batch_pending()
        {
            game.release_when_settled = false;
            game.release_last_unload = None;
            renderer.release_settled_memory();
            game.pending_uploads.shrink_to_fit();
            settled = true;
        }
        if let (Some(lod), Some((camera, (far_distance, far_reduced), lod_aim))) =
            (&mut game.lod, far)
        {
            let lod_distance = far_distance.min(horizon_client::lod::MAX_CHUNKS);
            lod.set_near_loading(game.streaming.terrain_loading());
            lod.set_reduced_detail(far_reduced);
            // The covered columns change only with the complete ones and
            // the render area: rebuilt then, not every frame.
            let at = (
                renderer.lod_detail_revision(),
                game.streaming.center,
                game.streaming.radius,
            );
            let covered = (game.lod_covered_at != Some(at)).then(|| {
                game.lod_covered_at = Some(at);
                horizon_client::spans::time("lod_covered_set", || {
                    // Reserve for the preceding handoff, bounded by the current
                    // view and available columns. Never reuse its membership.
                    let width = (at.2.max(0) as usize).saturating_mul(2).saturating_add(1);
                    let estimate = lod
                        .full
                        .len()
                        .min(renderer.detail_columns.len())
                        .min(width.saturating_mul(width));
                    let mut full = horizon_client::fast_hash::FxHashSet::with_capacity_and_hasher(
                        estimate,
                        Default::default(),
                    );
                    full.extend(renderer.lod_detail_columns().filter(|&(x, z)| {
                        horizon_client::streaming::in_view_distance(at.1, at.2, x, z)
                    }));
                    full
                })
            });
            // Far terrain's finest tiles stand where full-detail terrain
            // ends: on a server, where it stops sending chunks, often well
            // inside the render distance. Thousands of chunk-sized tiles
            // between the two filled in long after the coarser ones.
            let detail = game.remote.as_ref().map_or(game.streaming.radius, |r| {
                game.streaming.radius.min(r.sent_radius())
            });
            let meshes = horizon_client::spans::time("lod_update", || {
                lod.update(camera, detail, lod_distance, covered, lod_aim)
            });
            let removed = lod.removed();
            // Far tiles leaving are this shrink's unload, as a column
            // leaving is a render distance shrink's (`release_settled`,
            // #19332): a LOD-only shrink arms no column unload.
            record_release_unload(
                game.release_when_settled,
                &mut game.release_last_unload,
                !removed.is_empty(),
                now,
            );
            renderer.queue_lods(meshes, removed, lod.take_cutout());
            // A finished job can hold hundreds of tiles: spread them
            // over frames rather than stall one.
            horizon_client::spans::time("lod_upload", || {
                renderer.upload_lods(std::time::Duration::from_millis(2))
            });
        }
    }
    // A headless server has no renderer block above: its own view settled
    // after a render-distance drop (`follow_distances`), so shrink its
    // streaming maps and collect its heap, as the window does (#19332).
    if game.renderer.is_none() && game.release_settled_now(now) && !game.streaming.busy() {
        game.release_when_settled = false;
        game.release_last_unload = None;
        if release_drops_starts(game.pregen_level(), game.dim) {
            game.streaming.forget_kept_starts();
        }
        if let Some(host) = game.lan.as_mut() {
            host.hub.encoder.shrink_to_fit();
            host.states.shrink_to_fit();
        }
        settled = true;
    }
    if settled {
        game.shrink_level_tables();
        horizon_threads::release_everywhere();
        log::info!("{}", horizon_threads::release_summary());
    }
    if now.duration_since(game.trimmed_at) >= TRIM_EVERY {
        game.trimmed_at = now;
        horizon_client::spans::time("trim_room", || game.trim_room());
    }
    if game.renderer.is_none() && game.remote.is_none() && game.level_pass.first {
        prune_server_lod_decoded_periodically(&game.save, &game.levels, now);
    }
}
