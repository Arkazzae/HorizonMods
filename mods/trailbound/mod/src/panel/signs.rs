use super::*;

pub(super) fn icon(block: &str) -> &str {
    match block.strip_prefix("trailbound:trail_sign_") {
        Some("mine") => "minecraft:iron_pickaxe",
        Some("village") => "minecraft:bell",
        Some("harbour") => "minecraft:oak_boat",
        Some("pines") => "minecraft:spruce_sapling",
        Some("lake") => "minecraft:lily_pad",
        Some("observatory") => "minecraft:spyglass",
        Some("house") => "minecraft:dark_oak_door",
        Some("wreck") => "minecraft:map",
        Some("glacier") => "minecraft:ice",
        Some("well") => "minecraft:water_bucket",
        Some("cave") => "minecraft:torch",
        _ => block,
    }
}

pub(super) fn default_name(h: &dyn ClientHost, sign: &Waypoint) -> String {
    let key = format!("block.{}", sign.block.replace(':', "."));
    let title = h.translate(&key).unwrap_or_else(|| sign.block.clone());
    title
        .split_once(" • ")
        .map_or(title.as_str(), |(_, name)| name)
        .to_owned()
}

pub(super) struct Signs<'a> {
    pub book: &'a Book,
    pub slot: u8,
    pub confirm: Option<usize>,
    pub page: usize,
    pub mouse: Point,
}

impl Signs<'_> {
    pub fn draw(
        self,
        h: &dyn ClientHost,
        d: &mut dyn DrawContext,
        [x, top]: Point,
        count: usize,
        button: &mut impl FnMut(&mut dyn DrawContext, Rect, Text, Click, bool),
    ) -> Option<Vec<Text>> {
        let mut tooltip = None;
        let start = self.page * count;
        let text = |key| Text::translate(format!("gui.trailbound.{key}"), vec![]);
        for (n, sign) in self.book.signs.iter().skip(start).take(count).enumerate() {
            let index = start + n;
            let y = top + ROW * n as f32;
            let active = self.book.selected == Some(index as i32);
            let confirm = self.confirm == Some(index);
            let same = sign.dimension == self.book.dimension;
            let bg = if confirm {
                0xff523532
            } else if active {
                0xff314b48
            } else {
                0xff373737
            };
            d.fill([x + 8., y, WIDTH - 16., ROW - 1.], bg);
            if active {
                d.fill([x + 8., y, 2., ROW - 1.], 0xff75d8bb);
            }
            let badge = [x + 12., y + 5., 22., 22.];
            if !confirm {
                button(d, badge, Text::literal(""), Click::Icon(index), true);
            }
            let item = sign.icon.as_deref().unwrap_or_else(|| icon(&sign.block));
            if let Ok(id) = Identifier::parse(item)
                && let Some(key) = h.item_key(&id)
            {
                d.item(key, [x + 14., y + 7.], 18.);
            }
            let title = default_name(h, sign);
            let name = sign.label.as_deref().unwrap_or(&title);
            let [a, b, c] = sign.pos();
            let coords = format!("{a}, {b}, {c}");
            let max = if confirm { 116. } else { 103. };
            let caption = if !same {
                label(h, "sign_dimension")
            } else {
                coords.clone()
            };
            let color = if !same {
                0xffffba77
            } else if active {
                0xff8de2cd
            } else {
                0xffbbbbbb
            };
            let short_name = fit(d, name, max);
            let short_caption = fit(d, &caption, max);
            d.text(&short_name, [x + 38., y + 6.], 0xffffffff, true);
            d.text(&short_caption, [x + 38., y + 18.], color, true);
            if inside([x + 8., y, max + 30., ROW - 1.], self.mouse)
                && (!same || sign.label.is_some() || short_name != name || short_caption != caption)
            {
                let mut lines = vec![Text::literal(name)];
                if sign.label.is_some() {
                    lines.push(Text::literal(title));
                }
                lines.push(Text::literal(coords));
                if !same {
                    lines.push(Text::literal(&sign.dimension));
                }
                tooltip = Some(lines);
            }
            let change = |change| {
                Click::Decide(Decision::Sign {
                    slot: self.slot,
                    sign: sign.clone(),
                    change,
                })
            };
            if confirm {
                button(
                    d,
                    [x + 158., y + 6., 44., 20.],
                    text("sign_remove"),
                    change(SignChange::Remove),
                    true,
                );
                button(
                    d,
                    [x + 204., y + 6., 50., 20.],
                    text("sign_cancel"),
                    Click::Confirm(None),
                    true,
                );
            } else {
                let edit = [x + 146., y + 6., 20., 20.];
                button(d, edit, Text::literal(""), Click::Rename(index), true);
                if let Ok(id) = Identifier::parse("minecraft:feather")
                    && let Some(feather) = h.item_key(&id)
                {
                    d.item(feather, [x + 149., y + 9.], 14.);
                }
                if inside(edit, self.mouse) || inside(badge, self.mouse) {
                    tooltip = Some(vec![text("rename_title")]);
                }
                let key = if active {
                    "target_selected"
                } else {
                    "target_select"
                };
                button(
                    d,
                    [x + 168., y + 6., 64., 20.],
                    text(key),
                    change(SignChange::Select),
                    same && !active,
                );
                button(
                    d,
                    [x + 234., y + 6., 20., 20.],
                    Text::literal("×"),
                    Click::Confirm(Some(index)),
                    true,
                );
            }
        }
        tooltip
    }
}
