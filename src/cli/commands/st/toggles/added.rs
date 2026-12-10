use clap::Args;

use crate::cli::ClapToggle;

#[derive(Args, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ToggleAdded {
    #[arg(short, long, help = "displays new files", default_value_t = true)]
    added: bool,

    #[arg(action = clap::ArgAction::SetFalse)]
    pub no_added: bool,
}

impl ClapToggle for ToggleAdded {
    fn is_enabled(&self) -> bool {
        if self.no_added { false } else { self.added }
    }
}
