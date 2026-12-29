//! Поиск: все слова запроса должны найтись, название важнее пояснения.

/// Строчные буквы без «ё» и диакритики, чтобы «учетные» находило «учётные», а «retea» — «rețea».
pub fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'ё' => 'е',
            'ă' | 'â' => 'a',
            'î' => 'i',
            'ș' | 'ş' => 's',
            'ț' | 'ţ' => 't',
            c => c,
        })
        .collect()
}

/// То же, что набрано, но в русской раскладке: «pder» это «звук».
fn russian_layout(text: &str) -> String {
    const EN: &str = "qwertyuiop[]asdfghjkl;'zxcvbnm,.`";
    const RU: &str = "йцукенгшщзхъфывапролджэячсмитьбюе";
    text.chars().map(|c| EN.chars().zip(RU.chars()).find(|(e, _)| *e == c).map_or(c, |(_, r)| r)).collect()
}

/// Уже приведённые к общему виду строки одного пункта.
pub struct Entry {
    pub name: String,
    pub rest: String,
}

impl Entry {
    pub fn new(name: &str, rest: &str) -> Self {
        Self { name: fold(name), rest: fold(rest) }
    }

    fn word(&self, word: &str) -> Option<u32> {
        let starts = |text: &str, w: &str| text.split(|c: char| !c.is_alphanumeric()).any(|t| t.starts_with(w));
        let score = |w: &str| {
            if self.name.starts_with(w) {
                Some(100)
            } else if starts(&self.name, w) {
                Some(80)
            } else if starts(&self.rest, w) {
                Some(40)
            } else if self.name.contains(w) {
                Some(30)
            } else {
                self.rest.contains(w).then_some(10)
            }
        };
        score(word).or_else(|| {
            // Окончания: «программу» находит «программы».
            let n = word.chars().count();
            let stem: String = word.chars().take(n.saturating_sub(if n > 6 { 2 } else { 1 })).collect();
            if n > 4 { score(&stem).map(|s| s / 2) } else { None }
        })
    }

    fn matches(&self, query: &str) -> Option<u32> {
        let mut total = if self.name == query { 200 } else { 0 };
        for word in query.split_whitespace() {
            total += self.word(word)?;
        }
        Some(total)
    }
}

/// Номера подходящих пунктов, лучшие первыми.
pub fn find(entries: &[Entry], query: &str) -> Vec<usize> {
    let query = fold(query.trim());
    if query.is_empty() {
        return Vec::new();
    }
    let run = |q: &str| {
        let mut found: Vec<(u32, usize)> =
            entries.iter().enumerate().filter_map(|(i, e)| Some((e.matches(q)?, i))).collect();
        found.sort_by_key(|(score, i)| (std::cmp::Reverse(*score), *i));
        found.into_iter().map(|(_, i)| i).collect::<Vec<_>>()
    };
    let found = run(&query);
    if found.is_empty() { run(&russian_layout(&query)) } else { found }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries() -> Vec<Entry> {
        [("Звук", "Устройства"), ("Удаление программы", "appwiz"), ("Учётные записи", ""), ("Rețea", "звук сети")]
            .map(|(n, r)| Entry::new(n, r))
            .into()
    }

    #[test]
    fn finds_by_name_hint_ending_and_wrong_layout() {
        let e = entries();
        assert_eq!(find(&e, "звук"), [0, 3], "название выше пояснения");
        assert_eq!(find(&e, "УДАЛИТЬ программу"), Vec::<usize>::new(), "нужны все слова");
        assert_eq!(find(&e, "программу"), [1]);
        assert_eq!(find(&e, "учетные зап"), [2]);
        assert_eq!(find(&e, "retea"), [3]);
        assert_eq!(find(&e, "pder"), [0, 3]);
        assert!(find(&e, "  ").is_empty());
    }
}
