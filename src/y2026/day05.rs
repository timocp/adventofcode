use std::collections::HashSet;

pub fn parse_input(input: &str) -> Vec<Button> {
    input.split(' ').map(Button::from).collect()
}

pub fn part1(input: &[Button]) -> u32 {
    search_microwave_states(input, Some(3))
}

pub fn part2(input: &[Button]) -> u32 {
    search_microwave_states(input, None)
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
        } else if let Some(num) = button.strip_prefix('*') {
            Button::Multiply(num.parse().unwrap())
        } else if let Some(num) = button.strip_prefix('/') {
            Button::Divide(num.parse().unwrap())
        } else if let Some(arrow) = button.find('-') {
            Button::Replace(
                button[0..arrow].parse().unwrap(),
                button[(arrow + 2)..].parse().unwrap(),
            )
        } else {
            Button::Append(button.parse().unwrap())
        }
    }
}

fn search_microwave_states(buttons: &[Button], max_depth: Option<usize>) -> u32 {
    let mut seen: HashSet<u32> = HashSet::new();
    dfs(&Microwave::new(), buttons, max_depth, 1, &mut seen);
    seen.iter().sum()
}

// iterate over all buttons, recursing until:
// - the state/display has been seen (insert returns false)
// - the button doesn't do anything (press_button returns None)
// - the optional max depth is exceeded
fn dfs(
    microwave: &Microwave,
    buttons: &[Button],
    max_depth: Option<usize>,
    depth: usize,
    seen: &mut HashSet<u32>,
) {
    for b in buttons {
        if let Some(new_microwave) = microwave.press_button(b)
            && seen.insert(new_microwave.display)
            && max_depth.is_none_or(|md| depth < md)
        {
            dfs(&new_microwave, buttons, max_depth, depth + 1, seen);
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

    // returns a new microwave state
    // if the button does nothing, return None
    fn press_button(&self, button: &Button) -> Option<Microwave> {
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
