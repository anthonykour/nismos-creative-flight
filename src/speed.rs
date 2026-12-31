pub const NORMAL: f32 = 0.05;

pub fn parse<'a>(mut args: impl Iterator<Item = &'a str>) -> Option<(f32, &'static str)> {
    let (factor, reply) = match (args.next(), args.next()) {
        (Some("0"), None) => (1.0, "Normal flight speed."),
        (Some("1"), None) => (1.25, "Flight speed: 1.25x."),
        (Some("2"), None) => (1.5, "Flight speed: 1.5x."),
        (Some("3"), None) => (1.75, "Flight speed: 1.75x."),
        (Some("4"), None) => (2.0, "Flight speed: 2.0x."),
        (Some("5"), None) => (2.5, "Flight speed: 2.5x."),
        _ => return None,
    };
    Some((NORMAL * factor, reply))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_are_absolute() {
        for (input, expected) in [("1", 0.0625), ("2", 0.075), ("3", 0.0875),
                                  ("4", 0.100), ("5", 0.125), ("5", 0.125), ("0", 0.05)] {
            assert!((parse(input.split_whitespace()).unwrap().0 - expected).abs() < 1e-7);
        }
    }

    #[test]
    fn invalid_levels_are_rejected() {
        for input in ["", "6", "-1", "2.5", "01", "2 extra", "1 2", "oops"] {
            assert!(parse(input.split_whitespace()).is_none());
        }
    }
}
