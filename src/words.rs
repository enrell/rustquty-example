//! Word-level text helpers.

/// Count the number of whitespace-separated words in `text`.
pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

/// Reverse the order of the words in `text`, preserving single spaces.
pub fn reverse_words(text: &str) -> String {
    text.split_whitespace().rev().collect::<Vec<_>>().join(" ")
}

/// Return the longest word in `text`, or `None` when there are no words.
pub fn longest_word(text: &str) -> Option<&str> {
    text.split_whitespace()
        .max_by_key(|word| word.chars().count())
}

/// Check whether `word` reads the same forwards and backwards,
/// ignoring ASCII letter case.
pub fn is_palindrome(word: &str) -> bool {
    let normalized: Vec<char> = word.to_ascii_lowercase().chars().collect();
    normalized.iter().eq(normalized.iter().rev())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words() {
        assert_eq!(word_count("one two three"), 3);
        assert_eq!(word_count(""), 0);
        assert_eq!(word_count("  spaced   out  "), 2);
    }

    #[test]
    fn reverses_word_order() {
        assert_eq!(reverse_words("rust is fun"), "fun is rust");
        assert_eq!(reverse_words("single"), "single");
    }

    #[test]
    fn finds_longest_word() {
        assert_eq!(longest_word("a bb ccc dd"), Some("ccc"));
        assert_eq!(longest_word(""), None);
    }

    #[test]
    fn detects_palindromes() {
        assert!(is_palindrome("level"));
        assert!(is_palindrome("Racecar"));
        assert!(!is_palindrome("rust"));
        assert!(is_palindrome(""));
    }
}
