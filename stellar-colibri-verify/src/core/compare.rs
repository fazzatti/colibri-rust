/// Compare bytes directly, without relying on the equality of their digests.
pub fn compare_wasm_bytes(target: &[u8], rebuilt: &[u8]) -> bool {
    if target.len() != rebuilt.len() {
        return false;
    }
    target
        .iter()
        .zip(rebuilt)
        .fold(0u8, |difference, (x, y)| difference | (x ^ y))
        == 0
}
