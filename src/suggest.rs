// how many letters to add, remove or replace to turn a into b
pub fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    // row[j]: the distance between the letters of a read so far and the first j letters of b
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, letter_a) in a.chars().enumerate() {
        // against no letter of b, every letter of a read so far is removed
        let mut next = vec![i + 1];
        for (j, letter_b) in b.iter().enumerate() {
            let replace = row[j] + if letter_a == *letter_b { 0 } else { 1 };
            let add = next[j] + 1;
            let remove = row[j + 1] + 1;
            next.push(replace.min(add).min(remove));
        }
        row = next;
    }
    row[b.len()]
}

// the closest word of the list, when it is close enough to be a typo
// 'a: the word returned is one of the list, so it lives as long as the list's words
pub fn did_you_mean<'a>(word: &str, words: &[&'a str]) -> Option<&'a str> {
    let mut best = None;
    // two letters off at most: further than that, it is another word
    let mut best_distance = 3;
    for candidate in words {
        let d = distance(word, candidate);
        if d < best_distance {
            best = Some(*candidate);
            best_distance = d;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_the_letters_to_change() {
        assert_eq!(distance("flag", "flag"), 0);
        assert_eq!(distance("flag", "flags"), 1);
        assert_eq!(distance("varient", "variant"), 1);
        assert_eq!(distance("kitten", "sitting"), 3);
        assert_eq!(distance("", "abc"), 3);
    }

    #[test]
    fn suggests_the_closest_word() {
        let words = ["@variant", "@flag", "@attr"];
        assert_eq!(did_you_mean("@varient", &words), Some("@variant"));
        assert_eq!(did_you_mean("@flags", &words), Some("@flag"));
        assert_eq!(did_you_mean("@something", &words), None);
    }
}
