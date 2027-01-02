//! What our shader pack reads from the mod, and how the pack gets to where the game looks for it. Knows nothing of the
//! game, so that `shaders/tools/check.py` can test this file alone.

use std::ffi::OsStr;
use std::path::Path;
use std::{fs, io};

/// Whether the player asked the game for ray tracing: "Ray Tracing: On" in its settings, or `HORIZON_RAY_TRACING=1`.
/// "Auto", which everybody starts with, isn't asking. With a pack that traces rays the game would then turn it on by
/// itself on every graphics card that can, and take over a gigabyte of its memory.
pub fn wants_rays(instance: &Path, variable: Option<&OsStr>) -> bool {
    match variable {
        Some(value) => value == "1",
        None => fs::read_to_string(instance.join("horizon-graphics.txt"))
            .is_ok_and(|settings| settings.lines().any(|line| line.trim() == "rayTracing:on")),
    }
}

/// How many chunks around the camera Horizon should keep for rays, or `None` to leave it alone: without ray tracing,
/// or when the player has `chosen` a number. Horizon takes 8 by itself. It then goes through all of their sections
/// again for every piece of terrain it draws, and with distant land that holds a flight at 15-35 FPS. Four chunks are a
/// third of the sections and never end nearer than 64 blocks. Lamps (`RAYS_END` and `LAMP_RANGE` in the shaders) need
/// 60, only reflections of things outside the picture get shorter.
pub fn ray_chunks(rays: bool, chosen: Option<&OsStr>) -> Option<&'static str> {
    (rays && chosen.is_none()).then_some("4")
}

/// Whether the player turned experimental lava on. It cuts round streams out of solid terrain, and only a pack that the
/// game draws without looking for hidden terrain first may do that (`lava_files` in `shaders/tools/variants.py`).
pub fn wants_lava(instance: &Path) -> bool {
    fs::read_to_string(instance.join("shaderpacks/.horizon-options/skyreach.txt")).is_ok_and(
        |options| {
            options
                .lines()
                .any(|line| line.trim() == "experimental_lava=1")
        },
    )
}

