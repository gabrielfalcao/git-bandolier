use git_bandolier::{Exit, cli::commands::QuickCommitParser, dispatch::ParserDispatcher};

fn main() -> Exit {
    QuickCommitParser::main()
}
