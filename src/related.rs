use std::collections::{BTreeSet, HashMap};

use rust_stemmers::{Algorithm, Stemmer};

use crate::project::Project;
use crate::requirement::{Header, Id, Requirement, refers_to};

/// How many matches are shown in full, each of which has to be judged for `create`.
pub const FULL: usize = 20;
/// How many matches are shown with one line each.
pub const SHORT: usize = 30;
/// How many more of the domain of the best match follow them.
pub const SAME_DOMAIN: usize = 20;

pub struct Related<'a> {
    /// Best first.
    pub matches: Vec<&'a Requirement>,
    /// Linked or named in the text, in either direction, and not among the matches.
    pub neighbours: Vec<&'a Requirement>,
}

/// Finds the rules in force about the same thing, except those to `leave_out`. `id` is missing for a draft.
/// `search_words` are other names for what the rule is about, `most` is the highest number of matches.
pub fn find<'a>(
    project: &'a Project,
    id: Option<&Id>,
    header: &Header,
    text: &str,
    search_words: &str,
    leave_out: &[Id],
    most: usize,
) -> Related<'a> {
    let others: Vec<&Requirement> = project
        .requirements
        .iter()
        .filter(|r| Some(&r.id) != id && !leave_out.contains(&r.id))
        .filter(|r| !r.header.state.no_longer_holds())
        .collect();
    let texts: Vec<String> = others
        .iter()
        .map(|r| format!("{} {}", r.header.title, r.text))
        .collect();
    let matches: Vec<&Requirement> =
        rank(&format!("{} {text} {search_words}", header.title), &texts)
            .into_iter()
            .take(most)
            .map(|index| others[index])
            .collect();

    let is_linked = |r: &Requirement| {
        refers_to(header, text, &r.id) || id.is_some_and(|id| refers_to(&r.header, &r.text, id))
    };
    let neighbours = others
        .into_iter()
        .filter(|r| is_linked(r) && !matches.iter().any(|m| m.id == r.id))
        .collect();
    Related {
        matches,
        neighbours,
    }
}

/// Ranks the texts that share a word with `query` by BM25 and returns their indexes, best first.
fn rank(query: &str, texts: &[String]) -> Vec<usize> {
    const K1: f64 = 1.2;
    const B: f64 = 0.75;

    let stemmers = [Algorithm::German, Algorithm::English].map(Stemmer::create);
    let documents: Vec<Vec<String>> = texts.iter().map(|t| words(&stemmers, t)).collect();
    let count = documents.len() as f64;
    let average_length = documents.iter().map(Vec::len).sum::<usize>() as f64 / count;

    let mut scores = vec![0.0; documents.len()];
    let frequencies: Vec<HashMap<&str, f64>> = documents
        .iter()
        .map(|document| {
            let mut frequency = HashMap::new();
            for word in document {
                *frequency.entry(word.as_str()).or_default() += 1.0;
            }
            frequency
        })
        .collect();
    // Sorted, because the order of adding up changes the last digits of a score and so could break ties at random.
    let query: BTreeSet<String> = words(&stemmers, query).into_iter().collect();
    for word in &query {
        let word = word.as_str();
        let containing = frequencies.iter().filter(|f| f.contains_key(word)).count() as f64;
        let weight = (1.0 + (count - containing + 0.5) / (containing + 0.5)).ln();
        for (index, frequency) in frequencies.iter().enumerate() {
            if let Some(n) = frequency.get(word) {
                let length = documents[index].len() as f64 / average_length;
                scores[index] += weight * n * (K1 + 1.0) / (n + K1 * (1.0 - B + B * length));
            }
        }
    }

    let mut ranked: Vec<usize> = (0..texts.len()).filter(|&i| scores[i] > 0.0).collect();
    ranked.sort_by(|&a, &b| scores[b].total_cmp(&scores[a]));
    ranked
}

/// Applies all stemmers to every word, so that no language has to be set.
fn words(stemmers: &[Stemmer], text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| {
            stemmers
                .iter()
                .fold(word.to_string(), |word, s| s.stem(&word).into_owned())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ranked(query: &str, texts: &[&str]) -> Vec<usize> {
        let texts: Vec<String> = texts.iter().map(|t| t.to_string()).collect();
        rank(query, &texts)
    }

    #[test]
    fn inflected_words_match_in_german_and_english() {
        for (one, other) in [
            ("Ausleihe", "Ausleihen"),
            ("Buch", "Bücher"),
            ("loan", "loans"),
            ("copy", "copies"),
            ("extend", "extended"),
        ] {
            assert_eq!(ranked(one, &[other]), [0], "{one} {other}");
            assert_eq!(ranked(other, &[one]), [0], "{other} {one}");
        }
    }

    #[test]
    fn a_rare_word_counts_more_than_a_common_one() {
        let texts = ["reader pays", "reader waits", "reader reads", "fine grows"];
        assert_eq!(ranked("reader fine", &texts)[0], 3);
    }

    #[test]
    fn texts_without_a_common_word_are_left_out() {
        assert_eq!(ranked("fine", &["shelf", "Fine!"]), [1]);
        assert!(ranked("fine", &[]).is_empty());
    }

    #[test]
    fn equal_texts_keep_their_order() {
        assert_eq!(ranked("late fine", &["late fine"; 4]), [0, 1, 2, 3]);
    }
}
