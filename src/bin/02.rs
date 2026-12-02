advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<i64> {
    let mut step_count = 0;
    for c in input.chars() {
        if c.is_whitespace() {
            continue;
        };
        let index = char_to_index(c);
        let current = (step_count % 6) + 1;
        let step_size = if index <= current {
            6 + (index - current)
        } else {
            index - current
        };
        /*println!(
            "Current: {}, Goto {}, Step Size {}",
            index_to_char(current),
            c,
            step_size
        );*/
        step_count += step_size;
    }
    Some(step_count)
}

pub fn part_two(input: &str) -> Option<i64> {
    let mut counts = [0; 6];
    for c in input.chars() {
        if c.is_whitespace() {
            continue;
        };
        let index = char_to_index_p2(c);
        counts[index] += 1;
    }
    let mut step_count = counts[0] * 6;
    for (index, steps) in counts[1..6].iter().enumerate().rev() {
        if *steps > 0 {
            let index = index as i64 + 1;
            let current = (step_count % 6) + 1;
            let step_size = if index <= current {
                6 + (index - current)
            } else {
                index - current
            };
            step_count += (steps - 1) * 6 + step_size
        }
    }
    Some(step_count + 1)
}

pub fn char_to_index(char: char) -> i64 {
    match char {
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => panic!(),
    }
}

pub fn char_to_index_p2(char: char) -> usize {
    match char {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!(),
    }
}
pub fn index_to_char(index: i64) -> char {
    match index {
        1 => 'r',
        2 => 'o',
        3 => 'y',
        4 => 'g',
        5 => 'b',
        6 => 'v',
        _ => panic!(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(32));
    }
}
