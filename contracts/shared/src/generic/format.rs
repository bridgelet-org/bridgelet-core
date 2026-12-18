pub fn truncate(value: &str, max: usize) -> Option<&str> {
    if value.len() <= max {
        Some(value)
    } else {
        None
    }
}
