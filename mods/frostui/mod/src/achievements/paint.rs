//! Draws the tree with the game's own blocks, frames and tooltip, so that a resource pack changes
//! it as well. Positions are GUI pixels, and a block is 16 of them.
use super::{Focus, Open, Words, tree::*};
use mod_api::*;
use std::collections::BTreeMap;
use std::sync::LazyLock;
use std::time::Instant;

/// The strip on top.
pub const BAR: f32 = 24.;
const BLOCK: f32 = 16.;
const WHITE: u32 = 0xffffffff;
const GREEN: u32 = 0xff7fd04f;
const GREY: u32 = 0xffaaaaaa;
const PLANK_EDGE: u32 = 0xff23170c;

/// The same number from 0 to 1 for the same place, so nothing flickers.
fn hash(x: i32, y: i32, seed: i32) -> f32 {
    let mut h = x.wrapping_mul(374761393) ^ y.wrapping_mul(668265263) ^ seed.wrapping_mul(i32::MAX);
    h = (h ^ (h as u32 >> 13) as i32).wrapping_mul(1274126177);
    (h as u32 ^ (h as u32 >> 16)) as f32 / u32::MAX as f32
}
fn alpha(color: u32, share: f32) -> u32 {
    color & 0xffffff | ((share.clamp(0., 1.) * 255.) as u32) << 24
}
pub fn button(width: f32) -> [f32; 4] {
    [width - 82., 2., 78., 20.]
}

/// A block of leaves or moss around an earned achievement.
pub struct Leaf {
    at: [i32; 2],
    texture: &'static str,
    tint: u32,
    /// Nothing grows above it, so snow lies on it.
    open: bool,
}
pub fn leaves(tree: &Tree) -> Vec<Leaf> {
    // Every block once, however many achievements it surrounds.
    let mut blocks = BTreeMap::new();
    for (i, node) in tree.nodes.iter().enumerate() {
        let (Some(branch), true) = (node.branch, node.done) else {
            continue;
        };
        let (done, all) = tree.count(node.branch);
        for (x, y) in (-1..=1).flat_map(|x| (-1..=1).map(move |y| (x, y))) {
            let corner = x != 0 && y != 0;
            let at = [
                node.at[0] as i32 + 16 * x - 8,
                node.at[1] as i32 + 16 * y - 8,
            ];
            if !corner || hash(at[0], at[1], i as i32) > 0.28 {
                blocks.insert(at, (tree.branches[branch].zone, done == all));
            }
        }
    }
    // The top of the tree grows out of the trunk's end with everything earned so far.
    let mut tip: Vec<_> = [0, 1, 1, 2, 2]
        .into_iter()
        .zip(0..)
        .flat_map(|(half, y)| (-half..=half).map(move |x: i32| (x, y)))
        .collect();
    tip.sort_by_key(|&(x, y): &(i32, i32)| x.abs() + (y - 2).abs());
    let (done, all) = tree.count(None);
    for (x, y) in &tip[..(tip.len() * done).div_ceil(all.max(1))] {
        let at = [16 * x - 8, tree.top as i32 - 48 + 16 * y];
        blocks.insert(at, (Zone::Crown, false));
    }
    let look = |(&at, &(zone, full)): (&[i32; 2], &(Zone, bool))| {
        let [x, y] = at;
        let (texture, tint) = if zone == Zone::Roots {
            ("block/moss_block", 0xffb9c4b4)
        } else if full && hash(x, y, 3) < 0.5 {
            ("block/flowering_azalea_leaves", 0xffd8d8d8)
        } else if hash(x, y, 4) < 0.5 {
            ("block/spruce_leaves", 0xff6ba56b)
        } else {
            ("block/spruce_leaves", 0xff5d935f)
        };
        Leaf {
            at,
            texture,
            tint,
            open: zone != Zone::Roots && !blocks.contains_key(&[x, y - 16]),
        }
    };
    blocks.iter().map(look).collect()
}

