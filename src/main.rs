use clap::{Parser, Subcommand};
use git_bandolier::cli::commands::{
    BranchNameParser,
    BranchesParser,
    PathParser,
    QuickCommitParser,
    RemotesParser,
    StatusParser,
    // IgnoreOpt,
};
use git_bandolier::{
    Error,
    Exit,
    Result,
    dispatch::{ParserDispatcher, SubcommandDispatcher},
};

#[derive(Parser, Debug, Clone)]
#[command(author, version, about, long_about = "git_bandolier command-line")]
pub struct Cli {
    #[command(subcommand)]
    command: Command,
}
impl Cli {
    pub fn command(&self) -> Command {
        self.command.clone()
    }
}

impl ParserDispatcher<Error> for Cli {
    fn dispatch(&self) -> Result<()> {
        self.command().dispatch()?;
        Ok(())
    }
}

#[derive(Subcommand, Debug, Clone)]
pub enum Command {
    Path(PathParser),
    QuickCommit(QuickCommitParser),
    Branches(BranchesParser),
    Bn(BranchNameParser),
    BranchName(BranchNameParser),
    // Ignore(IgnoreOpt),
    ListBranches(BranchesParser),
    Br(BranchesParser),
    Remotes(RemotesParser),
    St(StatusParser),
    ListRemotes(RemotesParser),
    Q(QuickCommitParser),
}
impl SubcommandDispatcher<Error> for Command {
    fn dispatch(&self) -> Result<()> {
        match self {
            Command::QuickCommit(op) => op.dispatch()?,
            Command::Path(op) => op.dispatch()?,
            Command::Remotes(op) => op.dispatch()?,
            Command::ListRemotes(op) => op.dispatch()?,
            Command::Br(op) => op.dispatch()?,
            Command::St(op) => op.dispatch()?,
            Command::Branches(op) => op.dispatch()?,
            // Command::Ignore(op) => op.dispatch()?,
            Command::ListBranches(op) => op.dispatch()?,
            Command::Q(op) => op.dispatch()?,
            Command::Bn(op) => op.dispatch()?,
            Command::BranchName(op) => op.dispatch()?,
        }
        Ok(())
    }
}

fn main() -> Exit {
    Cli::main()
}
