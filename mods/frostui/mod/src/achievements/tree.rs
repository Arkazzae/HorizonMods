//! The tree of the achievements: a branch per mod, its place on the screen and the progress on it.
use ::serde::Deserialize;
use mod_api::*;

pub const ROOT: usize = 0;
/// Between two achievements one above the other.
const LANE: f32 = 32.;

/// What a mod ships next to the achievements themselves, `achievements/tree.json`.
#[derive(Deserialize)]
pub struct File {
    #[serde(rename = "mod")]
    id: String,
    name: String,
    zone: Zone,
    list: Vec<Entry>,
}
#[derive(Deserialize)]
struct Entry {
    id: String,
    parent: String,
    frame: Frame,
    icon: String,
    #[serde(default)]
    needs: Vec<String>,
    #[serde(default)]
    hidden: bool,
}
/// Where on the tree a branch grows. The order is the one they are placed in.
#[derive(Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Zone {
    Trunk,
    Crown,
    Roots,
}
#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Frame {
    Task,
    Goal,
    Challenge,
}

pub struct Node {
    key: String,
    symbol: String,
    pub title: String,
    pub text: String,
    pub frame: Frame,
    pub icon: Option<ItemKey>,
    /// Names of the other mods it needs.
    pub shared: Vec<String>,
    pub secret: bool,
    pub up: Option<usize>,
    /// Which branch it is on. The root is on none.
    pub branch: Option<usize>,
    depth: usize,
    lane: usize,
    pub at: [f32; 2],
    /// The server says nothing about an achievement more than two steps away.
    pub known: bool,
    pub done: bool,
    pub have: usize,
    pub total: usize,
    /// The items it asks for and whether the player had them, when it asks for items.
    pub parts: Vec<(ItemStack, bool)>,
    /// `yyyy-MM-dd HH:mm:ss Z`
    pub date: String,
}
impl Node {
    fn new(key: String, symbol: &str) -> Self {
        Self {
            key,
            symbol: symbol.into(),
            title: String::new(),
            text: String::new(),
            frame: Frame::Task,
            icon: None,
            shared: Vec::new(),
            secret: false,
            up: None,
            branch: None,
            depth: 0,
            lane: 0,
            at: [0., -26.],
            known: false,
            done: false,
            have: 0,
            total: 0,
            parts: Vec::new(),
            date: String::new(),
        }
    }
}
pub struct Branch {
    pub name: String,
    pub zone: Zone,
    pub y: f32,
    /// 1 to the right of the trunk, -1 to the left.
    pub side: f32,
    lanes: usize,
    depth: usize,
}
pub struct Tree {
    /// The root of the whole tree comes first, and a parent before its children.
    pub nodes: Vec<Node>,
    pub branches: Vec<Branch>,
    pub top: f32,
    pub bottom: f32,
}

pub fn files(host: &dyn ClientHost) -> Vec<File> {
    host.list_resources(PackType::ClientResources, "achievements", "tree.json")
        .iter()
        .filter_map(|id| host.resource(PackType::ClientResources, id))
        .filter_map(|bytes| {
            ::serde_json::from_slice(&bytes)
                .inspect_err(|e| eprintln!("Frost UI: cannot read achievements: {e}"))
                .ok()
        })
        .collect()
}

impl Tree {
    /// The branches the server knows and how far the player got on them.
    pub fn read(host: &dyn ClientHost, files: &[File], width: f32) -> Self {
        let id = |key: &str| Identifier::parse(key).ok();
        let progress = |key: &str| host.local_advancement_progress(&id(key)?);
        let item = |key: &str| host.item_key(&id(key)?);
        let mut held: Vec<_> = files.iter().collect();
        held.retain(|f| {
            f.list
                .first()
                .is_some_and(|e| progress(&format!("{}:{}", f.id, e.id)).is_some())
        });
        let mut tree = Self::grow(held, files, |id| host.is_loaded(id));
        tree.place(width);
        for node in &mut tree.nodes {
            let word = |part| {
                let key = format!("advancements.{}.{part}", node.key.replace(':', "."));
                host.translate(&key)
            };
            node.title = word("title").unwrap_or_else(|| "HorizonMods".into());
            node.text = word("description").unwrap_or_default();
            node.icon = item(&node.symbol);
            let Some(state) = progress(&node.key) else {
                continue;
            };
            let got = || state.criteria.iter().filter_map(|c| c.obtained_at.as_ref());
            node.known = true;
            node.done = state.done;
            node.total = state.criteria.len();
            node.have = got().count();
            node.date = got().max().cloned().unwrap_or_default();
            if node.total > 1 {
                let part = |c: &CriterionProgress| {
                    let stack = ItemStack::new(item(&c.name)?, 1)?;
                    Some((c.obtained_at.is_none(), c.name.clone(), stack))
                };
                let parts: Option<Vec<_>> = state.criteria.iter().map(part).collect();
                let mut parts = parts.unwrap_or_default();
                // What the player has comes first. The game keeps no order of its own.
                parts.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
                node.parts = parts.into_iter().map(|p| (p.2, !p.0)).collect();
            }
        }
        tree
    }

