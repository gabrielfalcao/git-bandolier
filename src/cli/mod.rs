#[doc(hidden)] pub mod commands;
#[doc(inline)]
pub use commands::{
    BranchesParser,
    CommitDatedCommand,
    CommitDatedOpt,
    CommitDatedSharedOpt,
    CurrentBranchParser,
    DisplayStaged,
    MangenParser,
    NamedBranchInfo,
    PathParser,
    QuickCommitCommand,
    QuickCommitListParser,
    QuickCommitParser,
    RemotesParser,
    StatusParser,
    ToggleAdded,
    valid_directory,
};

#[doc(hidden)] pub mod main;
#[doc(inline)] pub use main::{Cli, MainCommand};

#[doc(hidden)] pub mod traits;
#[doc(inline)] pub use traits::{ClapToggle, GitRepoAutoDiscover};

#[doc(hidden)] pub mod shared;
#[doc(inline)] pub use shared::PathSharedParser;
