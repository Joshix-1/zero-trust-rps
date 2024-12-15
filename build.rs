use std::env;

fn main() -> shadow_rs::SdResult<()> {
    if env::var("PROFILE")? == "release" {
        println!("cargo::rerun-if-changed=*");
    }
    shadow_rs::new()
}
