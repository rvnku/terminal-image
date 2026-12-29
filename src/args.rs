use clap::{ArgAction, Parser, ValueEnum};

#[derive(Clone, ValueEnum)]
pub enum Scale {
    Nearest,
    Smooth,
}

#[derive(Parser)]
#[command(author, version, about, long_about = None, disable_help_flag = true, disable_version_flag = true)]
pub struct Args {
    /// Path to image, gif or video
    pub path: String,

    /// The maxmimum number of characters in width
    #[arg(short = 'w', long)]
    pub width: Option<u16>,

    /// The maxmimum number of semi-blocks in height
    #[arg(short = 'h', long)]
    pub height: Option<u16>,

    /// The scale method
    #[arg(short = 's', long, default_value = "smooth")]
    pub scale: Scale,

    /// Depth for opacity
    #[arg(short = 'd', long, default_value_t = 1)]
    pub depth: u8,

    /// Alternate screen
    #[arg(short = 'a', long)]
    pub alternate: bool,

    /// Shows this message
    #[arg(short = '?', long = "help", action = ArgAction::Help)]
    help: Option<bool>,

    /// Print version
    #[arg(short = 'v', long = "version", action = ArgAction::Version)]
    version: Option<bool>,
}
