//! Word Lock: crack a hidden five-letter word in six tries. Each guess
//! marks its letters: in the right spot, in the word but elsewhere, or not
//! in the word at all.

use std::time::{SystemTime, UNIX_EPOCH};

use crossterm::event::KeyCode;

pub const LENGTH: usize = 5;
pub const TRIES: usize = 6;
/// How many letters of the answer a game may reveal.
pub const HINTS: usize = 3;
/// The words the lock can be set to, common enough for anyone to know.
const ANSWERS: &str = include_str!("word_lock/answers.txt");
/// More words a guess may be, though never the answer.
const MORE: &str = include_str!("word_lock/more.txt");

/// What a guess learns about one of its letters, worst first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mark {
    Absent,
    Present,
    Exact,
}

pub struct WordLock {
    pub answer: String,
    /// Guesses so far, with their marks.
    pub guesses: Vec<(String, [Mark; LENGTH])>,
    /// The guess being typed.
    pub typed: String,
    pub won: bool,
    pub lost: bool,
    /// Why the last guess was turned down, until the next key.
    pub notice: Option<&'static str>,
    /// The spots whose letters hints have revealed, in order.
    pub hinted: Vec<usize>,
}

impl Default for WordLock {
    fn default() -> Self {
        Self::new()
    }
}

impl WordLock {
    pub fn new() -> Self {
        Self::seeded(SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64))
    }

    pub fn seeded(seed: u64) -> Self {
        let words: Vec<&str> = ANSWERS.split_whitespace().collect();
        let pick = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 33;
        Self::with_answer(words[pick as usize % words.len()])
    }

    pub fn with_answer(answer: &str) -> Self {
        Self { answer: answer.to_string(), guesses: Vec::new(), typed: String::new(), won: false, lost: false, notice: None, hinted: Vec::new() }
    }

    /// A new word.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// The best mark any guess has given `letter`, if it has been tried.
    pub fn letter(&self, letter: char) -> Option<Mark> {
        self.guesses
            .iter()
            .flat_map(|(word, marks)| word.chars().zip(marks.iter().copied()))
            .filter(|&(c, _)| c == letter)
            .map(|(_, m)| m)
            .max()
    }

    /// Letters type, Backspace deletes and Enter guesses. Once the word is
    /// cracked, or the tries are used up, Enter sets a new one.
    pub fn handle_key(&mut self, key: KeyCode) {
        self.notice = None;
        if self.won || self.lost {
            if key == KeyCode::Enter {
                self.reset();
            }
            return;
        }
        match key {
            KeyCode::Char(c) if c.is_ascii_alphabetic() && self.typed.len() < LENGTH => {
                self.typed.push(c.to_ascii_lowercase());
            }
            KeyCode::Backspace => {
                self.typed.pop();
            }
            KeyCode::Enter => self.guess(),
            KeyCode::Tab | KeyCode::Char('?') => self.hint(),
            _ => {}
        }
    }

    /// Reveal the letter at the leftmost spot not yet cracked or hinted.
    fn hint(&mut self) {
        if self.hinted.len() == HINTS {
            self.notice = Some("No hints left");
            return;
        }
        let known = |i: usize| self.hinted.contains(&i) || self.guesses.iter().any(|(_, m)| m[i] == Mark::Exact);
        match (0..LENGTH).find(|&i| !known(i)) {
            Some(i) => self.hinted.push(i),
            None => self.notice = Some("Every spot is known"),
        }
    }

    fn guess(&mut self) {
        if self.typed.len() < LENGTH {
            self.notice = Some("Not enough letters");
            return;
        }
        if !is_word(&self.typed) {
            self.notice = Some("Not in the word list");
            return;
        }
        let marks = marks(&self.typed, &self.answer);
        self.guesses.push((std::mem::take(&mut self.typed), marks));
        self.won = marks == [Mark::Exact; LENGTH];
        self.lost = !self.won && self.guesses.len() == TRIES;
    }
}

pub fn is_word(word: &str) -> bool {
    ANSWERS.split_whitespace().chain(MORE.split_whitespace()).any(|w| w == word)
}

/// The marks `guess` earns against `answer`. Letters in the right spot are
/// marked first; then each other letter is present only while the answer
/// has that letter to spare, so a letter guessed twice is not marked twice
/// when the answer has it once.
pub fn marks(guess: &str, answer: &str) -> [Mark; LENGTH] {
    let (g, a) = (guess.as_bytes(), answer.as_bytes());
    let mut marks = [Mark::Absent; LENGTH];
    let mut spare = [0u8; 26];
    for i in 0..LENGTH {
        if g[i] == a[i] {
            marks[i] = Mark::Exact;
        } else {
            spare[(a[i] - b'a') as usize] += 1;
        }
    }
    for i in 0..LENGTH {
        let left = &mut spare[(g[i] - b'a') as usize];
        if marks[i] != Mark::Exact && *left > 0 {
            marks[i] = Mark::Present;
            *left -= 1;
        }
    }
    marks
}

