#![allow(unused)]
use clap::Parser;
use couleur_rs::{Color, Contrast, Layer};
use git2::Repository;
use iocore::Path;

use crate::{Error, Result, dispatch::ParserDispatcher, get_string_color_rgb};

#[derive(Parser, Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct CurrentBranchParser {}

impl CurrentBranchParser {
    pub fn git_repo(&self) -> Result<Repository> {
        Ok(Repository::discover::<Path>(Path::cwd().into())?)
    }
}

impl ParserDispatcher<Error> for CurrentBranchParser {
    fn dispatch(&self) -> Result<()> {
        let git = self.git_repo()?;
        if let Ok(git.branch()) {

        }
        Ok(())
    }
}
