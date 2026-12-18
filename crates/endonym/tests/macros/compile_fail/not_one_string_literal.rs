fn main() {
    let _tag = endonym::tag!(name);
    let _basic = endonym::basic_range!(concat!("de", "-CH"));
    let _extended = endonym::extended_range!();
    let _two = endonym::tag!("en", "GB");
    let _suffixed = endonym::tag!("en-GB"suffix);
}
