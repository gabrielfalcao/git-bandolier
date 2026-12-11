#[doc(hidden)] pub mod current_branch;
#[doc(inline)] pub use current_branch::CurrentBranchParser;

#[doc(hidden)] pub mod branches;
#[doc(inline)] pub use branches::{BranchesParser, NamedBranchInfo};

#[doc(hidden)] pub mod path;
#[doc(inline)] pub use path::PathParser;

#[doc(hidden)] pub mod quick_commit;
#[doc(inline)]
pub use quick_commit::{QuickCommitCommand, QuickCommitListParser, QuickCommitParser};

#[doc(hidden)] pub mod remotes;
#[doc(inline)] pub use remotes::RemotesParser;

#[doc(hidden)] pub mod mangen;
#[doc(inline)] pub use mangen::{MangenParser, valid_directory};

#[doc(hidden)] pub mod st;
#[doc(inline)] pub use st::{DisplayStaged, StatusParser, ToggleAdded};

#[doc(hidden)] pub mod commit_dated;
#[doc(inline)]
pub use commit_dated::{
    CommitDatedCommand,
    CommitDatedOpt,
    CommitDatedSharedOpt,
};
