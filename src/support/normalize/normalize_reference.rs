/// Trim a reference and turn an empty one into `None`.
pub(crate) fn normalize_reference(reference: Option<&str>) -> Option<String> {
    reference
        .map(str::trim)
        .filter(|reference| !reference.is_empty())
        .map(str::to_owned)
}
