use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "akatsuki-debug")]
#[command(about = "Debug CLI for Xperia XZ3 (akatsuki) iOS port")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Capture and decode the boot log (USB or adb depending on boot path)
    BootLog,
    /// Fetch and symbolize the last panic
    Panic,
    /// Stream the live console (UDP 5140 over USB on native boot, adb on hosted boot)
    Log {
        #[arg(short, long)]
        follow: bool,
    },
    /// USB command server (ctl on UDP 5141)
    Ctl,
    /// Stage and check images over adb
    Phone,
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::BootLog => {
            println!("akatsuki-debug boot-log: capture and decode the boot log");
            println!("  Native boot: op10tool bootlog (USB UDP 5140)");
            println!("  Hosted boot: oneios-tool log (adb xnuhost.log/dmesg)");
        }
        Commands::Panic => {
            println!("akatsuki-debug panic: fetch and symbolize the last panic");
            println!("  Native boot: op10tool (USB UDP 5141)");
            println!("  Hosted boot: oneios-tool ioslog (adb session logs)");
        }
        Commands::Log { follow } => {
            if follow {
                println!("akatsuki-debug log --follow: streaming live console");
                println!("  Native boot: UDP 5140 over USB (nc -ukl 5140)");
                println!("  Hosted boot: adb logcat / xnuhost.log");
            } else {
                println!("akatsuki-debug log: print last console snapshot");
            }
        }
        Commands::Ctl => {
            println!("akatsuki-debug ctl: USB command server on UDP 5141");
            println!("  Use op10tool ctl for command sending");
        }
        Commands::Phone => {
            println!("akatsuki-debug phone: stage and check images over adb");
            println!("  Use oneios-tool phone for adb staging");
        }
    }
}
