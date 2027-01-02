//! specialize PACK... : changes unpacked shader packs on disk the way Pulse changes them in the game.
//! The checks of Skyreach run on the result too, since Horizon counts a stage after these changes.
use std::{collections::BTreeMap, env, fs, path::Path};

#[allow(dead_code)]
#[path = "../mod/src/shaders.rs"]
mod shaders;

fn read(root: &Path, folder: &Path, files: &mut BTreeMap<String, Vec<u8>>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            read(root, &path, files);
        } else {
            let name = path.strip_prefix(root).unwrap().to_str().unwrap().replace('\\', "/");
            files.insert(name, fs::read(&path).unwrap());
        }
    }
}

fn main() {
    for root in env::args().skip(1) {
        let root = Path::new(&root);
        let mut files = BTreeMap::new();
        read(root, root, &mut files);
        let original = files.clone();
        let count = shaders::prepare("skyreach", "0.1.0", &mut files, Some([8, 8, 1]));
        for (name, data) in files.iter().filter(|(name, data)| original.get(*name) != Some(data)) {
            fs::write(root.join(name), data).unwrap();
        }
        println!("{count}");
    }
}