#[cfg(test)]
mod tests {
    use super::*;
    use Mark::{Absent as A, Exact as E, Present as P};

    fn type_word(g: &mut WordLock, word: &str) {
        for c in word.chars() {
            g.handle_key(KeyCode::Char(c));
        }
        g.handle_key(KeyCode::Enter);
    }

    #[test]
    fn the_word_lists_are_five_lowercase_letters_without_repeats() {
        let answers: Vec<&str> = ANSWERS.split_whitespace().collect();
        let all: Vec<&str> = answers.iter().copied().chain(MORE.split_whitespace()).collect();
        assert!(answers.len() > 800 && all.len() > 2000);
        assert!(all.iter().all(|w| w.len() == LENGTH && w.bytes().all(|b| b.is_ascii_lowercase())));
        let mut sorted = all.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), all.len(), "a word is listed twice");
    }

    #[test]
    fn marks_count_repeated_letters_once_each() {
        assert_eq!(marks("crane", "crane"), [E; 5]);
        assert_eq!(marks("trace", "crane"), [A, E, E, P, E]);
        // One E in the answer: the exact one takes it, and the others miss.
        assert_eq!(marks("geese", "those"), [A, A, A, E, E]);
        // Two Ls in each, neither in place.
        assert_eq!(marks("llama", "hello"), [P, P, A, A, A]);
        assert_eq!(marks("allow", "hello"), [A, P, E, P, A]);
    }

    #[test]
    fn hints_reveal_unknown_spots_left_to_right_up_to_the_limit() {
        let mut g = WordLock::with_answer("crane");
        type_word(&mut g, "cloud");
        g.handle_key(KeyCode::Tab);
        assert_eq!(g.hinted, [1], "the C is already cracked");
        g.handle_key(KeyCode::Char('?'));
        g.handle_key(KeyCode::Tab);
        assert_eq!(g.hinted, [1, 2, 3]);
        g.handle_key(KeyCode::Tab);
        assert_eq!((g.hinted.len(), g.notice), (3, Some("No hints left")));
        let mut g = WordLock::with_answer("crane");
        type_word(&mut g, "crane");
        g.handle_key(KeyCode::Tab);
        assert!(g.hinted.is_empty(), "nothing to hint once won");
    }

    #[test]
    fn letters_type_up_to_five_and_backspace_deletes() {
        let mut g = WordLock::with_answer("crane");
        for c in "ABCDEFG".chars() {
            g.handle_key(KeyCode::Char(c));
        }
        assert_eq!(g.typed, "abcde");
        g.handle_key(KeyCode::Backspace);
        g.handle_key(KeyCode::Char('1'));
        assert_eq!(g.typed, "abcd");
    }

    #[test]
    fn only_whole_listed_words_are_guessed() {
        let mut g = WordLock::with_answer("crane");
        type_word(&mut g, "tra");
        assert_eq!((g.notice, g.guesses.len()), (Some("Not enough letters"), 0));
        g.handle_key(KeyCode::Backspace);
        assert_eq!(g.notice, None, "the next key clears it");
        g.typed.clear();
        type_word(&mut g, "zzzzz");
        assert_eq!((g.notice, g.guesses.len()), (Some("Not in the word list"), 0));
        assert_eq!(g.typed, "zzzzz", "kept to fix");
        g.typed.clear();
        type_word(&mut g, "games");
        assert_eq!((g.notice, g.guesses.len(), g.typed.as_str()), (None, 1, ""));
    }

    #[test]
    fn cracking_the_word_wins_and_six_misses_lose() {
        let mut g = WordLock::with_answer("crane");
        type_word(&mut g, "trace");
        assert_eq!((g.letter('t'), g.letter('r'), g.letter('c'), g.letter('z')), (Some(A), Some(E), Some(P), None));
        type_word(&mut g, "crane");
        assert!(g.won && !g.lost);
        g.handle_key(KeyCode::Char('g'));
        assert_eq!((g.typed.as_str(), g.guesses.len()), ("", 2), "no typing after a win");
        g.handle_key(KeyCode::Enter);
        assert!(!g.won && g.guesses.is_empty(), "enter sets a new word");

        let mut g = WordLock::with_answer("crane");
        for _ in 0..TRIES {
            type_word(&mut g, "ghost");
        }
        assert!(g.lost && !g.won);
        g.handle_key(KeyCode::Enter);
        assert!(!g.lost && g.guesses.is_empty(), "enter sets a new word");
    }

    #[test]
    fn answers_are_listed_words() {
        for seed in 1..50 {
            let g = WordLock::seeded(seed);
            assert!(is_word(&g.answer));
        }
        assert_ne!(WordLock::seeded(1).answer, WordLock::seeded(2).answer);
    }
}
