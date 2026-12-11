#![allow(unused)]

#[doc(hidden)] pub mod errors;
#[doc(inline)] pub use errors::{Error, Exit, Result};

#[doc(hidden)] pub mod dispatch;
#[doc(inline)]
pub use dispatch::{ArgsDispatcher, ParserDispatcher, SubcommandDispatcher};

#[doc(hidden)] pub mod util;
#[doc(inline)] pub use util::{discover_git_repo, get_string_color_rgb, sha1_hash_hex};

#[doc(hidden)] pub mod models;
#[doc(inline)] pub use models::Context;

#[doc(hidden)] pub mod cli;
#[doc(inline)]
pub use cli::{
    BranchesParser,
    ClapToggle,
    Cli,
    CommitDatedCommand,
    CommitDatedOpt,
    CommitDatedSharedOpt,
    CurrentBranchParser,
    DisplayStaged,
    GitRepoAutoDiscover,
    MainCommand,
    MangenParser,
    NamedBranchInfo,
    PathParser,
    PathSharedParser,
    QuickCommitCommand,
    QuickCommitListParser,
    QuickCommitParser,
    RemotesParser,
    StatusParser,
    ToggleAdded,
    valid_directory,
};