/// Unpacks the pack from the mod's resources to `shaderpacks/native-<mod id>`, the folder that the game ties to the
/// mod's On/Off switch. `read` gets a path below `assets/skyreach/`: the pack is in `shaderpack/`, the files that are
/// different with ray tracing (`rays`) in `shaderpack_rays/`, and those for experimental lava (`lava`) in
/// `shaderpack_lava/` or `shaderpack_rays_lava/`. Says whether anything changed.
pub fn install_pack(
    instance: &Path,
    rays: bool,
    lava: bool,
    read: impl Fn(&str) -> Option<Vec<u8>>,
) -> io::Result<bool> {
    let missing =
        |name: &str| io::Error::new(io::ErrorKind::NotFound, format!("shader pack: no {name}"));
    let list_of = |name: &str| {
        let list = read(name).ok_or_else(|| missing(name))?;
        String::from_utf8(list).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    };
    let list = list_of("shaderpack/files.txt")?;
    // The first folder that has a file wins.
    let mut others = Vec::new();
    for (wanted, from) in [
        (lava && rays, "shaderpack_rays_lava"),
        (lava && !rays, "shaderpack_lava"),
        (rays, "shaderpack_rays"),
    ] {
        if wanted {
            others.push((from, list_of(&format!("{from}/files.txt"))?));
        }
    }
    let folder = instance.join("shaderpacks/native-skyreach");
    let mut changed = false;
    for name in list.lines() {
        let from = others
            .iter()
            .find(|(_, files)| files.lines().any(|file| file == name))
            .map_or("shaderpack", |(from, _)| from);
        let new = read(&format!("{from}/{name}")).ok_or_else(|| missing(name))?;
        let path = folder.join(name);
        if fs::read(&path).is_ok_and(|old| old == new) {
            continue;
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, new)?;
        changed = true;
    }
    // The game refuses a pack with files that its manifest doesn't use, so leftovers of an older version must go.
    for below in ["", "post"] {
        for entry in fs::read_dir(folder.join(below)).into_iter().flatten() {
            let entry = entry?;
            let name = Path::new(below).join(entry.file_name());
            if entry.file_type()?.is_file() && !list.lines().any(|known| Path::new(known) == name) {
                fs::remove_file(entry.path())?;
                changed = true;
            }
        }
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installing_updates_the_folder_and_removes_leftovers() {
        let instance = std::env::temp_dir().join(format!("skyreach-{}", std::process::id()));
        let pack = instance.join("shaderpacks/native-skyreach");
        fs::create_dir_all(pack.join("post")).unwrap();
        fs::write(pack.join("post/old.wgsl"), "old").unwrap();
        let read = |name: &str| match name {
            "shaderpack/files.txt" => Some(b"sky.wgsl\ntrim.wgsl\npost/lens.wgsl\n".to_vec()),
            "shaderpack_rays/files.txt" => Some(b"post/lens.wgsl\n".to_vec()),
            "shaderpack_lava/files.txt" | "shaderpack_rays_lava/files.txt" => {
                Some(b"trim.wgsl\n".to_vec())
            }
            "shaderpack/sky.wgsl"
            | "shaderpack/trim.wgsl"
            | "shaderpack/post/lens.wgsl"
            | "shaderpack_rays/post/lens.wgsl"
            | "shaderpack_lava/trim.wgsl"
            | "shaderpack_rays_lava/trim.wgsl" => Some(name.into()),
            _ => None,
        };
        let lens = || fs::read_to_string(pack.join("post/lens.wgsl")).unwrap();
        let trim = || fs::read_to_string(pack.join("trim.wgsl")).unwrap();
        assert!(install_pack(&instance, false, false, read).unwrap());
        assert_eq!(lens(), "shaderpack/post/lens.wgsl");
        assert!(!pack.join("post/old.wgsl").exists());
        assert!(
            !install_pack(&instance, false, false, read).unwrap(),
            "nothing to do the second time"
        );
        assert!(
            install_pack(&instance, true, false, read).unwrap(),
            "ray tracing brings its own files"
        );
        assert_eq!(lens(), "shaderpack_rays/post/lens.wgsl");
        assert_eq!(
            fs::read(pack.join("sky.wgsl")).unwrap(),
            b"shaderpack/sky.wgsl"
        );
        assert!(
            install_pack(&instance, false, false, read).unwrap(),
            "and they go away with it"
        );
        assert_eq!(lens(), "shaderpack/post/lens.wgsl");
        for (rays, from) in [(false, "shaderpack_lava"), (true, "shaderpack_rays_lava")] {
            assert!(install_pack(&instance, rays, true, read).unwrap());
            assert_eq!(trim(), format!("{from}/trim.wgsl"));
            let lenses = if rays {
                "shaderpack_rays"
            } else {
                "shaderpack"
            };
            assert_eq!(lens(), format!("{lenses}/post/lens.wgsl"));
        }
        assert!(install_pack(&instance, false, false, read).unwrap());
        assert_eq!(trim(), "shaderpack/trim.wgsl");
        assert!(install_pack(&instance, false, false, |_| None).is_err());
        fs::remove_dir_all(instance).unwrap();
    }

    #[test]
    fn lava_is_cut_for_those_who_turn_it_on() {
        let instance = std::env::temp_dir().join(format!("skyreach-lava-{}", std::process::id()));
        let options = instance.join("shaderpacks/.horizon-options");
        fs::create_dir_all(&options).unwrap();
        assert!(!wants_lava(&instance), "no options yet");
        for (chosen, wanted) in [
            ("waves=1.0\nexperimental_lava=1\n", true),
            ("experimental_lava=0\n", false),
            ("experimental_water=1\n", false),
        ] {
            fs::write(options.join("skyreach.txt"), chosen).unwrap();
            assert_eq!(wants_lava(&instance), wanted, "{chosen}");
        }
        fs::remove_dir_all(instance).unwrap();
    }

    #[test]
    fn the_reach_of_rays_is_the_players_if_they_chose_one() {
        assert_eq!(ray_chunks(true, None), Some("4"));
        assert_eq!(ray_chunks(true, Some(OsStr::new("8"))), None);
        assert_eq!(ray_chunks(false, None), None);
    }

    #[test]
    fn rays_are_for_those_who_ask_for_them() {
        let instance = std::env::temp_dir().join(format!("skyreach-rays-{}", std::process::id()));
        fs::create_dir_all(&instance).unwrap();
        assert!(!wants_rays(&instance, None), "no settings yet");
        for (settings, asked) in [
            ("fov:1\nrayTracing:on\nhdr:off\n", true),
            ("rayTracing:auto\n", false),
            ("rayTracing:off\n", false),
        ] {
            fs::write(instance.join("horizon-graphics.txt"), settings).unwrap();
            assert_eq!(wants_rays(&instance, None), asked, "{settings}");
            assert!(
                wants_rays(&instance, Some(OsStr::new("1")))
                    && !wants_rays(&instance, Some(OsStr::new("0")))
            );
        }
        fs::remove_dir_all(instance).unwrap();
    }
}
