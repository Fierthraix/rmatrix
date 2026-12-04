use clap::{ArgAction, Parser};
use std::cmp::Ordering;

use crate::FontWeight;
use crate::MatrixColor;

#[derive(Debug, Parser)]
#[command(
    name = "rmatrix",
    about = "Shows a scrolling 'Matrix' like screen in your terminal"
)]
struct Opt {
    #[arg(short = 'a', long = "async")]
    /// Asynchronous scroll
    asynch: bool,

    #[arg(
        short = 'b',
        action = ArgAction::Count,
        value_parser = clap::value_parser!(u8).range(0..=2)
    )]
    /// Bold characters on
    bold: u8,

    #[arg(short = 'l', long = "console")]
    /// Linux mode (use matrix console font)
    console: bool,

    #[arg(short = 'o', long = "oldstyle")]
    /// Use old-style scrolling
    oldstyle: bool,

    #[arg(short = 's', long = "screensaver")]
    /// "Screensaver" mode, exits on first keystroke
    screensaver: bool,

    #[arg(short = 'x', long = "xwindow")]
    /// X window mode, use if your xterm is using mtx.pcf
    xwindow: bool,

    #[arg(
        short = 'u',
        long = "update",
        default_value = "4",
        value_parser = clap::value_parser!(u8).range(0..=9)
    )]
    /// Screen update delay
    update: u8,

    #[arg(short = 'C', long = "colour", value_enum, default_value = "green")]
    colour: MatrixColor,

    #[arg(short = 'r', long = "rainbow")]
    /// Rainbow mode
    rainbow: bool,

    #[arg(short = 'I')]
    /// Use this network interface for data (/proc/net/dev)
    net_interface: Option<String>,

    #[arg(short = 'H', default_value = "200")]
    /// Threshold for reporting network traffic (loop trigger).
    net_threshold: u8,

    #[arg(short = 'R', value_enum, default_value = "blue")]
    /// Use this color for recieved packets.
    rx_color: MatrixColor,

    #[arg(short = 'T', value_enum, default_value = "red")]
    /// Use this color for transmitted packets.
    tx_color: MatrixColor,
}

/// The global state object
pub struct Config {
    pub asynch: bool,
    pub bold: FontWeight,
    pub console: bool,
    pub oldstyle: bool,
    pub screensaver: bool,
    pub xwindow: bool,
    pub update: u8,
    pub colour: MatrixColor,
    pub rainbow: bool,
    pub net_interface: Option<String>,
    pub net_threshold: u8,
    pub rx_color: MatrixColor,
    pub tx_color: MatrixColor,
    pub pause: bool,
}

impl Config {
    /// Get the new config object based on command line arguments
    pub fn from_opts() -> Self {
        let opt = Opt::parse();
        let bold = match opt.bold.cmp(&1u8) {
            Ordering::Less => FontWeight::Regular,
            Ordering::Equal => FontWeight::SemiBold,
            Ordering::Greater => FontWeight::Bold,
        };
        Config {
            asynch: opt.asynch,
            bold,
            console: opt.console,
            oldstyle: opt.oldstyle,
            screensaver: opt.screensaver,
            xwindow: opt.xwindow,
            update: opt.update,
            rainbow: opt.rainbow,
            colour: opt.colour,
            net_interface: opt.net_interface,
            net_threshold: opt.net_threshold,
            tx_color: opt.tx_color,
            rx_color: opt.rx_color,
            pause: false,
        }
    }
}

impl Config {
    /// Update the config based on any keypresses
    pub fn handle_keypress(&mut self, keypress: char) -> bool {
        // Exit if in screensaver mode
        if self.screensaver {
            return true;
        }

        match keypress {
            'q' => return true,
            'a' => self.asynch = !self.asynch,
            'b' => self.bold = FontWeight::SemiBold,
            'B' => self.bold = FontWeight::Bold,
            'n' => self.bold = FontWeight::Regular,
            '!' => {
                self.colour = MatrixColor::Red;
                self.rainbow = false;
            }
            '@' => {
                self.colour = MatrixColor::Green;
                self.rainbow = false;
            }
            '#' => {
                self.colour = MatrixColor::Yellow;
                self.rainbow = false;
            }
            '$' => {
                self.colour = MatrixColor::Blue;
                self.rainbow = false;
            }
            '%' => {
                self.colour = MatrixColor::Magenta;
                self.rainbow = false;
            }
            'r' => {
                self.rainbow = true;
            }
            '^' => {
                self.colour = MatrixColor::Cyan;
                self.rainbow = false;
            }
            '&' => {
                self.colour = MatrixColor::White;
                self.rainbow = false;
            }
            'p' | 'P' => self.pause = !self.pause,
            '1' | '2' | '3' | '4' | '5' | '6' | '7' | '8' | '9' | '0' => {
                self.update = keypress as u8 - 48 // Sneaky way to avoid parsing
            }
            _ => {}
        }
        false
    }
}
