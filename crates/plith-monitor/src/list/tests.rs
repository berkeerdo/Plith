use super::*;

fn target(gdi: &str, path: &str, name: &str) -> Target {
    Target {
        gdi: gdi.to_owned(),
        path: path.to_owned(),
        name: name.to_owned(),
    }
}

#[test]
fn a_cloned_pair_lists_its_source_once() {
    let targets = vec![
        target(r"\\.\DISPLAY1", "a", "DELL"),
        target(r"\\.\DISPLAY1", "b", "TV"),
        target(r"\\.\DISPLAY2", "c", "LG"),
    ];
    let kept: Vec<_> = one_per_source(targets)
        .into_iter()
        .map(|t| t.path)
        .collect();
    assert_eq!(kept, ["a", "c"]);
}

#[test]
fn a_wide_name_reads_to_its_nul_or_its_end() {
    let mut buffer = [0_u16; 8];
    for (slot, unit) in buffer.iter_mut().zip("DELL".encode_utf16()) {
        *slot = unit;
    }
    assert_eq!(from_wide(&buffer), "DELL");
    let full: Vec<u16> = "ABCDEFGH".encode_utf16().collect();
    assert_eq!(from_wide(&full), "ABCDEFGH");
    assert_eq!(from_wide(&[]), "");
}
