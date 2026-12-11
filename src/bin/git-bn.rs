use git_bandolier::{Exit, cli::commands::CommitDatedCommand, dispatch::ParserDispatcher};

fn main() -> Exit {
    CommitDatedCommand::main()
}
