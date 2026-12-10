use clap::{Parser, Subcommand};

use crate::{
    Error,
    Exit,
    Result,
    cli::{
        BranchesParser,
        DisplayStaged,
        MangenParser,
        PathParser,
        PathSharedParser,
        QuickCommitCommand,
        QuickCommitListParser,
        QuickCommitParser,
        RemotesParser,
        StatusParser,
        ToggleAdded,
    },
    dispatch::{ArgsDispatcher, ParserDispatcher, SubcommandDispatcher},
};

#[derive(Parser, Debug, Clone)]
#[command(author, version, about, long_about = "git_bandolier command-line")]
pub struct Cli {
    #[command(subcommand)]
    command: MainCommand,
}

impl ParserDispatcher<Error> for Cli {
    fn dispatch(&self) -> Result<()> {
        self.command.dispatch()?;
        Ok(())
    }
}

#[derive(Subcommand, Debug, Clone)]
pub enum MainCommand {
    // Ignore(IgnoreOpt),
    Br(BranchesParser),
    Branches(BranchesParser),
    QuickCommit(QuickCommitParser),
    GenerateManPages(MangenParser),
    ListBranches(BranchesParser),
    ListRemotes(RemotesParser),
    Path(PathParser),
    Remotes(RemotesParser),
    St(StatusParser),
    Status(StatusParser),
}
impl SubcommandDispatcher<Error> for MainCommand {
    fn dispatch(&self) -> Result<()> {
        match self {
            // MainCommand::Ignore(op) => op.dispatch()?,
            MainCommand::Br(op) => op.dispatch()?,
            MainCommand::Branches(op) => op.dispatch()?,
            MainCommand::QuickCommit(op) => op.dispatch()?,
            MainCommand::GenerateManPages(op) => op.dispatch()?,
            MainCommand::ListBranches(op) => op.dispatch()?,
            MainCommand::ListRemotes(op) => op.dispatch()?,
            MainCommand::Path(op) => op.dispatch()?,
            MainCommand::Remotes(op) => op.dispatch()?,
            MainCommand::St(op) => op.dispatch()?,
            MainCommand::Status(op) => op.dispatch()?,
        }
        Ok(())
    }
}
