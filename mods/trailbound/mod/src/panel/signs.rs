use super::*;

fn icon(block: &str) -> &str {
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
    ) {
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
            if let Ok(id) = Identifier::parse(icon(&sign.block))
                && let Some(key) = h.item_key(&id)
            {
                d.item(key, [x + 14., y + 7.], 18.);
            }
            let key = format!("block.{}", sign.block.replace(':', "."));
            let title = h.translate(&key).unwrap_or_else(|| sign.block.clone());
            let name = title
                .split_once(" • ")
                .map_or(title.as_str(), |(_, name)| name);
            let [a, b, c] = sign.pos();
            let coords = format!("{a}, {b}, {c}");
            let max = if confirm { 116. } else { 126. };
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
                && (!same || short_name != name || short_caption != caption)
            {
                let _ = d.gui_tooltip(
                    &[
                        Text::literal(title),
                        Text::literal(coords),
                        Text::literal(&sign.dimension),
                    ],
                    self.mouse,
                );
            }
            let change = |remove| {
                Click::Decide(Decision::Sign {
                    slot: self.slot,
                    sign: sign.clone(),
                    remove,
                })
            };
            if confirm {
                button(
                    d,
                    [x + 158., y + 6., 44., 20.],
                    text("sign_remove"),
                    change(true),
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
                let key = if active {
                    "target_selected"
                } else {
                    "target_select"
                };
                button(
                    d,
                    [x + 168., y + 6., 64., 20.],
                    text(key),
                    change(false),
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
    }
}