    fn grow(mut held: Vec<&File>, all: &[File], loaded: impl Fn(&str) -> bool) -> Self {
        let mut nodes = vec![Node::new(
            "horizonmods:root".into(),
            "minecraft:spruce_sapling",
        )];
        let mut grown = Vec::new();
        held.sort_by_key(|f| &f.name);
        for file in held {
            let first = nodes.len();
            let mut lanes = 1;
            for entry in &file.list {
                if !entry.needs.iter().all(|id| loaded(id)) {
                    continue;
                }
                let mut node = Node::new(format!("{}:{}", file.id, entry.id), &entry.icon);
                let parent = format!("{}:{}", file.id, entry.parent);
                node.up = (first..nodes.len()).find(|&i| nodes[i].key == parent);
                if let Some(up) = node.up {
                    node.depth = nodes[up].depth + 1;
                    // The first child goes on along the bough, the others start one of their own.
                    node.lane = if nodes[first..].iter().any(|n| n.up == Some(up)) {
                        lanes += 1;
                        lanes - 1
                    } else {
                        nodes[up].lane
                    };
                }
                node.branch = Some(grown.len());
                node.frame = entry.frame;
                node.secret = entry.hidden;
                node.shared = all
                    .iter()
                    .filter(|f| entry.needs.contains(&f.id))
                    .map(|f| f.name.clone())
                    .collect();
                nodes.push(node);
            }
            grown.push(Branch {
                name: file.name.clone(),
                zone: file.zone,
                y: 0.,
                side: 1.,
                lanes,
                depth: nodes[first..].iter().map(|n| n.depth).max().unwrap_or(0),
            });
        }
        Self {
            nodes,
            branches: grown,
            top: 0.,
            bottom: 0.,
        }
    }

    /// Gives every branch a side and a height for a screen this wide. The ground is at 0 and up
    /// is negative.
    fn place(&mut self, width: f32) {
        // The frames are 26 wide. Five of them in a row still fit a window of 320.
        let deepest = self.branches.iter().map(|b| b.depth).max().unwrap_or(0);
        let deepest = deepest.max(1) as f32;
        let reach = (width * 0.5).floor() - 14.;
        let step = ((reach - 34.) / deepest).floor().min(48.);
        let start = (reach - step * deepest).min(40.);
        let mut order: Vec<_> = (0..self.branches.len()).collect();
        order.sort_by_key(|&i| {
            let b = &self.branches[i];
            (b.zone, std::cmp::Reverse(b.depth))
        });
        // How much of the trunk is taken, on the left and on the right.
        let (mut above, mut below) = ([40.; 2], [40.; 2]);
        for i in order {
            let b = &mut self.branches[i];
            let size = LANE * b.lanes as f32 + 16.;
            if b.zone == Zone::Roots {
                let side = usize::from(below[0] > below[1]);
                b.side = side as f32 * 2. - 1.;
                b.y = below[side] + LANE;
                below[side] += size;
            } else {
                let side = usize::from(above[1] <= above[0]);
                b.side = side as f32 * 2. - 1.;
                above[side] += size;
                b.y = LANE - above[side];
            }
        }
        self.top = -above[0].max(above[1]) - 16.;
        self.bottom = below[0].max(below[1]) + 8.;
        for node in &mut self.nodes {
            if let Some(i) = node.branch {
                let b = &self.branches[i];
                node.at = [
                    b.side * (start + step * node.depth as f32),
                    b.y + LANE * node.lane as f32,
                ];
            }
        }
    }

    /// Whether a node starts a bough of its own instead of going on along its parent's.
    pub fn forks(&self, node: &Node) -> bool {
        node.up.is_some_and(|up| self.nodes[up].lane != node.lane)
    }

    /// How many achievements are earned and how many there are, on one branch or on all of them.
    pub fn count(&self, branch: Option<usize>) -> (usize, usize) {
        self.nodes
            .iter()
            .filter(|n| n.branch.is_some() && (branch.is_none() || n.branch == branch))
            .fold((0, 0), |(done, all), n| {
                (done + usize::from(n.done), all + 1)
            })
    }

