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

pub fn part2(input: &[Button]) -> u32 {
    search_microwave_states(&input)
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

fn search_microwave_states(buttons: &[Button]) -> u32 {
    let mut seen: HashSet<u32> = HashSet::new();
    dfs(&Microwave::new(), buttons, &mut seen);
    seen.iter().sum()
}

// iterate over all buttons, recursing unless the state has been seen (insert returns false) or the
// button doesn't do anything (press_button returns None)
fn dfs(microwave: &Microwave, buttons: &[Button], seen: &mut HashSet<u32>) {
    for b in buttons {
        if let Some(new_microwave) = microwave.press_button2(b) {
            if seen.insert(new_microwave.display) {
                dfs(&new_microwave, buttons, seen);
            }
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
        self.display = self.compute(button)
    }

    // returns the new microwave state
    // if the button does nothing, return None
    fn press_button2(&self, button: &Button) -> Option<Microwave> {
        let display = self.compute(button);
        if display > 9999 {
            None
        } else {
            Some(Microwave { display })
        }
    }

    fn compute(&self, button: &Button) -> u32 {
        match button {
            Button::Append(a) => self.display * 10 + a,
            Button::Multiply(a) => self.display * a,
            Button::Divide(a) => self.display / a,
            Button::Replace(a, b) => format!("{}", self.display)
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Button::Octal => format!("{:o}", self.display).parse().unwrap(),
            Button::Backspace => self.display / 10,
        }
    }
}

#[test]
fn test() {
    let test_input = "[9] [*9] [/2] [1->9] [oct] [bksp]\n";
    assert_eq!(4268, part1(&parse_input(test_input)));
    assert_eq!(35332647, part2(&parse_input(test_input)));
}
