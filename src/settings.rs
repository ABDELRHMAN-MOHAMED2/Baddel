use crate::{keyboard::Pair, win::*};
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub arabic: bool,
    pub mode: u8,
    pub pair: Pair,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            arabic: true,
            mode: 0,
            pair: Pair::default(),
        }
    }
}

fn path() -> Option<PathBuf> {
    let root = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    if !root.is_absolute() {
        return None;
    }
    Some(root.join("Baddel").join("preferences.txt"))
}
impl Config {
    pub fn l<'a>(&self, ar: &'a str, en: &'a str) -> &'a str {
        if self.arabic {
            ar
        } else {
            en
        }
    }
    fn parse(s: &str) -> Option<Self> {
        let mut lines = s.trim_start_matches('\u{feff}').lines();
        let arabic = match lines.next()? {
            "ar" => true,
            "en" => false,
            _ => return None,
        };
        let mode = lines.next()?.parse::<u8>().ok()?;
        if mode > 2 {
            return None;
        }
        let pair = Pair(lines.next()?.parse().ok()?, lines.next()?.parse().ok()?);
        Some(Self { arabic, mode, pair })
    }
    pub fn load() -> Self {
        path()
            .and_then(|p| fs::read_to_string(p).ok())
            .and_then(|s| Self::parse(&s))
            .unwrap_or_default()
    }
    fn encode(self) -> String {
        format!(
            "{}\r\n{}\r\n{}\r\n{}\r\n",
            self.l("ar", "en"),
            self.mode,
            self.pair.0,
            self.pair.1
        )
    }
    pub fn save(self) -> bool {
        let Some(path) = path() else {
            return false;
        };
        if let Some(dir) = path.parent() {
            if fs::create_dir_all(dir).is_err() {
                return false;
            }
        }
        fs::write(path, self.encode()).is_ok()
    }
    pub fn name(self, v: H) -> String {
        if v == 0 {
            return "—".into();
        }
        let id = (v & 65535) as u32;
        if id == 0x409 {
            return "English (US)".into();
        }
        if id == 0x809 {
            return "English (UK)".into();
        }
        if self.arabic && id == 0xc01 {
            return "العربية (مصر)".into();
        }
        let mut text = [0u16; 160];
        let prop = if self.arabic && id & 1023 == 1 {
            0x73
        } else {
            0x72
        };
        let n = unsafe { GetLocaleInfoW(id, prop, text.as_mut_ptr(), text.len() as i32) };
        if n > 1 {
            String::from_utf16_lossy(&text[..n as usize - 1])
        } else {
            format!("Layout {id:04X}")
        }
    }
    pub fn label(self, v: H, all: &[H]) -> String {
        let name = self.name(v);
        if all
            .iter()
            .any(|&other| other != v && (other & 65535) == (v & 65535))
        {
            format!("{} · {:04X}", name, (v >> 16) & 65535)
        } else {
            name
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn import_settings() {
        let cfg = Config::parse("en\r\n2\r\n67699713\r\n67699717\r\n").unwrap();
        assert!(!cfg.arabic);
        assert_eq!(cfg.mode, 2);
        assert_eq!(cfg.pair.1, 67699717);
        assert_eq!(cfg.encode().lines().count(), 4);
        assert!(Config::parse("ar\n4\n5\n6").is_none());
    }
}