    /// The nearest node in a direction, for the arrow keys and the D-pad.
    pub fn next(&self, from: usize, [x, y]: [f32; 2]) -> Option<usize> {
        let here = self.nodes.get(from)?.at;
        let cost = |n: &Node| {
            let d = [n.at[0] - here[0], n.at[1] - here[1]];
            let along = d[0] * x + d[1] * y;
            let aside = (d[0] * y).abs() + (d[1] * x).abs();
            (along > 0.).then_some(along + aside * 3.)
        };
        (0..self.nodes.len())
            .filter_map(|i| Some((i, cost(&self.nodes[i])?)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Achievements as `id<parent`, with `+mod` for one that needs another mod.
    fn file(id: &str, zone: Zone, list: &str) -> File {
        let entry = |line: &str| {
            let (line, needs) = line.split_once('+').unwrap_or((line, ""));
            let (id, parent) = line.split_once('<').unwrap_or((line, ""));
            Entry {
                id: id.into(),
                parent: parent.into(),
                frame: Frame::Task,
                icon: "minecraft:stone".into(),
                needs: needs.split_terminator('+').map(Into::into).collect(),
                hidden: false,
            }
        };
        File {
            id: id.into(),
            name: id.to_uppercase(),
            zone,
            list: list.split(' ').map(entry).collect(),
        }
    }
    fn forest() -> Vec<File> {
        vec![
            file("rod", Zone::Trunk, "a b<a c<b d<c e<d f<a g<f h<g"),
            file("soup", Zone::Trunk, "a b<a c<b d<a e<d+cave"),
            file("hat", Zone::Trunk, "a b<a c<b d<a"),
            file("sled", Zone::Crown, "a b<a c<b d<a e<d"),
            file("cave", Zone::Roots, "a b<a c<b d<a"),
            file("door", Zone::Roots, "a b<a c<a d<c"),
        ]
    }
    fn grow(files: &[File], width: f32) -> Tree {
        let mut tree = Tree::grow(files.iter().collect(), files, |id| {
            files.iter().any(|f| f.id == id)
        });
        tree.place(width);
        tree
    }

    #[test]
    fn nothing_overlaps_or_leaves_the_screen() {
        let files = forest();
        for count in 1..=files.len() {
            for width in [320., 427., 480., 640., 960.] {
                let tree = grow(&files[files.len() - count..], width);
                for (i, a) in tree.nodes.iter().enumerate() {
                    assert!(a.at[0].abs() + 13. <= width / 2., "{} at {width}", a.key);
                    for b in &tree.nodes[..i] {
                        let apart = (a.at[0] - b.at[0]).abs().max((a.at[1] - b.at[1]).abs());
                        assert!(apart >= 26., "{} covers {} at {width}", a.key, b.key);
                    }
                }
            }
        }
    }

    #[test]
    fn roots_grow_down_and_the_crown_is_on_top() {
        let tree = grow(&forest(), 480.);
        let heights = |zone| {
            tree.branches
                .iter()
                .filter(move |b| b.zone == zone)
                .map(|b| b.y)
        };
        assert!(heights(Zone::Roots).all(|y| y > 0.));
        assert!(heights(Zone::Trunk).all(|y| y < 0.));
        assert!(heights(Zone::Crown).all(|y| y > tree.top && y < 0.));
        assert!(
            tree.nodes
                .iter()
                .all(|n| n.at[1] > tree.top && n.at[1] < tree.bottom)
        );
    }

    #[test]
    fn a_shared_achievement_needs_both_mods() {
        let files = forest();
        let shared = |tree: &Tree| {
            tree.nodes
                .iter()
                .find(|n| n.key == "soup:e")
                .map(|n| n.shared.clone())
        };
        assert_eq!(shared(&grow(&files, 480.)), Some(vec!["CAVE".into()]));
        assert_eq!(shared(&grow(&files[..3], 480.)), None);
    }

    #[test]
    fn arrows_reach_every_achievement() {
        let tree = grow(&forest(), 480.);
        let mut reached = vec![ROOT];
        let mut i = 0;
        while i < reached.len() {
            for way in [[1., 0.], [-1., 0.], [0., 1.], [0., -1.]] {
                if let Some(next) = tree.next(reached[i], way)
                    && !reached.contains(&next)
                {
                    reached.push(next)
                }
            }
            i += 1;
        }
        assert_eq!(reached.len(), tree.nodes.len());
    }
}
