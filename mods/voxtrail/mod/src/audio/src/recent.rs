//! Remembers something about the things that were asked for last.

/// At most `N` things. When there are more, the one that nobody has asked about for longest goes.
#[derive(Clone, Debug)]
pub struct Recent<T, const N: usize> {
    /// The latest at the end.
    all: Vec<(u64, T)>,
}

impl<T, const N: usize> Recent<T, N> {
    pub const fn new() -> Self {
        Self { all: Vec::new() }
    }

    pub fn put(&mut self, key: u64, thing: T) {
        self.all.retain(|(known, _)| *known != key);
        if self.all.len() >= N {
            self.all.remove(0);
        }
        self.all.push((key, thing));
    }

    pub fn get(&mut self, key: u64) -> Option<&T> {
        let i = self.all.iter().position(|(known, _)| *known == key)?;
        self.all[i..].rotate_left(1);
        self.all.last().map(|(_, thing)| thing)
    }
}

impl<T, const N: usize> Default for Recent<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_goes_on_is_never_forgotten() {
        let mut recent = Recent::<&str, 4>::new();
        recent.put(1, "the runners of a sled");
        for step in 2..100 {
            recent.put(step, "a step");
            assert_eq!(recent.get(1), Some(&"the runners of a sled"), "after {step} steps");
        }
        assert_eq!(recent.get(2), None);
        assert_eq!(recent.all.len(), 4);
        recent.put(1, "on ice now");
        assert_eq!(recent.get(1), Some(&"on ice now"));
        assert_eq!(recent.all.len(), 4);
    }
}
