pub fn is_defined<T>(value: Option<T>) -> bool {
    value.is_some()
}

pub fn non_empty(value: &str) -> bool {
    !value.trim().is_empty()
}
