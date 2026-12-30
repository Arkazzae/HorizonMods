//! Vanilla multi-action dialogs. Every button runs the same permission-checked
//! command as chat, including the final one-use confirmation.
use crate::*;
use commands::reply;
pub struct Panel {
    title: String,
    pub body: String,
    buttons: Vec<(String, String)>,
    input: Option<(String, String)>,
}
fn text(s: &str) -> Tag {
    Tag::String(s.into())
}
impl Panel {
    pub fn new(title: &str, body: impl Into<String>) -> Self {
        Self {
            title: format!("Essentials · {title}"),
            body: body.into(),
            buttons: vec![],
            input: None,
        }
    }
    pub fn add(&mut self, label: impl Into<String>, action: impl Into<String>) {
        self.buttons.push((label.into(), action.into()));
    }
    pub fn field(&mut self, label: &str, value: &str) {
        self.input = Some((label.into(), value.into()));
    }
    pub(super) fn dialog(&self) -> Compound {
        let actions = self
            .buttons
            .iter()
            .map(|(label, cmd)| {
                let command = format!("/essentials {cmd}");
                let action = if cmd.contains("$(value)") {
                    Tag::compound([
                        ("type", text("minecraft:dynamic/run_command")),
                        ("template", text(&command)),
                    ])
                } else {
                    Tag::compound([
                        ("type", text("minecraft:run_command")),
                        ("command", text(&command)),
                    ])
                };
                Tag::compound([
                    ("label", text(label)),
                    ("width", Tag::Int(155)),
                    ("action", action),
                ])
            })
            .collect();
        let mut dialog = Compound::from([
            ("type".into(), text("minecraft:multi_action")),
            ("title".into(), text(&self.title)),
            ("columns".into(), Tag::Int(2)),
            ("pause".into(), Tag::Byte(0)),
            ("after_action".into(), text("close")),
            (
                "body".into(),
                Tag::compound([
                    ("type", text("minecraft:plain_message")),
                    ("contents", text(&self.body)),
                    ("width", Tag::Int(310)),
                ]),
            ),
            ("actions".into(), Tag::List(actions)),
        ]);
        if let Some((label, value)) = &self.input {
            dialog.insert(
                "inputs".into(),
                Tag::List(vec![Tag::compound([
                    ("type", text("minecraft:text")),
                    ("key", text("value")),
                    ("label", text(label)),
                    ("initial", text(value)),
                    ("max_length", Tag::Int(32)),
                ])]),
            );
        }
        dialog
    }
    pub fn show(mut self, h: &mut dyn ServerHost, a: Actor) -> Result {
        if let Some(p) = a.player {
            self.add(a.lang.t("Main menu", "Menu główne"), "admin");
            if p.show_dialog(h, &self.dialog()) {
                return Ok(());
            }
        }
        // Console, and a fallback for clients without a supported dialog.
        reply(h, format!("{}\n{}", self.title, self.body));
        for (label, cmd) in self.buttons {
            reply(h, format!("{label} · /essentials {cmd}"));
        }
        Ok(())
    }
}
pub fn confirm(h: &mut dyn ServerHost, a: Actor, message: &str, token: u64) {
    if let Some(p) = a.player {
        let mut panel = Panel::new(a.lang.t("Review", "Podgląd"), message);
        panel.add(a.lang.t("Apply", "Zastosuj"), format!("apply {token}"));
        panel.add(a.lang.t("Cancel", "Anuluj"), "apply cancel");
        p.show_dialog(h, &panel.dialog());
    }
}
