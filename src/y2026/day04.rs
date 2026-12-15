pub fn parse_input(input: &str) -> Vec<&str> {
    input.lines().collect()
}

pub fn part1(input: &[&str]) -> usize {
    input
        .iter()
        .map(|barcode| shortest_instructions(barcode))
        .sum()
}

pub fn part2(input: &[&str]) -> usize {
    shortest_instructions(&input.join(""))
}

fn shortest_instructions(barcode: &str) -> usize {
    let barcode: Vec<_> = barcode.chars().collect();
    for sequence_length in 1..(barcode.len()) {
        if test_length(&barcode, sequence_length) {
            return sequence_length;
        }
    }
    barcode.len()
}

// The barcode must have the same character at each offset
//
// 111111111 -> sequence length 1
// 121212121 -> sequence length 2
// 123123123 -> sequence length 3
// 123412341 -> sequence length 4
//
// We can ignore wildcards in the barcode for this matching.
fn test_length(barcode: &[char], sequence_length: usize) -> bool {
    for offset in 0..sequence_length {
        let mut seen: Option<char> = None;
        for c in barcode
            .iter()
            .skip(offset)
            .step_by(sequence_length)
            .filter(|&&c| c != '?')
        {
            match seen {
                None => {
                    seen = Some(*c);
                }
                Some(p) => {
                    // different character at an offset, this sequence length is not possible
                    if p != *c {
                        return false;
                    }
                }
            }
        }
    }

    true
}

#[test]
fn test() {
    assert_eq!(3, shortest_instructions("rgbrgbrgbr"));
    assert_eq!(2, shortest_instructions("?rv"));
    assert_eq!(5, shortest_instructions("o??v???y"));
    assert_eq!(4, shortest_instructions("??bg?v??"));
    assert_eq!(1, shortest_instructions("??b?????"));
    assert_eq!(1, shortest_instructions("???"));

    // part 2 combines all input
    assert_eq!(
        16,
        shortest_instructions(
            "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
        )
    );
}
