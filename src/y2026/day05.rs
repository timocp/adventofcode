use std::collections::HashSet;

pub fn parse_input(input: &str) -> Vec<Button> {
    input.split(' ').map(Button::from).collect()
}

pub fn part1(input: &[Button]) -> u32 {
    // brute force all reachable numbers with up to 3 button presses
    let mut seen: HashSet<u32> = HashSet::new();
    let mut mw = Microwave::new();
    for b1 in input {
        seen.insert(mw.press(&[&b1]));
        for b2 in input {
            seen.insert(mw.press(&[&b1, &b2]));
            for b3 in input {
                seen.insert(mw.press(&[&b1, &b2, &b3]));
            }
        }
    }
    seen.iter().sum()
}

pub fn part2(_input: &[Button]) -> &str {
    "unimplemented"
}

#[derive(Debug)]
pub enum Button {
    Append(u32),       // [A]    - append A to displayed value
    Multiply(u32),     // [*A]   - multiple displayed value by A
    Divide(u32),       // [/A]   - divide displayed value by A
    Replace(u32, u32), // [A->B] - replace digits A with B
    Octal,             // [oct]  - replace with octal representation
    Backspace,         // [bksp] - remove rightmost digit
}

impl From<&str> for Button {
    fn from(s: &str) -> Self {
        let button = s.trim().trim_matches(['[', ']']);
        if button == "oct" {
            Button::Octal
        } else if button == "bksp" {
            Button::Backspace
        } else if button.starts_with('*') {
            Button::Multiply(button[1..].parse().unwrap())
        } else if button.starts_with('/') {
            Button::Divide(button[1..].parse().unwrap())
        } else if let Some(arrow) = button.find(|c| c == '-') {
            Button::Replace(
                button[0..arrow].parse().unwrap(),
                button[(arrow + 2)..].parse().unwrap(),
            )
        } else {
            Button::Append(button.parse().unwrap())
        }
    }
}

struct Microwave {
    display: u32,
}

impl Microwave {
    fn new() -> Self {
        Self { display: 0 }
    }

    fn press(&mut self, buttons: &[&Button]) -> u32 {
        self.display = 0;
        for button in buttons {
            self.press_button(button);
        }
        self.display
    }

    fn press_button(&mut self, button: &Button) {
        match button {
            Button::Append(a) => self.display = self.display * 10 + a,
            Button::Multiply(a) => self.display *= a,
            Button::Divide(a) => self.display /= a,
            Button::Replace(a, b) => {
                self.display = format!("{}", self.display)
                    .replace(&a.to_string(), &b.to_string())
                    .parse()
                    .unwrap()
            }
            Button::Octal => self.display = format!("{:o}", self.display).parse().unwrap(),
            Button::Backspace => self.display /= 10,
        }
    }
}

#[test]
fn test() {
    let test_input = "[9] [*9] [/2] [1->9] [oct] [bksp]\n";
    assert_eq!(4268, part1(&parse_input(test_input)));
}
