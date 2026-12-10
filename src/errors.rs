use std::fmt::Display;

use serde::{Deserialize, Serialize};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("I/O error")]
    IOError(#[from] std::io::Error),
    #[error("I/O error")]
    IOCoreError(#[from] iocore::Error),
    #[error("git error")]
    GitError(#[from] git2::Error),
    #[error("git error")]
    Utf8Error(#[from] sanitation::Error),
    #[error("slugify filenames error")]
    SlugifyFilenamesError(#[from] slugify_filenames::Error),
    #[error("I/O error")]
    CouleurError(#[from] couleur_rs::Error),
    // #[error(transparent)]
    // TokioError(#[from] tokio::io::Error),
}
pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Exit {
    Success,
    Error(Error),
}
impl std::process::Termination for Exit {
    fn report(self) -> std::process::ExitCode {
        match &self {
            Exit::Success => std::process::ExitCode::from(0),
            Exit::Error(error) => {
                eprintln!("{}", error);
                std::process::ExitCode::from(1)
            }
        }
    }
}
impl<T> From<std::result::Result<T, Error>> for Exit {
    fn from(result: std::result::Result<T, Error>) -> Exit {
        match result {
            Ok(_) => Exit::Success,
            Err(e) => Exit::Error(e),
        }
    }
}
