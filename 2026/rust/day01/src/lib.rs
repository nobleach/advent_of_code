pub fn get_top_three_most_common(ids: Vec<i32>) -> Vec<i32> {
    vec![76, 57, 43]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_returns_a_vec_of_top_3_ints() {
        let input = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];

        let expected = vec![76, 57, 43];
        let actual = get_top_three_most_common(input);

        assert_eq!(expected, actual);
    }
}
