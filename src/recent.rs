//! Недавние пункты: единственное, что программа хранит на диске.

use std::path::PathBuf;

const MAX: usize = 5;

fn path() -> PathBuf {
    let base = std::env::var_os("CLAYPANEL_HOME").map(PathBuf::from);
    base.unwrap_or_else(|| {
        std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("ClayPanel")
    })
    .join("recent.json")
}

pub fn load() -> Vec<String> {
    let text = std::fs::read(path()).unwrap_or_default();
    let mut list: Vec<String> = serde_json::from_slice(&text).unwrap_or_default();
    list.truncate(MAX);
    list
}

pub fn add(list: &mut Vec<String>, key: String) {
    list.retain(|k| *k != key);
    list.insert(0, key);
    list.truncate(MAX);
}

/// Недавние не стоят сообщения об ошибке: не записались, значит не записались.
pub fn save(list: &[String]) {
    let path = path();
    if let (Some(dir), Ok(text)) = (path.parent(), serde_json::to_vec_pretty(list)) {
        let _ = std::fs::create_dir_all(dir).and_then(|()| std::fs::write(&path, text));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn newest_first_without_repeats() {
        let mut list = Vec::new();
        for k in ["a", "b", "a", "c", "d", "e", "f"] {
            super::add(&mut list, k.into());
        }
        assert_eq!(list, ["f", "e", "d", "c", "a"]);
    }
}
