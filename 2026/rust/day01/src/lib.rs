use std::collections::HashMap;

pub fn get_product_of_three_most_common(ids: Vec<i32>) -> i32 {
    let mut counts: HashMap<i32, usize> = HashMap::new();
    for id in ids {
        *counts.entry(id).or_default() += 1;
    }
    let mut entries: Vec<_> = counts.iter().collect();
    entries.sort_unstable_by(|a, b| b.1.cmp(a.1));
    entries.into_iter().take(3).map(|(&key, _)| key).product()
}

pub fn get_product_of_three_least_common(ids: Vec<i32>) -> i32 {
    let mut counts: HashMap<i32, usize> = HashMap::new();
    for id in ids {
        *counts.entry(id).or_default() += 1;
    }
    let mut entries: Vec<_> = counts.iter().collect();
    entries.sort_unstable_by(|a, b| a.1.cmp(b.1));
    entries.into_iter().take(3).map(|(&key, _)| key).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_returns_the_product_of_top_3_ints() {
        let input = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];

        let expected = 186276;
        let actual = get_product_of_three_most_common(input);

        assert_eq!(expected, actual);
    }

    #[test]
    fn it_returns_the_product_of_bottom_3_ints() {
        let input = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];

        let expected = 193050;
        let actual = get_product_of_three_least_common(input);

        assert_eq!(expected, actual);
    }
}
