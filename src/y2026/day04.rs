pub fn parse_input(input: &str) -> Vec<&str> {
    input.lines().collect()
}

pub fn part1(input: &[&str]) -> usize {
    input
        .iter()
        .map(|barcode| shortest_instructions(barcode))
        .sum()
}

pub fn part2(_input: &[&str]) -> usize {
    0
}

// basically write a version of substr that handles the wildcards??
fn shortest_instructions(barcode: &str) -> usize {
    for seq in SequenceIter::new(barcode) {
        let compare = &seq.repeat(barcode.len() / seq.len() + 1)[..barcode.len()];
        // println!("{} comparing {:?} to {:?}", seq.len(), barcode, compare);

        if compare.chars().zip(barcode.chars()).all(|(a, b)| {
            // dbg!(&(a, b));
            a == b || b == '?'
        }) {
            return seq.len();
        }
    }
    barcode.len()
}

// iterator over candidate sequences to try matching
// wildcards are incremented each iteration (from left), carrying over to the next illegible place
#[derive(Debug)]
struct SequenceIter {
    // candidate sequence
    sequence: Vec<char>,
    length: usize,

    // vec of illegible position indexes
    illegible: Vec<usize>,

    // valid replacement values
    replacements: Vec<char>,
}

impl SequenceIter {
    fn new(barcode: &str) -> Self {
        Self {
            sequence: barcode.chars().collect(),
            length: 0,
            illegible: barcode
                .chars()
                .enumerate()
                .filter_map(|(i, c)| if c == '?' { Some(i) } else { None })
                .collect(),
            replacements: replacement_characters(barcode),
        }
    }
}

impl Iterator for SequenceIter {
    type Item = String;

    fn next(&mut self) -> Option<Self::Item> {
        let mut incremented = false;

        // each iteration, the first illegible character than can increment (through replacements[])
        // is bumped to the next.
        // if we reach the end of the sequence with no replacements, extend the length by 1,
        // resetting all illegible characters back to the first.
        for &i in self.illegible.iter().filter(|&&i| i < self.length) {
            if self.sequence[i] == '?' {
                incremented = true;
                self.sequence[i] = self.replacements[0];
            } else if let Some(ri) = self
                .replacements
                .iter()
                .position(|&r| r == self.sequence[i])
            {
                if ri == self.replacements.len() - 1 {
                    // carry over
                    self.sequence[i] = self.replacements[0];
                } else {
                    // increment this wildcard then stop
                    incremented = true;
                    self.sequence[i] = self.replacements[ri + 1];
                    break;
                }
            }
        }
        if !incremented {
            // extend the length, set all illegible characters back to replacements[0]
            if self.length > self.sequence.len() - 1 {
                return None;
            }
            self.length += 1;
            for &i in self.illegible.iter().filter(|&&i| i < self.length) {
                // println!("i = {}, self.sequence = {:?}", i, &self.sequence);
                self.sequence[i] = self.replacements[0];
            }
        }
        Some(self.sequence[..(self.length)].iter().collect())
    }
}

fn replacement_characters(barcode: &str) -> Vec<char> {
    let mut chars = vec![];
    for c in barcode.chars().filter(|&c| c != '?') {
        if !chars.contains(&c) {
            chars.push(c)
        }
    }
    // if there are no replacements (barcode is entirely illegible), any character can do
    if chars.is_empty() {
        chars.push('r');
    }
    chars
}

#[test]
fn test() {
    let mut it = SequenceIter::new("rg??r");
    assert_eq!(it.next(), Some("r".to_string()));
    assert_eq!(it.next(), Some("rg".to_string()));
    assert_eq!(it.next(), Some("rgr".to_string()));
    assert_eq!(it.next(), Some("rgg".to_string()));
    assert_eq!(it.next(), Some("rgrr".to_string()));
    assert_eq!(it.next(), Some("rggr".to_string()));
    assert_eq!(it.next(), Some("rgrg".to_string()));
    assert_eq!(it.next(), Some("rggg".to_string()));
    assert_eq!(it.next(), Some("rgrrr".to_string()));
    assert_eq!(it.next(), Some("rggrr".to_string()));
    assert_eq!(it.next(), Some("rgrgr".to_string()));
    assert_eq!(it.next(), Some("rgggr".to_string()));
    assert_eq!(it.next(), None);

    assert_eq!(3, shortest_instructions("rgbrgbrgbr"));
    assert_eq!(2, shortest_instructions("?rv"));
    assert_eq!(5, shortest_instructions("o??v???y"));
    assert_eq!(4, shortest_instructions("??bg?v??"));
    assert_eq!(1, shortest_instructions("??b?????"));
    assert_eq!(1, shortest_instructions("???"));
}
