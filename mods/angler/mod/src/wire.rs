pub struct Writer(pub Vec<u8>);

impl Writer {
    pub fn new() -> Self {
        Self(Vec::new())
    }
    pub fn u8(&mut self, v: u8) {
        self.0.push(v);
    }
    pub fn u16(&mut self, v: u16) {
        self.0.extend(v.to_le_bytes());
    }
    pub fn u32(&mut self, v: u32) {
        self.0.extend(v.to_le_bytes());
    }
    pub fn u64(&mut self, v: u64) {
        self.0.extend(v.to_le_bytes());
    }
    pub fn f32(&mut self, v: f32) {
        self.0.extend(v.to_le_bytes());
    }
    pub fn text(&mut self, v: &str) {
        self.u8(v.len().min(255) as u8);
        self.0.extend(&v.as_bytes()[..v.len().min(255)]);
    }
}

pub struct Reader<'a>(pub &'a [u8]);

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (head, tail) = self.0.split_first_chunk::<N>()?;
        self.0 = tail;
        Some(*head)
    }
    pub fn u8(&mut self) -> Option<u8> {
        self.take::<1>().map(|b| b[0])
    }
    pub fn u16(&mut self) -> Option<u16> {
        self.take().map(u16::from_le_bytes)
    }
    pub fn u32(&mut self) -> Option<u32> {
        self.take().map(u32::from_le_bytes)
    }
    pub fn u64(&mut self) -> Option<u64> {
        self.take().map(u64::from_le_bytes)
    }
    pub fn f32(&mut self) -> Option<f32> {
        self.take().map(f32::from_le_bytes)
    }
    pub fn text(&mut self) -> Option<String> {
        let len = usize::from(self.u8()?);
        let (head, tail) = self.0.split_at_checked(len)?;
        self.0 = tail;
        String::from_utf8(head.to_vec()).ok()
    }
}
use crate::{
    fight::{FightSetup, Rod},
    fish::{SizeClass, Style},
    rules::Album,
};
pub const WAIT: u8 = 1;
pub const BITE: u8 = 2;
pub const WIN: u8 = 3;
pub const LOST: u8 = 4;
pub const SNAP: u8 = 5;
pub const STOP: u8 = 6;
pub const BOOK: u8 = 7;
pub const BOARD: u8 = 8;
pub const BENCH: u8 = 9;
pub const STRIKE: u8 = 10;
pub const CHUNK: u8 = 11;
pub const FIT: u8 = 12;
pub const REJECT: u8 = 13;
pub const NIBBLE: u8 = 14;
pub const LAUNCH: u8 = 15;
pub const RECORDS: u8 = 16;
pub const CRAFT: u8 = 17;

impl Writer {
    pub fn setup(&mut self, s: FightSetup) {
        self.u64(s.seed);
        self.u8(s.class as u8);
        self.u8(s.style as u8);
        self.f32(s.strength);
        self.u8(s.glints as u8);
        self.0.extend([s.rod.line, s.rod.hook, s.rod.reel]);
        self.0.extend(s.rod.bonus.map(|b| b as u8))
    }
    pub fn album(&mut self, a: &Album) {
        for (count, best) in a.entries {
            self.u32(count);
            self.u16(best)
        }
    }
}
impl Reader<'_> {
    pub fn three(&mut self) -> Option<[u8; 3]> {
        self.take()
    }
    pub fn setup(&mut self) -> Option<FightSetup> {
        let seed = self.u64()?;
        let class = *SizeClass::ALL.get(self.u8()? as usize)?;
        let style = *Style::ALL.get(self.u8()? as usize)?;
        let strength = self.f32()?;
        let glints = self.u8()? != 0;
        let [line, hook, reel] = self.three()?;
        let bonus = self.three()?.map(|n| n as i8);
        Some(FightSetup {
            seed,
            class,
            style,
            strength,
            glints,
            rod: Rod {
                line,
                hook,
                reel,
                bonus,
            },
        })
    }
    pub fn album(&mut self) -> Option<Album> {
        let mut a = Album::default();
        for (i, entry) in a.entries.iter_mut().enumerate() {
            if crate::waters::legacy_length(i) && self.0.is_empty() {
                break;
            }
            *entry = (self.u32()?, self.u16()?)
        }
        Some(a)
    }
}

pub const CLOSE: u8 = 15;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn setup_preserves_signed_bonuses_and_rejects_partial_messages() {
        let mut w = Writer::new();
        let mut s = FightSetup::default();
        s.rod.bonus = [-10, 20, -4];
        w.setup(s);
        let mut r = Reader(&w.0);
        let decoded = r.setup().unwrap();
        assert_eq!(decoded.rod.bonus, s.rod.bonus);
        assert!(r.0.is_empty());
        for len in 0..w.0.len() {
            assert!(Reader(&w.0[..len]).setup().is_none())
        }
    }
}
