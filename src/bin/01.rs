use fxhash::FxHashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u32> {
    let id_map = count_ids(input);
    let mut top_counts = [0; 3];
    let mut top_ids = [0; 3];
    for (id, count) in id_map.iter() {
        let mut lowest_index = usize::MAX;
        let mut lowest_count = i32::MAX;
        for (top_count_index, top_count) in top_counts.iter().enumerate() {
            if *top_count < lowest_count {
                lowest_count = *top_count;
                lowest_index = top_count_index;
            }
        }
        if *count > lowest_count {
            top_counts[lowest_index] = *count;
            top_ids[lowest_index] = *id;
        }
    }
    Some(top_ids.iter().product())
}

pub fn part_two(input: &str) -> Option<u32> {
    let id_map = count_ids(input);
    let mut top_counts = [i32::MAX; 3];
    let mut top_ids = [0; 3];
    for (id, count) in id_map.iter() {
        let mut highest_index = usize::MAX;
        let mut highest_count = 0;
        for (top_count_index, top_count) in top_counts.iter().enumerate() {
            if *top_count > highest_count {
                highest_count = *top_count;
                highest_index = top_count_index;
            }
        }
        if *count < highest_count {
            top_counts[highest_index] = *count;
            top_ids[highest_index] = *id;
        }
    }
    Some(top_ids.iter().product())
}

fn count_ids(input: &str) -> FxHashMap<u32, i32> {
    let mut id_map = FxHashMap::default();
    input
        .lines()
        .flat_map(|line| line.parse::<u32>())
        .for_each(|id| {
            let current_count = id_map.get(&id).unwrap_or(&0);
            id_map.insert(id, current_count + 1);
        });
    id_map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
