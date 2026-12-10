#![allow(unused)]
use clap::{Args, FromArgsMatches, Parser, Subcommand};
use couleur_rs::{Color, Contrast, Layer};
use git2::Repository;
use iocore::Path;

use super::{DisplayStaged};
use crate::{
    Error,
    Result,
    dispatch::{ArgsDispatcher, ParserDispatcher},
    get_string_color_rgb,
};
use clap::FromArgMatches;

pub trait GitRepoManager: FromArgsMatches {
    fn git_repo(&self) -> Result<Repository> {
        Ok(Repository::discover::<Path>(Path::cwd().into())?)
    }
}
