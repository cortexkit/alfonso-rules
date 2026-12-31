//! How a search finds and orders rows. The command list of the desktop app has the same ranking, so a word that is typed finds the same
//! row in both. Here accents don't count either, as in the other searches of the phones.

use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

/// How a text is compared: without capitals and accents. A Turkish İ, I and ı all count as i: somebody on another keyboard, or a name whose
/// first letter was made a capital by a program that doesn't know Turkish, has the wrong one of them.
fn folded(text: &str) -> String {
    if text.is_ascii() {
        return text.to_ascii_lowercase();
    }
    text.nfd()
        .filter(|part| !is_combining_mark(*part))
        .flat_map(char::to_lowercase)
        .map(|letter| if letter == 'ı' { 'i' } else { letter })
        .collect()
}

/// How well a row fits. The better one is smaller.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Rank {
    /// A word of the title begins with what is typed.
    Word,
    /// It stands inside a word of the title.
    Inside,
    /// Only the quieter words below the title have it.
    Quieter,
}

/// What is typed, ready to be looked for.
pub(crate) struct Query(String);

impl Query {
    /// Capitals, accents and spaces around it don't count.
    pub(crate) fn new(typed: &str) -> Self {
        Self(folded(typed.trim()))
    }

    /// How well a row with this title and these quieter words fits, or `None` if it doesn't. An empty search fits everything.
    pub(crate) fn rank(&self, title: &str, quieter: Option<&str>) -> Option<Rank> {
        let query = self.0.as_str();
        if query.is_empty() {
            return Some(Rank::Word);
        }
        let title = folded(title);
        let mut is_inside = false;
        for (at, _) in title.match_indices(query) {
            is_inside = true;
            let before = title
                .get(..at)
                .and_then(|before| before.chars().next_back());
            if before.is_none_or(|before| !before.is_alphanumeric()) {
                return Some(Rank::Word);
            }
        }
        if is_inside {
            return Some(Rank::Inside);
        }
        quieter
            .is_some_and(|words| folded(words).contains(query))
            .then_some(Rank::Quieter)
    }

    /// The groups with only what fits. In each, the better match comes first, and equal ones keep their order. A group in which only
    /// quieter words fit comes after those in which a title does, and one without a match is left out.
    pub(crate) fn filter<G, R>(
        &self,
        groups: Vec<(G, Vec<R>)>,
        rank: impl Fn(&R) -> Option<Rank>,
    ) -> Vec<(G, Vec<R>)> {
        let mut found: Vec<(bool, G, Vec<R>)> = groups
            .into_iter()
            .filter_map(|(group, rows)| {
                let mut rows: Vec<(Rank, R)> = rows
                    .into_iter()
                    .filter_map(|row| rank(&row).map(|rank| (rank, row)))
                    .collect();
                rows.sort_by_key(|(rank, _)| *rank);
                let is_quieter = rows.first()?.0 == Rank::Quieter;
                let rows = rows.into_iter().map(|(_, row)| row).collect();
                Some((is_quieter, group, rows))
            })
            .collect();
        found.sort_by_key(|(is_quieter, ..)| *is_quieter);
        found
            .into_iter()
            .map(|(_, group, rows)| (group, rows))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{Query, Rank};

    #[test]
    fn a_word_that_begins_so_comes_before_one_that_only_has_it_and_quieter_words_last() {
        let rank = |typed: &str, title: &str, quieter| Query::new(typed).rank(title, quieter);
        assert_eq!(rank("", "Garden", None), Some(Rank::Word));
        assert_eq!(rank(" GAR ", "Garden", None), Some(Rank::Word));
        assert_eq!(rank("shed", "Garden shed", None), Some(Rank::Word));
        assert_eq!(rank("shed", "Garden-shed", None), Some(Rank::Word));
        assert_eq!(rank("den", "Garden", None), Some(Rank::Inside));
        // The first place is inside of a word, the second one begins one.
        assert_eq!(rank("den", "Garden den", None), Some(Rank::Word));
        assert_eq!(
            rank("ada", "Garden", Some("under Ada")),
            Some(Rank::Quieter)
        );
        assert_eq!(rank("clio", "Garden", Some("under Ada")), None);
        for typed in ["istanbul", "İstanbul", "ISTANBUL", "ıstanbul"] {
            assert_eq!(rank(typed, "İstanbul", None), Some(Rank::Word), "{typed}");
        }
        assert_eq!(rank("ısı", "Isı ölçümü", None), Some(Rank::Word));
        assert_eq!(rank("olcum", "Isı ölçümü", None), Some(Rank::Word));
        assert_eq!(rank("zoe", "For Zoë", None), Some(Rank::Word));
        // Several words are one piece of text, as they were typed.
        assert_eq!(rank("shed garden", "Garden shed", None), None);
    }

    /// The Return key takes the first row, so a title that fits comes before a row that only mentions the word.
    #[test]
    fn a_group_with_a_matching_title_comes_before_one_with_only_quieter_words() {
        let groups = || {
            vec![
                ("first", vec![("Studio", "Ada leads it"), ("Bakery", "")]),
                ("second", vec![("Garden", ""), ("Ada’s notes", "")]),
            ]
        };
        let found = |typed: &str| {
            let query = Query::new(typed);
            query.filter(groups(), |row| query.rank(row.0, Some(row.1)))
        };
        assert_eq!(
            found("ada"),
            [
                ("second", vec![("Ada’s notes", "")]),
                ("first", vec![("Studio", "Ada leads it")]),
            ]
        );
        assert_eq!(found(""), groups());
        assert_eq!(found("bak"), [("first", vec![("Bakery", "")])]);
        assert!(found("nothing").is_empty());
    }
}
