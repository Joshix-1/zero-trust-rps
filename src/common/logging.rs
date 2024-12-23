use stderrlog::{LogLevelNum, Timestamp};

pub fn configure_logging(module: &'static str) -> Result<(), log::SetLoggerError> {
    stderrlog::new()
        .module(module)
        .quiet(false)
        .verbosity(if cfg!(debug_assertions) {
            LogLevelNum::Trace
        } else {
            LogLevelNum::Debug
        })
        .timestamp(Timestamp::Second) // TODO: timestamp format without redundant timezone??
        .show_module_names(false)
        .color(stderrlog::ColorChoice::Auto)
        .show_level(true)
        .init()
}