struct Pen<'a> {
    draw: &'a mut dyn DrawContext,
    w: f32,
    h: f32,
    middle: f32,
    /// The height at the top of the screen.
    y: f32,
}
impl Pen<'_> {
    fn sees(&self, y: f32, h: f32) -> bool {
        y + h > 0. && y < self.h
    }
    fn to(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        [self.middle + x, y - self.y]
    }
    fn fill(&mut self, x: f32, y: f32, w: f32, h: f32, color: u32) {
        self.draw.fill([x, y, w, h], color)
    }
    /// Part of a texture, in shares of it, so that packs of any resolution fit.
    fn part(&mut self, name: &str, [x, y, w, h]: [f32; 4], uv: [f32; 4], tint: u32) {
        let [u0, v0, u1, v1] = uv;
        self.draw.sprite_quad(
            name,
            [[x, y], [x + w, y], [x + w, y + h], [x, y + h]],
            [[u0, v0], [u1, v0], [u1, v1], [u0, v1]],
            Some(tint),
        );
    }
    fn block(&mut self, name: &str, x: f32, y: f32, tint: u32) {
        self.part(name, [x, y, BLOCK, BLOCK], [0., 0., 1., 1.], tint)
    }
    /// A rectangle of blocks that start at `from`.
    fn blocks(&mut self, name: &str, [x, y, w, h]: [f32; 4], from: [f32; 2]) {
        let cuts = |start: f32, size: f32, from: f32| {
            let first = ((start - from) / BLOCK).floor() as i32;
            let last = ((start + size - from) / BLOCK).ceil() as i32;
            (first..last).map(move |i| {
                let block = from + i as f32 * BLOCK;
                let a = block.max(start);
                let b = (block + BLOCK).min(start + size);
                (a, b - a, (a - block) / BLOCK, (b - block) / BLOCK)
            })
        };
        for (y, h, v0, v1) in cuts(y, h, from[1]) {
            if !self.sees(y, h) {
                continue;
            }
            for (x, w, u0, u1) in cuts(x, w, from[0]) {
                self.part(name, [x, y, w, h], [u0, v0, u1, v1], WHITE)
            }
        }
    }
    /// A spruce log on its side, from one end of a bough to the other.
    fn log(&mut self, x0: f32, x1: f32, y: f32) {
        let (a, b) = (x0.min(x1), x0.max(x1));
        let (top, bottom) = (y - 4., y + 4.);
        let mut block = self.middle + ((a - self.middle) / BLOCK).floor() * BLOCK;
        while block < b {
            let (l, r) = (a.max(block), b.min(block + BLOCK));
            let v = |x: f32| 1. - (x - block) / BLOCK;
            self.draw.sprite_quad(
                "block/spruce_log",
                [[l, top], [r, top], [r, bottom], [l, bottom]],
                [[0.25, v(l)], [0.25, v(r)], [0.75, v(r)], [0.75, v(l)]],
                None,
            );
            block += BLOCK;
        }
        self.fill(a, bottom - 1., b - a, 1., 0x66000000)
    }
    fn width(&self, text: &str) -> f32 {
        self.draw.text_width(text)
    }
    fn text(&mut self, text: &str, x: f32, y: f32, color: u32) {
        self.draw.text(text, [x, y], color, true)
    }
    fn wrap(&self, text: &str, width: f32) -> Vec<String> {
        let mut lines = vec![String::new()];
        for word in text.split(' ') {
            let line = lines.last_mut().unwrap();
            let longer = format!("{line} {word}");
            if line.is_empty() {
                *line = word.into()
            } else if self.draw.text_width(&longer) <= width {
                *line = longer
            } else {
                lines.push(word.into())
            }
        }
        lines
    }
    fn bar(&mut self, [x, y, w]: [f32; 3], share: f32) {
        self.fill(x, y, w, 5., 0xff000000);
        self.fill(x + 1., y + 1., ((w - 2.) * share).round(), 3., GREEN)
    }

    fn sky(&mut self, ground: f32, time: f32) {
        for (from, to, top, bottom) in [
            (620., 279., 0xff0d1428, 0xff243556),
            (279., 0., 0xff243556, 0xff6f86a6),
        ] {
            let rect = [0., ground - from, self.w, from - to];
            self.draw.fill_gradient(rect, top, bottom)
        }
        self.fill(0., 0., self.w, ground - 620., 0xff0d1428);
        for i in 0..70 {
            let y = (ground - 230. - hash(i, 2, 0) * 420.).floor();
            if self.sees(y, 1.) {
                let light = 0.25 + 0.5 * hash(i, 3, 0);
                let x = (hash(i, 1, 0) * self.w).floor();
                self.fill(x, y, 1., 1., alpha(0xe2eaff, light))
            }
        }
        if ground - 80. < self.h {
            self.forest(ground)
        }
        self.snow(ground, time)
    }
    /// Far hills with a spruce forest in front of them.
    fn forest(&mut self, ground: f32) {
        for i in 0..(self.w / 8.).ceil() as i32 {
            let x = i as f32 * 8.;
            let waves = 3. * (x / 57.).sin() + 2. * (x / 23. + 1.).sin();
            let h = 40. + 8. * waves.round();
            self.fill(x, ground - h, 8., h, 0xff51678a);
            self.fill(x, ground - h, 8., 3., 0xff8fa3c0)
        }
        for (pass, dark, snow) in [(0, 0xff36506b, 0xff7e95b3), (1, 0xff24384a, 0xff6f87a3)] {
            for i in 0..(self.w / 17.) as i32 + 2 {
                let x = (i * 17 + (hash(i, 7, pass) * 10.) as i32 - 10 + pass * 8) as f32;
                let tall = 26 + (hash(i, 8, pass) * 5.) as i32 * 4 - pass * 8;
                // Tiers that widen towards the ground, with snow on their upper edge.
                for k in (0..tall).step_by(2) {
                    let half = (k + 1).min(3 + k / 9 * 2 + k % 9 / 2) as f32;
                    let y = ground - 3. - (tall - k) as f32;
                    self.fill(x - half, y, half * 2., 2., dark);
                    if k % 9 < 2 {
                        self.fill(x - half, y, half * 2., 1., snow)
                    }
                }
                self.fill(x - 1., ground - 3., 2., 3., 0xff1f2a35)
            }
        }
    }
    fn snow(&mut self, ground: f32, time: f32) {
        for i in 0..110 {
            let [a, b, near] = [11, 12, 13].map(|k| hash(i, k, 0));
            let speed = 9. + 12. * near;
            // Near flakes move with the tree, far ones stay behind.
            let y = b * self.h * 1.2 + time * speed - self.y * (0.6 + 0.4 * near);
            let y = y.rem_euclid(self.h + 8.) - 4.;
            if y > ground {
                continue;
            }
            let x = a * self.w + (time * 0.5 + near * 9.).sin() * 9. + time * 3.;
            let size = if near > 0.75 { 2. } else { 1. };
            let color = alpha(0xf0f6ff, 0.35 + 0.45 * near);
            self.fill(x.rem_euclid(self.w), y, size, size, color)
        }
    }
    fn ground(&mut self, ground: f32, bottom: f32) {
        let deep = ((bottom + 40.) / BLOCK).ceil().max(9.) as i32;
        let first = (-ground / BLOCK).floor().max(0.) as i32;
        let last = ((self.h - ground) / BLOCK).ceil() as i32;
        let half = (self.middle / BLOCK).ceil() as i32;
        for row in first..last {
            for column in -half..=half {
                let luck = hash(column, row, 5);
                let block = match row {
                    0 => "block/grass_block_snow",
                    1 | 2 if luck > 0.85 => "block/rooted_dirt",
                    1 | 2 => "block/dirt",
                    3 if luck < 0.5 => "block/dirt",
                    _ if row > deep || row == deep && luck < 0.5 => "block/bedrock",
                    _ if row > 8 || row > 6 && luck < 0.5 => match luck {
                        0.985.. => "block/deepslate_diamond_ore",
                        0.965.. => "block/deepslate_gold_ore",
                        _ => "block/deepslate",
                    },
                    _ => match luck {
                        0.97.. => "block/iron_ore",
                        0.94.. => "block/coal_ore",
                        0.8.. => "block/tuff",
                        _ => "block/stone",
                    },
                };
                let x = self.middle + column as f32 * BLOCK;
                self.block(block, x, ground + row as f32 * BLOCK, WHITE)
            }
        }
        // The deeper, the darker, so that the frames stand out.
        for (from, to, top, bottom) in [
            (0., 44., 0x2e080a14, 0x80080a14),
            (44., 220., 0x80080a14, 0xb8060710),
        ] {
            let rect = [0., ground + from, self.w, to - from];
            self.draw.fill_gradient(rect, top, bottom)
        }
        let rest = ground + 220.;
        self.fill(0., rest, self.w, (self.h - rest).max(0.), 0xb8060710)
    }

    fn foliage(&mut self, tree: &Tree, leaves: &[Leaf]) {
        for leaf in leaves {
            let [x, y] = self.to(leaf.at.map(|n| n as f32));
            if !self.sees(y - 1., BLOCK + 1.) {
                continue;
            }
            if leaf.texture == "block/moss_block" {
                self.block(leaf.texture, x, y, leaf.tint);
                continue;
            }
            // Something dark behind the gaps, as in a crown many leaves deep.
            self.fill(x, y, BLOCK, BLOCK, 0xf0182c22);
            self.block(leaf.texture, x, y, leaf.tint);
            if leaf.open {
                for i in 0..16 {
                    let h = 3. + (hash(leaf.at[0] + i, leaf.at[1], 6) * 2.4).floor();
                    let color = if i % 5 == 3 { 0xffdbe7f5 } else { 0xfff3f8ff };
                    self.fill(x + i as f32, y - 1., 1., h, color)
                }
            }
        }
        for node in tree.nodes.iter().filter(|n| n.done) {
            let zone = node.branch.map(|b| tree.branches[b].zone);
            let [x, y] = self.to(node.at);
            if zone == Some(Zone::Roots) && self.sees(y + 14., BLOCK) {
                let side = hash(node.at[0] as i32, node.at[1] as i32, 0) < 0.5;
                let x = x - 8. + if side { -10. } else { 10. };
                self.block("block/cave_vines_lit", x, y + 14., WHITE)
            }
        }
    }
    fn wood(&mut self, tree: &Tree) {
        for node in &tree.nodes {
            if node.branch.is_none() {
                continue;
            }
            let [x, y] = self.to(node.at);
            let Some(up) = node.up else {
                self.log(self.middle, x, y);
                continue;
            };
            let [from, top] = self.to(tree.nodes[up].at);
            if tree.forks(node) {
                self.blocks(
                    "block/spruce_log",
                    [from - 4., top, 8., y + 4. - top],
                    [from - 8., top],
                )
            }
            self.log(from, x, y)
        }
        let first = (tree.top / BLOCK).floor() as i32;
        let last = ((tree.bottom - 24.) / BLOCK).ceil() as i32;
        for row in first..last {
            let y = row as f32 * BLOCK;
            let [x, sy] = self.to([0., y]);
            if !self.sees(sy, BLOCK) {
                continue;
            }
            if y < tree.top + 48. || y > tree.bottom - 56. {
                self.block("block/spruce_log", x - 8., sy, WHITE)
            } else {
                self.block("block/spruce_log", x - 16., sy, WHITE);
                self.block("block/spruce_log", x, sy, WHITE);
                self.fill(x + 13., sy, 3., BLOCK, 0x47000000)
            }
        }
        let [x, y] = self.to([-8., last as f32 * BLOCK]);
        self.block("block/hanging_roots", x, y, WHITE);
    }
    fn sign(&mut self, branch: &Branch, (done, all): (usize, usize)) {
        let count = format!("{done}/{all}");
        let w = self.width(&branch.name) + self.width(&count) + 14.;
        let [x, y] = self.to([branch.side * 20., branch.y - 28.]);
        let x = if branch.side > 0. { x } else { x - w };
        if !self.sees(y - 1., 14.) {
            return;
        }
        self.fill(x - 1., y - 1., w + 2., 14., PLANK_EDGE);
        self.blocks("block/spruce_planks", [x, y, w, 12.], [x, y]);
        self.fill(x, y, w, 1., 0x38ffe6be);
        self.fill(x, y + 11., w, 1., 0x73000000);
        self.text(&branch.name, x + 4., y + 2., WHITE);
        let color = if done == all { 0xffffd75e } else { 0xffc9b79c };
        let at = x + w - 3. - self.width(&count);
        self.text(&count, at, y + 2., color)
    }
    /// A bud: an achievement the server does not tell about yet.
    fn bud(&mut self, x: f32, y: f32, color: u32) {
        self.fill(x - 6., y - 6., 12., 12., 0xff1b130b);
        self.fill(x - 5., y - 5., 10., 10., 0xff4b3620);
        self.fill(x - 5., y - 5., 10., 1., 0xff6d5233);
        self.draw.text("?", [x - 2., y - 3.], color, false)
    }
    fn node(&mut self, node: &Node, picked: bool) {
        let [x, y] = self.to(node.at);
        if self.sees(y - 13., 26.) {
            self.frame(node, x, y, picked)
        }
    }
    fn frame(&mut self, node: &Node, x: f32, y: f32, picked: bool) {
        if !node.known {
            let color = if picked { 0xffc9b28a } else { 0xff8a7450 };
            return self.bud(x, y, color);
        }
        let sprite = match (node.frame, node.done) {
            (Frame::Task, true) => "advancements/task_frame_obtained",
            (Frame::Task, false) => "advancements/task_frame_unobtained",
            (Frame::Goal, true) => "advancements/goal_frame_obtained",
            (Frame::Goal, false) => "advancements/goal_frame_unobtained",
            (Frame::Challenge, true) => "advancements/challenge_frame_obtained",
            (Frame::Challenge, false) => "advancements/challenge_frame_unobtained",
        };
        self.part(
            sprite,
            [x - 13., y - 13., 26., 26.],
            [0., 0., 1., 1.],
            WHITE,
        );
        if picked {
            self.fill(x - 9., y - 9., 18., 18., 0x40ffffff)
        }
        if let Some(icon) = node.icon {
            self.draw.item(icon, [x - 8., y - 8.], 16.);
        }
        if !node.done && node.have > 0 {
            let share = node.have as f32 / node.total as f32;
            self.fill(x - 9., y + 9., 18., 3., 0xff000000);
            self.fill(x - 8., y + 10., (16. * share).round().max(1.), 1., GREEN)
        }
    }

    /// Everything about the picked achievement, at the bottom or out of its way at the top.
    fn detail(&mut self, tree: &Tree, node: &Node, words: &Words) {
        let [_, unknown, first, secret, shared, earned, months] = &words.0;
        let w = (self.w - 16.).min(330.);
        let room = w - 50.;
        let (mut title, mut text) = (node.title.clone(), node.text.clone());
        let mut color = if node.frame == Frame::Challenge {
            0xffff8cff
        } else {
            WHITE
        };
        let mut right = String::new();
        if !node.known {
            color = GREY;
            title = unknown.clone();
            if node.secret {
                (title, text) = ("???".into(), secret.clone())
            } else if let Some(up) = node.up.map(|i| &tree.nodes[i]) {
                text = first.replace("%s", &up.title)
            }
        } else if node.done && node.branch.is_some() {
            right = date(&node.date, months).map_or(String::new(), |d| earned.replace("%s", &d))
        } else if node.total > 1 {
            right = format!("{}/{}", node.have, node.total)
        }
        let lines = self.wrap(&text, room);
        let counts = node.known && !node.done && node.total > 1 && node.parts.is_empty();
        let row = (room / 20.) as usize;
        let shared = (node.known && !node.shared.is_empty())
            .then(|| shared.replace("%s", &node.shared.join(", ")));
        let h = 26.
            + lines.len() as f32 * 10.
            + node.parts.len().div_ceil(row) as f32 * 20.
            + if counts { 10. } else { 0. }
            + if shared.is_some() { 12. } else { 0. };
        let x = ((self.w - w) * 0.5).round();
        let low = self.h - h - 12.;
        let y = if node.at[1] - self.y > low - 24. {
            BAR + 10.
        } else {
            low
        };
        let around = [x - 9., y - 9., w + 18., h + 18.];
        for sprite in ["background", "frame"] {
            let sprite = format!("gui/sprites/tooltip/{sprite}");
            self.draw.gui_nine_slice(&sprite, around, WHITE)
        }
        self.frame(node, x + 19., y + 19., false);
        self.text(&title, x + 40., y + 8., color);
        let at = x + w - 8. - self.width(&right);
        self.text(&right, at, y + 8., if node.done { GREEN } else { GREY });
        let mut y = y + 21.;
        for line in &lines {
            self.text(line, x + 40., y, 0xffb4b4b4);
            y += 10.
        }
        for parts in node.parts.chunks(row) {
            for (i, (item, got)) in parts.iter().enumerate() {
                let at = [x + 40. + i as f32 * 20., y + 2.];
                let tint = if *got { WHITE } else { 0x48ffffff };
                self.draw.gui_draw_item_tinted(item, at, None, tint)
            }
            y += 20.
        }
        if counts {
            self.bar(
                [x + 40., y + 2., 122.],
                node.have as f32 / node.total as f32,
            );
            y += 10.
        }
        if let Some(shared) = shared {
            self.text(&shared, x + 40., y + 2., 0xff7fd4e8)
        }
    }
    fn top(&mut self, open: &Open, picked: bool) {
        let title = &open.words.0[0];
        self.fill(0., 0., self.w, BAR - 1., 0xf20c0f18);
        self.fill(0., BAR - 1., self.w, 1., 0x29ffffff);
        self.text(title, 8., 8., WHITE);
        let button = button(self.w);
        let (done, all) = open.tree.count(None);
        let count = format!("{done}/{all}");
        // What is left between the title and the button, on a narrow window as well.
        let from = 8. + self.width(title) + 10.;
        let to = button[0] - 16. - self.width(&count);
        let w = (to - from).min(122.);
        if w > 20. {
            let x = (self.middle - 61.).clamp(from, to - w);
            self.bar([x, 10., w], done as f32 / all.max(1) as f32);
            self.text(&count, x + w + 6., 8., 0xffc8ced8)
        }
        let label = Text::literal("Minecraft");
        let _ = self.draw.widget_button(button, &label, true, picked);
        let [low, high] = open.range();
        let track = self.h - BAR - 8.;
        self.fill(self.w - 4., BAR + 4., 2., track, 0x66000000);
        if high > low {
            let size = (track * self.h / (high - low + self.h)).max(16.);
            let y = BAR + 4. + (track - size) * (open.y - low) / (high - low);
            self.fill(self.w - 4., y, 2., size, 0xa6ffffff)
        }
    }
}

