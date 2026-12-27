use super::size;

#[test]
fn a_size_reads_in_its_own_unit_and_never_as_a_thousand_of_one() {
    for (bytes, words) in [
        (0, "0 B"),
        (980, "980 B"),
        (1_000, "1 KB"),
        (6_200, "6 KB"),
        (14_000, "14 KB"),
        (999_499, "999 KB"),
        (999_700, "1 MB"),
        (4_100_000, "4.1 MB"),
        (9_000_000, "9 MB"),
        (214_000_000, "214 MB"),
        (999_700_000, "1 GB"),
        (1_200_000_000, "1.2 GB"),
        (4_700_000_000, "4.7 GB"),
        (31_200_000_000, "31.2 GB"),
        (100_000_000_000, "100 GB"),
    ] {
        assert_eq!(size(bytes, crate::Language::English), words, "{bytes}");
    }
}
