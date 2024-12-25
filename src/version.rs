use crate::common::{constants::CRATE_VERSION, message::CommitHash};

shadow_rs::shadow!(build);

pub(super) const COMMIT_HASH: CommitHash = CommitHash::from_hex_str(build::COMMIT_HASH);

#[expect(clippy::const_is_empty)]
const TAG_BRANCH: &str = {
    if build::TAG.is_empty() {
        shadow_rs::concatcp!("\ntag:          ", build::TAG)
    } else if build::BRANCH.is_empty() {
        shadow_rs::concatcp!("\nbranch:       ", build::BRANCH)
    } else {
        ""
    }
};

pub(super) const CLAP_LONG_VERSION: &str = shadow_rs::concatcp!(
    CRATE_VERSION,
    TAG_BRANCH,
    "\ncommit:       ",
    COMMIT_HASH.as_str(),
    "\nbuild time:   ",
    build::BUILD_TIME_3339,
    "\nbuild target: ",
    build::BUILD_TARGET,
    // TODO: "\ntarget cpu: ",
    // TODO: build::TARGET_CPU,
    "\nrust version: ",
    build::RUST_VERSION,
    "\nbuild os:     ",
    build::BUILD_OS,
);
