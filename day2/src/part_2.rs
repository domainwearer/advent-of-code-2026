pub mod part_2 {
    use std::collections::HashMap;

    // Rearrange letters in (r, v, b, g, y, o) order
    // This is the order that will maximize distance between letters.
    //
    // The maximum distance between letters is always between two of the
    // same (i.e. 6), *except* when transitioning to another letter, in 
    // which case it's whatever letter is furthest away.

    pub fn rearrange_letters(seq: &str) -> String {
        let counts = letter_histogram(seq);

        let mut sorted = String::new();
        let chars = ['r', 'v', 'b', 'g', 'y', 'o'];
        for ch in chars {
            let count = counts.get(&ch).unwrap_or(&0);
            for _ in 0..*count {
                sorted.push_str(&ch.to_string());
            }
        }

        sorted
    }

    // Count how many times each letter appears
    //      (code adapted from day 1)
    fn letter_histogram(seq: &str) -> HashMap<char, usize> {
        let mut counts: HashMap<char, usize> = HashMap::new();

        for letter in seq.chars() {
            counts.entry(letter)
                .and_modify(|c| *c += 1)
                .or_insert(1);
        }

        counts
    }
}
