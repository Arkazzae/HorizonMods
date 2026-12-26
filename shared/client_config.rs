// Each mod packages this module with its own registered settings.
use mod_api::{ClientHost, ConfigFileError, ConfigPath, SettingKind, SettingSpec, SettingValue};
use toml_edit::{DocumentMut, Item, value};

fn encode(spec: &SettingSpec, current: SettingValue) -> Item {
    match current {
        SettingValue::Toggle(v) => value(v),
        SettingValue::Range(v) => value(v),
        SettingValue::Choice(v) => value(v as i64),
        SettingValue::Color(rgb) => value(format!("#{rgb:06x}")),
        _ => value(spec.store(current).unwrap_or_default()),
    }
}

fn decode(spec: &SettingSpec, item: &Item) -> Option<String> {
    let v = match &spec.kind {
        SettingKind::Toggle { .. } => SettingValue::Toggle(item.as_bool()?),
        SettingKind::Choice { .. } => SettingValue::Choice(item.as_integer()?.try_into().ok()?),
        SettingKind::Range { .. } => SettingValue::Range(
            item.as_float()
                .or_else(|| item.as_integer().map(|n| n as f64))?,
        ),
        SettingKind::Color { .. } => {
            let text = item.as_str()?.strip_prefix('#')?;
            if text.len() != 6 || !text.bytes().all(|c| c.is_ascii_hexdigit()) {
                return None;
            }
            SettingValue::Color(u32::from_str_radix(text, 16).ok()?)
        }
        _ => return None,
    };
    spec.store(v)
}

// Config files and raw settings need a world host, unavailable at client setup.
pub fn init(host: &dyn ClientHost, id: &str, specs: fn() -> Vec<SettingSpec>) {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(|| sync(host, id, specs(), None));
}

pub fn sync(host: &dyn ClientHost, id: &str, specs: Vec<SettingSpec>, changed: Option<&str>) {
    let path = ConfigPath::new(&format!("{id}/client.toml")).unwrap();
    let files = host.config_files();
    let mut doc = match files.read(&path) {
        Ok(bytes) => {
            let Some(doc) = std::str::from_utf8(&bytes)
                .ok()
                .and_then(|s| s.parse::<DocumentMut>().ok())
            else {
                eprintln!("{id}: invalid client.toml, leaving the file untouched");
                return;
            };
            doc
        }
        Err(ConfigFileError::NotFound) => DocumentMut::new(),
        Err(e) => {
            eprintln!("{id}: cannot read client.toml: {e}");
            return;
        }
    };
    let mut dirty = false;
    for spec in specs {
        let key = spec.key.as_str();
        let stored = host.setting(id, key);
        if let Some(item) = doc.get(key) {
            if changed.is_none() {
                if let Some(raw) = decode(&spec, item) {
                    if stored.as_ref() != Some(&raw) {
                        host.set_setting(id, key, &raw);
                    }
                } else {
                    eprintln!("{id}: invalid {key} in client.toml, keeping the menu value");
                }
                continue;
            }
            if changed != Some(key) {
                continue;
            }
        }
        let mut next = encode(&spec, spec.read(stored.as_deref()));
        if let Some(old) = doc.get(key).and_then(Item::as_value) {
            *next.as_value_mut().unwrap().decor_mut() = old.decor().clone();
        }
        doc[key] = next;
        dirty = true;
    }
    if dirty && let Err(e) = files.write(&path, doc.to_string().as_bytes()) {
        eprintln!("{id}: cannot write client.toml: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn toml_uses_the_same_limits_as_the_menu() {
        for spec in [
            SettingSpec::toggle("on", "on", true),
            SettingSpec::choice("mode", "mode", ["red", "blue"], 1),
            SettingSpec::color("color", "color", 0x0123ab),
            SettingSpec::range("scale", "scale", 0., 100., 1., 25.),
        ] {
            let v = spec.default_value();
            assert_eq!(decode(&spec, &encode(&spec, v)), spec.store(v));
            assert_eq!(decode(&spec, &value(-7i64)), None);
        }
    }
}
