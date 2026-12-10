use clap::{Parser, Subcommand};

use crate::{
    Error,
    Result,
    cli::commands::quick_commit::QuickCommitListParser,
    dispatch::{ParserDispatcher, SubcommandDispatcher},
};

#[derive(Subcommand, Debug, Clone)]
pub enum QuickCommitCommand {
    List(QuickCommitListParser),
}
impl Default for QuickCommitCommand {
    fn default() -> QuickCommitCommand {
        QuickCommitCommand::List(Default::default())
    }
}
impl SubcommandDispatcher<Error> for QuickCommitCommand {
    fn dispatch(&self) -> Result<()> {
        match self {
            QuickCommitCommand::List(op) => {
                op.dispatch()?;
            }
        }
        Ok(())
    }
}

#[derive(Parser, Debug, Clone)]
pub struct QuickCommitParser {
    #[command(subcommand)]
    command: QuickCommitCommand,
}

impl ParserDispatcher<Error> for QuickCommitParser {
    fn dispatch(&self) -> Result<()> {
        self.command.dispatch()?;
        Ok(())
    }
}
