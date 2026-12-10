#![allow(unused)]
use clap::{Args, Parser, Subcommand};
use couleur_rs::{Color, Contrast, Layer};
use git2::{Repository, Status, StatusEntry, Statuses};
use iocore::Path;

use super::{DisplayStaged, toggles::ToggleAdded};
use crate::{
    Error,
    Result,
    dispatch::{ArgsDispatcher, ParserDispatcher},
    get_string_color_rgb,
};

// /// The `st` command is an abstraction and simplification of some of
// /// the most common usages of `git status --porcelain` piped to grep
// /// or any other further command-line filtering.
// ///
// /// By default it only displays filenames relative to the current
// /// working directory and when called without any flags it defaults to
// /// only showing untracked files.
// ///
// /// You can pass the `--desc` (`-D` for short) flag to include the
// /// status description of files in the output. The description is
// /// never output when stdout is not a tty and a warning is emitted to
// /// stderr when the `--desc` flag is used but the output is, say,
// /// piped to another program.
// ///
// /// If one or more of the status-related flags is provided, then only
// /// display the files whose status match those active flags. For
// /// example, calling `git st --deleted` only displays names of deleted
// /// and untracked files. To show deleted files which are both
// /// untracked and staged, pass the `--staged=matching` option.
#[derive(Parser, Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct StatusParser {
    // // #[clap(flatten)]
    // // added: ToggleAdded, // can't design something like Toggle<Added> because of https://doc.rust-lang.org/beta/unstable-book/language-features/adt-const-params.html (and https://github.com/rust-lang/rust/issues/95174)

    // // /// displays deleted files
    // #[arg(short, long)]
    // deleted: Option<bool>,

    // // /// displays modified files
    // #[arg(short, long)]
    // modified: Option<bool>,

    // // /// defines whether, or how, to display staged files.
    // #[arg(short, long)]
    // staged: Option<DisplayStaged>,

    // // /// includes the status description before each file, like `git status` does
    // #[arg(short = 'D', long = "desc")]
    // description: Option<bool>,

    // // /// displays files with status change which descend from the root
    // // /// path of the git repository, this changes the default behavior
    // // /// of limiting show files to descendents of the current
    // // /// directory.
    // #[arg(short = 'r', long = "root")]
    // root: Option<bool>,
}

impl StatusParser {
    pub fn git_repo(&self) -> Result<Repository> {
        Ok(Repository::discover::<Path>(Path::cwd().into())?)
    }
}
pub fn status_to_name(status: Status) -> String {
    let name = match status {
        Status::CURRENT => "current".to_string(),
        Status::INDEX_NEW => "staged new".to_string(),
        Status::INDEX_MODIFIED => "staged modified".to_string(),
        Status::INDEX_DELETED => "staged deleted".to_string(),
        Status::INDEX_RENAMED => "staged renamed".to_string(),
        Status::INDEX_TYPECHANGE => "staged typechange".to_string(),
        Status::WT_NEW => "work tree new".to_string(),
        Status::WT_MODIFIED => "work tree modified".to_string(),
        Status::WT_DELETED => "work tree deleted".to_string(),
        Status::WT_TYPECHANGE => "work tree typechange".to_string(),
        Status::WT_RENAMED => "work tree renamed".to_string(),
        Status::WT_UNREADABLE => "work tree unreadable".to_string(),
        Status::IGNORED => "work tree ignored".to_string(),
        Status::CONFLICTED => "work tree conflicted".to_string(),
        Status::INDEX_MODIFIED | Status::WT_MODIFIED => "staged and work tree modified".to_string(),
        status => {
            eprintln!("\x1b[1;38;2;240;79;120m{status:#?}\x1b[0m");
            format!("{status:#?}")
        }
    };
    name
}
impl ParserDispatcher<Error> for StatusParser {
    fn dispatch(&self) -> Result<()> {
        let git = self.git_repo()?;
        let statuses = git.statuses(None)?;
        for entry in statuses.iter() {
            // Iterator<Item=git2::StatusEntry>

            let path = entry.path().unwrap();
            let status = status_to_name(entry.status());
            println!("{path} => {status:#?}")
        }
        Ok(())
    }
}
