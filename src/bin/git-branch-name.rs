use git_bandolier::{Exit, cli::commands::BranchNameParser, dispatch::ParserDispatcher};

fn main() -> Exit {
    BranchNameParser::main()
}
