use endonym::{build::TagParts, subtag::Extlang};

fn main() -> anyhow::Result<()> {
    let (mandarin, cantonese): (Extlang, Extlang) = ("cmn".parse()?, "yue".parse()?);
    let tag = TagParts::builder()
        .language("zh".parse()?)
        .extlang(mandarin)
        .extlang(cantonese)
        .build()
        .to_tag()?;
    println!("{tag}");
    Ok(())
}
