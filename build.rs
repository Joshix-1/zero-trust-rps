fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(feature = "cli")]
    {
        if std::env::var("PROFILE")? == "release" {
            println!("cargo::rerun-if-changed=*");
        }
        shadow_rs::ShadowBuilder::builder().build()?;
    }

    Ok(())
}
