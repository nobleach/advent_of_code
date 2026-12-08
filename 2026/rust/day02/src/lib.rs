struct Cursor {
    items: Vec<char>,
    pos: usize,
}

impl Cursor {
    fn new(items: Vec<char>) -> Self {
        assert!(!items.is_empty());
        Self { items, pos: 0 }
    }

    fn get(&self) -> &char {
        &self.items[self.pos]
    }

    fn advance(&mut self, steps: isize) {
        let len = self.items.len() as isize;
        let next = (self.pos as isize + steps).rem_euclid(len);
        self.pos = next as usize;
    }

    fn get_steps_to_next(&mut self, next_val: char) -> isize {
        let mut steps: isize = 0;
        // If we get the same char that we're already pointing at
        // Don't bother spinning the pointer
        if next_val == *self.get() {
            return self.items.len() as isize;
        }
        // Otherwise, let's advance the pointer until we find the
        // next occurence of the char
        // Count how many steps we take and set that as self.pos
        while *self.get() != next_val {
            self.advance(1);
            steps += 1;
        }
        // and return the total steps taken to get there
        steps
    }

    fn sort(&mut self) {
        todo!()
    }
}

pub fn get_distance_traveled_in_waypoints(program: String) -> isize {
    let mut result = 0;
    let mut ring = Cursor::new(vec!['r', 'o', 'y', 'g', 'b', 'v']);

    program.chars().for_each(|c| {
        result += ring.get_steps_to_next(c);
    });

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_returns_the_number_of_steps_to_next_char() {
        let mut ring = Cursor::new(vec!['r', 'o', 'y', 'g', 'b', 'v']);

        assert_eq!(ring.pos, 0);

        let actual = ring.get_steps_to_next('g');
        let expected = 3;

        assert_eq!(actual, expected);
    }

    #[test]
    fn it_returns_the_len_of_steps_if_next_char_is_same() {
        let mut ring = Cursor::new(vec!['r', 'o', 'y', 'g', 'b', 'v']);

        assert_eq!(ring.pos, 0);

        let actual = ring.get_steps_to_next('r');
        let expected = 6;

        assert_eq!(actual, expected);
    }

    #[test]
    fn it_gets_the_distance_for_given_program() {
        let program1 = "obbvb";
        let program2 = "roygbv";
        let program3 = "vbgyor";
        let program4 = "vvvvvv";

        assert_eq!(get_distance_traveled_in_waypoints(program1.to_string()), 16);
        assert_eq!(get_distance_traveled_in_waypoints(program2.to_string()), 11);
        assert_eq!(get_distance_traveled_in_waypoints(program3.to_string()), 30);
        assert_eq!(get_distance_traveled_in_waypoints(program4.to_string()), 35);
    }
}
