use crate::{
    metrics::{self, Sample},
    pregen::{Area, Job, Step, Throttle},
};
use mod_api::*;
use std::time::Instant;

// Horizon cannot drain the active hook's own timer. Stop on the same
// server thread once command dispatch or shutdown has returned.
thread_local! {
    static STOP: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) };
}

pub fn take_profile_stop() -> Option<u32> {
    STOP.take()
}

#[derive(Default)]
pub struct Server {
    job: Option<Job>,
    completed: Option<u32>,
    profile: Option<ProfileHandle>,
    since: Option<Instant>,
    ticks: u32,
    tps: Option<f32>,
}

pub fn commands(commands: &mut Vec<Command>) {
    commands.push(Command::new("pulse"));
    commands.push(Command::new("pulse stats"));
    commands.extend(
        [
            "pulse profile start",
            "pulse profile start <ticks:integer(1,200)>",
            "pulse profile report",
            "pulse profile stop",
            "pulse pregen start <radius:integer(16,8192)>",
            "pulse pregen start <radius:integer(16,8192)> <center:column_pos>",
            "pulse pregen status",
            "pulse pregen pause",
            "pulse pregen resume",
            "pulse pregen cancel",
        ]
        .map(|usage| Command::op(usage, 2)),
    );
}

fn msg(key: &str, data: impl Into<String>) -> Text {
    Text::translate(format!("message.pulse.{key}"), vec![Text::literal(data)])
}

fn log(host: &mut dyn ServerHost, line: &str) {
    let _ = host
        .messages()
        .console_log("pulse", ConsoleLevel::Info, line);
}

fn status(job: &Job) -> Text {
    let cps = job.speed();
    let total = job.area.total();
    let eta = if cps > 0. && !job.paused {
        format!("{:.0}s", f64::from(total - job.done) / cps)
    } else {
        "—".into()
    };
    let details = format!(
        "{}/{} ({:.1}%) · {:.1} ch/s · ETA {eta}",
        job.done,
        total,
        f64::from(job.done) * 100. / f64::from(total),
        if job.paused { 0. } else { cps }
    );
    msg(if job.paused { "paused" } else { "running" }, details)
}

fn progress(job: &Job) -> Vec<Text> {
    let mut lines = vec![status(job)];
    if job.paused {
        return lines;
    }
    let (pending, ready) = job.counts();
    lines.push(Text::translate(
        "message.pulse.queue",
        vec![
            Text::literal(pending.to_string()),
            Text::literal(ready.to_string()),
        ],
    ));
    let reason = match job.throttle {
        Throttle::None => return lines,
        Throttle::Load => "message.pulse.load",
        Throttle::Deadline => "message.pulse.deadline",
        Throttle::Refusal => "message.pulse.refusal",
    };
    lines.push(Text::translate(reason, Vec::new()));
    lines
}

fn report(profile: &ProfileReport) -> Vec<Text> {
    let mut lines = vec![msg(
        if profile.running {
            "recording"
        } else {
            "recorded"
        },
        profile.ticks.to_string(),
    )];
    let timing = |name: &str, nanos: u64| {
        format!(
            "{name} {:.3} ms/t",
            nanos as f64 / 1e6 / f64::from(profile.ticks.max(1))
        )
    };
    for (key, rows) in [
        ("system", &profile.systems),
        ("mob", &profile.entity_types),
        ("block", &profile.block_entity_types),
    ] {
        if let Some(row) = rows.first() {
            lines.push(msg(key, timing(&row.name, row.nanos)));
        }
    }
    // Horizon flushes hook samples in batches. A running or overflowing
    // recording cannot provide a reliable total per tick for these rows.
    for row in profile.mods.iter().filter(|row| row.calls > 0).take(3) {
        let name = format!("{} / {}", row.mod_id, row.hook);
        if profile.running || profile.mod_calls_dropped > 0 {
            lines.push(Text::translate(
                "message.pulse.sample",
                vec![
                    Text::literal(name),
                    Text::literal(format!(
                        "{:.2}",
                        row.nanos as f64 / 1000. / row.calls as f64
                    )),
                    Text::literal(row.calls.to_string()),
                ],
            ));
        } else {
            lines.push(msg("hook", timing(&name, row.nanos)));
        }
    }
    if let Some(row) = profile.chunks.first() {
        let [x, z] = row.chunk;
        lines.push(msg(
            "chunk",
            timing(&format!("{} [{x}, {z}]", row.dimension), row.nanos),
        ));
    }
    if profile.mod_calls_dropped > 0 {
        let key = if !profile.running && profile.ticks > 1 {
            "retry"
        } else {
            "dropped"
        };
        lines.push(msg(key, profile.mod_calls_dropped.to_string()));
    }
    lines
}

