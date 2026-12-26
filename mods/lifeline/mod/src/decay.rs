use crate::config::Rules;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i64)]
pub enum Stage {
    #[default]
    Fresh,
    Bones,
    Buried,
    DugUp,
}

impl Stage {
    pub fn from_code(code: i64) -> Option<Self> {
        [Self::Fresh, Self::Bones, Self::Buried, Self::DugUp]
            .into_iter()
            .find(|s| *s as i64 == code)
    }

    // Use world time so a chunk that was unloaded can skip straight to burial.
    pub fn advance(self, age: i64, r: Rules) -> Self {
        if self == Self::DugUp {
            return self;
        }
        if r.decay == 0 || age < i64::from(r.decay) {
            return Self::Fresh;
        }
        if r.burial > 0 && age >= i64::from(r.decay) + i64::from(r.burial) {
            Self::Buried
        } else {
            Self::Bones
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bones_keep_their_pose_until_dug_up_and_do_not_rebury() {
        let mut r = crate::config::rules();
        r.decay = 40;
        r.burial = 80;
        assert_eq!(Stage::Fresh.advance(39, r), Stage::Fresh);
        assert_eq!(Stage::Fresh.advance(40, r), Stage::Bones);
        assert_eq!(Stage::Bones.advance(119, r), Stage::Bones);
        assert_eq!(Stage::Fresh.advance(120, r), Stage::Buried);
        assert_eq!(Stage::DugUp.advance(6000, r), Stage::DugUp);
        r.burial = 0;
        assert_eq!(Stage::Buried.advance(6000, r), Stage::Bones);
        r.decay = 0;
        assert_eq!(Stage::Fresh.advance(6000, r), Stage::Fresh);
    }
}
