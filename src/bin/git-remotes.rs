use git_bandolier::{Exit, cli::commands::RemotesParser, dispatch::ParserDispatcher};

fn main() -> Exit {
    RemotesParser::main()
}
