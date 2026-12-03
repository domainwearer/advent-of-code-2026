pub mod part_1 {
    // Takes in a sequence of letters as instructions
    // and outputs the total distance traveled, starting from r
    pub fn total_distance(seq: &str) -> u32 {
        let mut distance = 0;
        let mut s = 6;
        for l in seq.chars() {
            let i = color_to_digit(l);
            let d = clock_distance(s, i);
            distance += d;
            //println!("clock distance from {} to {} -> {} (total = {})", s, i, d, distance);
            s = i;
        }

        distance as u32
    }

    // Finds the distance on the "clock" between one state (s) 
    // and one instruction (i)
    pub fn clock_distance(s: i32, i: i32) -> i32 {
        if s == i {
            return 6;
        }
        (6 - (s - i)).rem_euclid(6)
    }

    // Maps each letter (r, o, y, g, b, v) to a digit on the "clock"
    fn color_to_digit(l: char) -> i32 {
        let digit = match l {
            'r' => 6,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => 0
        };
        digit
    }
}
