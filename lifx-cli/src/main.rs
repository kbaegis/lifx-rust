//! LIFX CLI - Command-line interface for controlling LIFX devices

use clap::{Parser, Subcommand};

mod commands;
mod output;

#[derive(Parser)]
#[command(name = "lifx")]
#[command(about = "Control LIFX devices over LAN", long_about = None)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
    
    /// Enable verbose logging
    #[arg(short, long, global = true)]
    verbose: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Discover LIFX devices on the network
    Discover {
        /// Discovery timeout in seconds
        #[arg(short, long, default_value = "3")]
        timeout: u64,
    },
    
    /// List discovered devices
    List,
    
    /// Control device power
    Power {
        /// Power state: on, off, or toggle
        state: String,
        
        /// Target device by name or MAC address
        #[arg(short, long)]
        device: Option<String>,
        
        /// Transition duration in milliseconds
        #[arg(short = 'D', long, default_value = "0")]
        duration: u32,
    },
    
    /// Set device color
    Color {
        /// Hue (0-360 degrees)
        hue: f32,
        
        /// Saturation (0-100%)
        saturation: f32,
        
        /// Brightness (0-100%)
        brightness: f32,
        
        /// Color temperature in Kelvin (2500-9000)
        #[arg(short, long)]
        kelvin: Option<u16>,
        
        /// Target device by name or MAC address
        #[arg(short, long)]
        device: Option<String>,
        
        /// Transition duration in milliseconds
        #[arg(short = 'D', long, default_value = "0")]
        duration: u32,
    },
    
    /// Set device brightness
    Brightness {
        /// Brightness level (0-100%)
        level: f32,
        
        /// Target device by name or MAC address
        #[arg(short, long)]
        device: Option<String>,
        
        /// Transition duration in milliseconds
        #[arg(short = 'D', long, default_value = "0")]
        duration: u32,
    },
    
    /// Display device information
    Info {
        /// Target device by name or MAC address
        #[arg(short, long)]
        device: Option<String>,
    },
    
    /// Apply firmware effects (matrix devices only)
    Effect {
        /// Effect type: off, sky, morph, flame
        effect: String,
        
        /// Device MAC address (optional if --all is used)
        #[arg(short = 'm', long, required_unless_present = "all")]
        mac: Option<String>,
        
        /// Device IP address (optional if --all is used)
        #[arg(short = 'i', long, required_unless_present = "all")]
        ip: Option<String>,
        
        /// Apply to all discovered devices
        #[arg(short, long)]
        all: bool,
        
        /// Discovery timeout in seconds (only used with --all)
        #[arg(short = 't', long, default_value = "3")]
        timeout: u64,
        
        /// Effect speed in seconds
        #[arg(short, long, default_value = "5")]
        speed: u32,
        
        /// Brightness (0-100%)
        #[arg(short, long, default_value = "100")]
        brightness: f32,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    
    // Initialize logging
    let log_level = if cli.verbose { "debug" } else { "info" };
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(log_level))
        .init();
    
    // Execute command
    match cli.command {
        Commands::Discover { timeout } => commands::discover::run(timeout),
        Commands::List => commands::list::run(),
        Commands::Power { state, device, duration } => {
            commands::power::run(&state, device.as_deref(), duration)
        }
        Commands::Color { hue, saturation, brightness, kelvin, device, duration } => {
            commands::color::run(hue, saturation, brightness, kelvin, device.as_deref(), duration)
        }
        Commands::Brightness { level, device, duration } => {
            commands::brightness::run(level, device.as_deref(), duration)
        }
        Commands::Info { device } => commands::info::run(device.as_deref()),
        Commands::Effect { effect, mac, ip, all, timeout, speed, brightness } => {
            if all {
                commands::effects::handle_effect_all(&effect, timeout, speed, brightness)
                    .map_err(|e| anyhow::anyhow!("Effect error: {}", e))
            } else {
                let mac = mac.as_ref().expect("MAC required when not using --all");
                let ip = ip.as_ref().expect("IP required when not using --all");
                commands::effects::handle_effect_command(&effect, mac, ip, speed, brightness, None)
                    .map_err(|e| anyhow::anyhow!("Effect error: {}", e))
            }
        }
    }
}
