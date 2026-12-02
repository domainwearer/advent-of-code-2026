pub mod part_1 {
    use std::collections::HashMap;

    // Find the three most common IDs
    // Use a hashmap to record how many times each number has appeared
    // Extract the top 3 results
    pub fn top_three(ids: &Vec<u32>) -> [u32; 3] {
        let mut counts: HashMap<u32, usize> = HashMap::new();

        // Count how many times each id occurs (single pass)
        for id in ids {
            counts.entry(*id)
                .and_modify(|c| *c += 1)
                .or_insert(1);
        }

        // Sort HashMap by value
        let mut counts_vec: Vec<(&u32, &usize)> = counts.iter().collect();
        counts_vec.sort_by(|a, b| b.1.cmp(a.1));

        [*counts_vec[0].0, *counts_vec[1].0, *counts_vec[2].0]
    }
}
