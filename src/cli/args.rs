pub struct CliArgs { pub verbose: bool, pub strict: bool, pub jobs: usize }
pub fn parse_defaults() -> CliArgs { CliArgs { verbose: false, strict: true, jobs: 4 } }