impl Server {
    pub fn open(&mut self, host: &mut dyn ServerHost) {
        *self = Self::default();
        match Job::reopen(host) {
            Ok(Some(job)) => {
                self.job = Some(job);
                log(
                    host,
                    "Saved pregeneration is paused. Use /pulse pregen resume.",
                );
            }
            Ok(None) => {}
            Err(reason) => log(host, reason),
        }
    }

    pub fn tick(
        &mut self,
        host: &mut dyn ServerHost,
        controller: TicketController,
        channel: &ToClient<Sample>,
    ) {
        let now = Instant::now();
        let elapsed = now
            .duration_since(*self.since.get_or_insert(now))
            .as_secs_f32();
        let sample_due = elapsed >= 1.;
        self.ticks += 1;
        if !sample_due && !self.job.as_ref().is_some_and(|job| !job.paused) {
            return;
        }
        let (rate, mspt) = host.tick_stats();
        let load = metrics::load(rate, mspt);
        if let Some(job) = &mut self.job {
            match job.tick(host, controller, load) {
                Step::Finished => {
                    log(
                        host,
                        &format!(
                            "Pregeneration complete. {} chunks, {:.1} ch/s.",
                            job.done,
                            job.speed()
                        ),
                    );
                    self.completed = Some(job.done);
                    self.job = None;
                }
                Step::Stalled => log(
                    host,
                    "Pregeneration stalled and paused. Check the level and use /pulse pregen resume.",
                ),
                Step::Working => {}
            }
        }
        if !sample_due {
            return;
        }
        let tps = (self.ticks.saturating_sub(1) as f32 / elapsed).min(rate);
        self.tps = Some(tps);
        self.ticks = 1;
        self.since = Some(now);
        let players = host.players().server_players();
        if players.is_empty() {
            return;
        }
        let mut sample = Sample {
            tps,
            mspt: mspt as f32,
            p95: metrics::server_p95(host),
            ..Default::default()
        };
        if let Some(job) = &self.job {
            sample.done = job.done as i32;
            sample.total = job.area.total() as i32;
            sample.cps = if job.paused { 0. } else { job.speed() as f32 };
            sample.paused = job.paused;
        }
        for player in players {
            let _ = channel.send(host, player, &sample);
        }
    }

    pub fn close(&mut self, host: &mut dyn ServerHost) {
        if let Some(job) = &mut self.job {
            job.pause(host);
            if let Err(error) = job.save(host) {
                log(
                    host,
                    &format!("Could not save pregeneration progress ({error:?})."),
                );
            }
        }
        if let Some(id) = self.profile {
            STOP.set(Some(id.id));
        }
        *self = Self::default();
    }