/// `2026-12-29 …` as `29 Dec 2026`.
fn date(stored: &str, months: &str) -> Option<String> {
    let mut parts = stored.get(..10)?.split('-');
    let (year, month, day) = (parts.next()?, parts.next()?, parts.next()?);
    let month = months
        .split(' ')
        .nth(month.parse::<usize>().ok()?.checked_sub(1)?)?;
    Some(format!("{} {month} {year}", day.trim_start_matches('0')))
}

pub fn screen(draw: &mut dyn DrawContext, open: &Open, y: f32, picked: Option<Focus>) {
    static START: LazyLock<Instant> = LazyLock::new(Instant::now);
    let [w, h] = draw.size();
    let mut pen = Pen {
        draw,
        w,
        h,
        middle: (w * 0.5).round(),
        y,
    };
    let tree = &open.tree;
    let ground = -y;
    if ground > 0. {
        pen.sky(ground, START.elapsed().as_secs_f32())
    }
    if ground < h {
        pen.ground(ground, tree.bottom)
    }
    pen.foliage(tree, &open.leaves);
    pen.wood(tree);
    for (i, node) in tree.nodes.iter().enumerate() {
        pen.node(node, picked == Some(Focus::Node(i)))
    }
    for (i, branch) in tree.branches.iter().enumerate() {
        pen.sign(branch, tree.count(Some(i)))
    }
    pen.top(open, picked == Some(Focus::Button));
    if let Some(Focus::Node(i)) = picked {
        pen.detail(tree, &tree.nodes[i], &open.words)
    }
    if picked.is_some() && open.focus.is_none() {
        pen.draw.request_cursor(CursorShape::PointingHand)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_are_shown_in_words() {
        let months = "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec";
        let read = |stored| date(stored, months);
        let day = read("2026-12-09 21:04:11 +0100");
        assert_eq!(day.as_deref(), Some("9 Dec 2026"));
        for broken in ["", "2026-13-01 0", "2026-00-01 0", "yesterday, late"] {
            assert_eq!(read(broken), None);
        }
    }
}
