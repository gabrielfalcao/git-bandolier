use git_bandolier::{Exit, cli::commands::BranchesParser, dispatch::ParserDispatcher};

fn main() -> Exit {
    BranchesParser::main()
}
