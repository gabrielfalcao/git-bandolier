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
fn get_current_branch(repo: &Repository) -> Result<Option<String>, Error> {
    let head = repo.head()?;

    // Ensure HEAD actually points to a branch rather than a detached commit or tag
    if head.is_branch() {
        Ok(head.shorthand().map(|s| s.to_string()))
    } else {
        // Detached HEAD state
        Ok(None)
    }
}

impl ParserDispatcher<Error> for CurrentBranchParser {
    fn dispatch(&self) -> Result<()> {
        let repo = self.git_repo()?;
        match get_current_branch(&repo)? {
            Some(branch) => println!("{}", branch),
            None => eprintln!("HEAD is detached (not on a branch)"),
        }
        Ok(())
    }
}
