//! Which dishes stand on a table. Food is flat and lies down, unless a resource pack has
//! models of it. Such a pack lists them in `assets/<name>/standing/*.txt`, one to a line.
use mod_api::*;
use std::collections::HashSet;
use std::sync::{LazyLock, RwLock};

static DISHES: LazyLock<RwLock<HashSet<String>>> = LazyLock::new(Default::default);

fn read(list: &str) -> impl Iterator<Item = String> {
    let lines = list.lines().map(str::trim);
    lines.filter(|line| !line.is_empty()).map(str::to_string)
}

/// Reads the lists again after each change of resources.
pub fn load(host: &dyn ClientHost) {
    let pack = PackType::ClientResources;
    let lists = host.list_resources(pack, "standing", ".txt");
    let found = lists
        .iter()
        .filter_map(|id| String::from_utf8(host.resource(pack, id)?).ok())
        .flat_map(|list| read(&list).collect::<Vec<_>>())
        .collect();
    if let Ok(mut dishes) = DISHES.write() {
        *dishes = found;
    }
}

pub fn stands(host: &dyn Host, stack: &ItemStack) -> bool {
    let name = stack.item().id(host).to_string();
    DISHES.read().is_ok_and(|dishes| dishes.contains(&name))
}

#[test]
fn a_list_has_one_dish_to_a_line() {
    let dishes: Vec<_> = read("a:soup\r\n\n  b:cake \n").collect();
    assert_eq!(dishes, ["a:soup", "b:cake"]);
}