    pub fn run(
        &mut self,
        host: &mut dyn ServerHost,
        c: &CommandInvocation,
    ) -> Result<Vec<Text>, &'static str> {
        let path = |i| c.literals.get(i).map(String::as_str).unwrap_or("");
        let integer = |key| match c.argument(key) {
            Some(CommandArgumentValue::Integer(n)) => Ok(*n),
            _ => Err("invalid"),
        };
        if let Some(total) = self.completed
            && (path(1), path(2)) == ("pregen", "status")
        {
            return Ok(vec![msg("completed", total.to_string())]);
        }
        let reply = match (path(1), path(2)) {
            ("" | "stats", "") => {
                let (rate, ms) = host.tick_stats();
                let tps = self.tps.map_or("—".into(), |n| format!("{n:.1}"));
                let mut lines = vec![Text::literal(format!(
                    "Pulse · {tps}/{rate:.0} TPS · {ms:.2} MSPT · p95 {:.2} ms · RSS {}",
                    metrics::server_p95(host),
                    metrics::rss()
                ))];
                if let Some(job) = &self.job {
                    lines.push(status(job));
                }
                return Ok(lines);
            }
            ("profile", "start") => {
                let ticks = match c.argument("ticks") {
                    None => 200,
                    Some(CommandArgumentValue::Integer(n @ 1..=200)) => *n as u32,
                    _ => return Err("invalid"),
                };
                let scope = ProfileScope::new(ProfileLevel::Chunks, ticks, None);
                self.profile = Some(host.profiler_start(scope).map_err(|_| "busy")?);
                msg("started", ticks.to_string())
            }
            ("profile", action @ ("stop" | "report")) => {
                let id = self.profile.ok_or("no_report")?;
                let profile = host.profiler_report(id).ok_or("no_report")?;
                let mut lines = report(&profile);
                if action == "stop" && profile.running {
                    STOP.set(Some(id.id));
                    lines[0] = msg("stopping", profile.ticks.to_string());
                }
                return Ok(lines);
            }
            ("pregen", "start") => {
                if self.job.is_some() {
                    return Err("exists");
                }
                let dimension = c.dimension.id(host).ok_or("invalid")?;
                let level = host.level(&dimension).ok_or("invalid")?;
                let center = match c.argument("center") {
                    Some(CommandArgumentValue::ColumnPos(pos)) => *pos,
                    None => [c.position[0].floor() as i32, c.position[2].floor() as i32],
                    _ => return Err("invalid"),
                };
                let bounds = level.world_border(host).ok_or("invalid")?;
                let area = Area::new(center, integer("radius")?, bounds).ok_or("bounds")?;
                let job = Job::new(level, area);
                let reply = status(&job);
                self.completed = None;
                self.job = Some(job);
                reply
            }
            ("pregen", "cancel") => {
                let mut job = self.job.take().ok_or("idle")?;
                job.pause(host);
                msg("cancelled", job.done.to_string())
            }
            ("pregen", "status") => return Ok(progress(self.job.as_ref().ok_or("idle")?)),
            ("pregen", action @ ("pause" | "resume")) => {
                let job = self.job.as_mut().ok_or("idle")?;
                if action == "pause" {
                    job.pause(host);
                } else {
                    job.resume();
                }
                status(job)
            }
            _ => return Err("invalid"),
        };
        Ok(vec![reply])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn operator_status_explains_waits_without_changing_the_public_summary() {
        let level = LevelRef::new(WorldEpoch::new(1), DimensionKey::OVERWORLD);
        let area = Area::new([0, 0], 16, [-128., -128., 128., 128.]).unwrap();
        let mut job = Job::new(level, area);
        let queue = Text::translate(
            "message.pulse.queue",
            vec![Text::literal("0"), Text::literal("0")],
        );
        assert_eq!(progress(&job), vec![status(&job), queue.clone()]);
        for (reason, key) in [
            (Throttle::Load, "message.pulse.load"),
            (Throttle::Deadline, "message.pulse.deadline"),
            (Throttle::Refusal, "message.pulse.refusal"),
        ] {
            job.throttle = reason;
            assert_eq!(
                progress(&job),
                vec![status(&job), queue.clone(), Text::translate(key, vec![])]
            );
        }
        job.paused = true;
        assert_eq!(progress(&job), vec![status(&job)]);
    }

    #[test]
    fn only_observation_is_public() {
        let mut all = Vec::new();
        commands(&mut all);
        for cmd in all {
            let public = matches!(cmd.usage.as_str(), "pulse" | "pulse stats");
            assert_eq!(cmd.level, if public { 0 } else { 2 }, "{}", cmd.usage);
        }
    }

    #[test]
    fn incomplete_profiles_only_average_the_calls_horizon_recorded() {
        let mut profile = ProfileReport::new(false, 10, 0);
        profile
            .mods
            .push(ModHookCost::new("demo".into(), "draw".into(), 4, 800_000));
        assert_eq!(report(&profile)[1], msg("hook", "demo / draw 0.080 ms/t"));
        let sample = Text::translate(
            "message.pulse.sample",
            vec![
                Text::literal("demo / draw"),
                Text::literal("200.00"),
                Text::literal("4"),
            ],
        );
        profile.running = true;
        assert_eq!(report(&profile)[1], sample);
        profile.running = false;
        profile.mod_calls_dropped = 123;
        assert_eq!(&report(&profile)[1..], &[sample, msg("retry", "123")]);
        profile.ticks = 1;
        profile.mods[0].calls = 0;
        assert_eq!(&report(&profile)[1..], &[msg("dropped", "123")]);
    }

    #[test]
    fn report_lists_only_three_mod_hooks_and_handles_empty_session() {
        let mut profile = ProfileReport::new(true, 0, 0);
        assert_eq!(report(&profile).len(), 1);
        profile.mods = (0..5)
            .map(|i| ModHookCost::new("demo".into(), i.to_string(), 3, 500))
            .collect();
        assert_eq!(report(&profile).len(), 4);
    }
}
