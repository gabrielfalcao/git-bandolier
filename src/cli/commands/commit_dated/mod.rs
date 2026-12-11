#[doc(hidden)] pub mod opts;
#[doc(inline)] pub use opts::{CommitDatedDirOpt, CommitDatedFileOpt};

#[doc(hidden)] pub mod shared;
#[doc(inline)] pub use shared::CommitDatedSharedOpt;

#[doc(hidden)] pub mod command;
#[doc(inline)] pub use command::{CommitDatedCommand, CommitDatedOpt};
