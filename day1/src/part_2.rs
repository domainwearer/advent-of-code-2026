pub mod part_2 {
    use std::collections::HashMap;

    // Same as part 1 but extract the bottom 3 results
    pub fn bottom_three(ids: &Vec<u32>) -> [u32; 3] {
        let mut counts: HashMap<u32, usize> = HashMap::new();

        // Count how many times each id occurs (single pass)
        for id in ids {
            counts.entry(*id)
                .and_modify(|c| *c += 1)
                .or_insert(1);
        }

        // Sort HashMap by value
        let mut counts_vec: Vec<(&u32, &usize)> = counts.iter().collect();
        counts_vec.sort_by(|a, b| a.1.cmp(b.1));

        [*counts_vec[0].0, *counts_vec[1].0, *counts_vec[2].0]
    }
}
